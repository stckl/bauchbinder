//! Dialoge als eigene Fenster (statt Overlays im Hauptfenster). Ein Dialog ist ein eigenes, verschiebbares
//! Betriebssystem-Fenster über dem Hauptfenster; solange er offen ist, nimmt das Hauptfenster keine Klicks an
//! (abgedunkelt). Esc oder das Schließen des Fensters melden `should_close`, wie bei `egui::Modal`.

use super::theme;
use egui::{Context, Id, Ui, Vec2, ViewportBuilder, ViewportClass, ViewportId};

pub struct Dialog {
    id: Id,
    title: String,
    size: Vec2,
    min: Vec2,
    resizable: bool,
    margin: f32,
    /// sperrt das Hauptfenster (Rückfragen); Arbeitsfenster lassen es bedienbar
    modal: bool,
}

pub struct DialogResponse<R> {
    #[allow(dead_code)]
    pub inner: R,
    close: bool,
}

impl<R> DialogResponse<R> {
    /// Fenster geschlossen (Schließknopf des Systems) oder Esc gedrückt
    pub fn should_close(&self) -> bool {
        self.close
    }
}

impl Dialog {
    pub fn new(id: impl std::hash::Hash, title: impl Into<String>) -> Self {
        Dialog {
            id: Id::new(("dialog", id)),
            title: title.into(),
            size: egui::vec2(460.0, 220.0),
            min: egui::vec2(320.0, 160.0),
            resizable: false,
            margin: 22.0,
            modal: true,
        }
    }

    /// Startgröße; mit `resizable` lässt sich das Fenster danach ziehen
    pub fn size(mut self, w: f32, h: f32) -> Self {
        self.size = egui::vec2(w, h);
        self
    }

    pub fn resizable(mut self, min_w: f32, min_h: f32) -> Self {
        self.resizable = true;
        self.min = egui::vec2(min_w, min_h);
        self
    }

    /// Hauptfenster bleibt bedienbar (Arbeitsfenster)
    pub fn non_modal(mut self) -> Self {
        self.modal = false;
        self
    }

    /// Innenabstand (0 für Dialoge mit eigenem Kopf und Fuß)
    pub fn margin(mut self, m: f32) -> Self {
        self.margin = m;
        self
    }

    pub fn show<R>(self, ctx: &Context, mut add: impl FnMut(&mut Ui) -> R) -> DialogResponse<R> {
        // Hauptfenster sperren und abdunkeln (nur Rückfragen)
        let screen = ctx.screen_rect();
        if self.modal {
        egui::Area::new(self.id.with("block"))
            .order(egui::Order::Foreground)
            .fixed_pos(screen.min)
            .show(ctx, |ui| {
                let (rect, _) =
                    ui.allocate_exact_size(screen.size(), egui::Sense::click_and_drag());
                ui.painter()
                    .rect_filled(rect, 0.0, egui::Color32::from_black_alpha(110));
            });
        }

        // Größe an den Bildschirm anpassen und einmal über dem Hauptfenster mittig platzieren
        let (outer, monitor) = ctx.input(|i| (i.viewport().outer_rect, i.viewport().monitor_size));
        let size = match monitor {
            Some(m) => self.size.min(m - egui::vec2(60.0, 100.0)).max(self.min),
            None => self.size,
        };
        let pos_id = self.id.with("pos");
        let pos = ctx.memory_mut(|m| {
            *m.data.get_temp_mut_or_insert_with(pos_id, || {
                outer
                    .map(|r| r.center() - size / 2.0)
                    .unwrap_or(egui::pos2(120.0, 120.0))
            })
        });

        let mut builder = ViewportBuilder::default()
            .with_icon(super::assets::app_icon())
            .with_title(&self.title)
            .with_inner_size(size)
            .with_position(pos)
            .with_resizable(self.resizable)
            .with_min_inner_size(self.min.min(size));
        if !self.resizable {
            builder = builder
                .with_maximize_button(false)
                .with_minimize_button(false);
        }
        let margin = self.margin;
        let title = self.title.clone();
        let (inner, close) = ctx.show_viewport_immediate(
            ViewportId::from_hash_of(self.id),
            builder,
            |vctx, class| {
                // egui kann ein Fenster in einem Bild mehrmals zeichnen (z. B. wenn ein Raster sein Maß ermittelt)
                let frame = egui::Frame::none().fill(theme::BG).inner_margin(margin);
                if class == ViewportClass::Embedded {
                    // Fallback ohne Mehrfenster-Unterstützung: als Fenster im Hauptfenster
                    let mut out = None;
                    let r = egui::Window::new(title.as_str())
                        .collapsible(false)
                        .resizable(false)
                        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
                        .frame(theme::card().inner_margin(margin))
                        .show(vctx, |ui| {
                            out = Some(add(ui));
                        });
                    let _ = r;
                    let esc = vctx.input(|i| i.key_pressed(egui::Key::Escape));
                    return (out.expect("Fenster gezeichnet"), esc);
                }
                let resizable = self.resizable;
                let inner = egui::CentralPanel::default()
                    .frame(frame)
                    .show(vctx, |ui| {
                        let r = add(ui);
                        // feste Dialoge wachsen und schrumpfen mit ihrem Inhalt
                        if !resizable {
                            let want = ui.min_rect().height() + 2.0 * margin;
                            let have = vctx.input(|i| i.viewport().inner_rect.map(|r| r.height()));
                            if have.is_some_and(|h| (h - want).abs() > 1.5) {
                                vctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(
                                    egui::vec2(size.x, want.max(80.0)),
                                ));
                            }
                        }
                        r
                    })
                    .inner;
                let close = vctx
                    .input(|i| i.viewport().close_requested() || i.key_pressed(egui::Key::Escape));
                if vctx.input(|i| i.viewport().close_requested()) {
                    // schließen entscheidet der Aufrufer (z. B. Rückfrage bei Änderungen)
                    vctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                }
                (inner, close)
            },
        );
        DialogResponse { inner, close }
    }
}
