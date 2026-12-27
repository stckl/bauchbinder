//! Wiederkehrende Bausteine der Oberfläche – einmal gebaut, überall benutzt: Bildfeld (Logo, Bild einer
//! Bauchbinde), Kasten für einen Ausgang, Monitor- und Geräteauswahl, Status eines Ausgabe-Prozesses, Trennlinie.

use super::assets::{self, Icon};
use super::monitor_out::Status;
use super::theme;
use super::App;
use egui::{pos2, vec2, Color32, Rect, RichText, Sense, Stroke};

/// Eingerahmter Kasten innerhalb einer Karte (ein Ausgang, eine Ausgabe)
pub fn inner_box() -> egui::Frame {
    egui::Frame::none()
        .fill(theme::BG)
        .stroke(Stroke::new(1.0, theme::LINE))
        .rounding(10.0)
        .inner_margin(14.0)
}

/// Waagrechte Trennlinie über die ganze Breite (z. B. über dem Fuß eines Dialogs)
pub fn separator(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter()
        .line_segment([r.left_top(), r.right_top()], Stroke::new(1.0, theme::LINE));
}

/// Bilddatei wählen und als data-URL laden; None = abgebrochen
pub fn pick_image() -> Option<Result<String, String>> {
    rfd::FileDialog::new()
        .add_filter("Bild", &["png", "jpg", "jpeg", "webp", "gif", "svg"])
        .pick_file()
        .map(|p| assets::file_to_data_url(&p))
}

/// Bildfeld: zeigt das Bild mit „Anderes … wählen“ und „… entfernen“, sonst „Bild hierher ziehen oder klicken“.
/// Klick wählt eine Datei, ein Bild aus dem Finder wird übernommen. `what` ist „Bild“ oder „Logo“.
/// Gibt true zurück, wenn sich `value` geändert hat.
pub fn image_field(
    app: &mut App,
    ui: &mut egui::Ui,
    value: &mut Option<String>,
    what: &str,
    height: f32,
    checker: bool,
) -> bool {
    let w = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, height), Sense::click());
    let hovered = resp.hovered();
    ui.painter().rect(
        rect,
        10.0,
        if hovered { theme::HOVER } else { theme::BG },
        Stroke::new(
            1.0,
            if hovered {
                Color32::from_rgb(0x4A, 0x4F, 0x56)
            } else {
                theme::LINE_STRONG
            },
        ),
    );
    let mut pick = resp
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked();
    let mut changed = false;
    match value.as_deref().and_then(assets::data_url_image) {
        Some(img) => {
            let pad = 12.0;
            let r = Rect::from_min_size(
                rect.min + egui::vec2(pad, pad),
                egui::vec2((height - 2.0 * pad) * 1.6, height - 2.0 * pad),
            );
            let inner = if checker {
                super::preview::paint_bg(
                    ui,
                    &ui.painter_at(r),
                    r,
                    super::preview::Bg::Checker,
                    None,
                );
                r.shrink(8.0)
            } else {
                r
            };
            img.maintain_aspect_ratio(true)
                .fit_to_exact_size(inner.size())
                .paint_at(ui, inner);
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(Rect::from_min_max(
                        egui::pos2(r.right() + 16.0, rect.top()),
                        rect.right_bottom(),
                    ))
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            let other = if app.en() {
                format!("Choose another {}", app.tr(what).to_lowercase())
            } else {
                format!("Anderes {what} wählen")
            };
            let remove = if app.en() {
                format!("Remove {}", app.tr(what).to_lowercase())
            } else {
                format!("{what} entfernen")
            };
            if theme::button_ex(
                &mut child,
                theme::Kind::Plain,
                Some(Icon::Upload),
                &other,
                40.0,
                0.0,
                true,
            )
            .clicked()
            {
                pick = true;
            }
            if theme::button_ex(
                &mut child,
                theme::Kind::Plain,
                Some(Icon::Trash),
                &remove,
                40.0,
                0.0,
                true,
            )
            .clicked()
            {
                *value = None;
                changed = true;
                pick = false;
            }
        }
        None => {
            Icon::Image.image(22.0, theme::MUTED).paint_at(
                ui,
                Rect::from_center_size(
                    rect.center() - egui::vec2(0.0, 12.0),
                    egui::vec2(22.0, 22.0),
                ),
            );
            ui.painter().text(
                rect.center() + egui::vec2(0.0, 16.0),
                egui::Align2::CENTER_CENTER,
                app.tr("Bild hierher ziehen oder klicken"),
                egui::FontId::proportional(14.0),
                theme::SOFT,
            );
        }
    }
    if pick {
        match pick_image() {
            Some(Ok(url)) => {
                *value = Some(url);
                changed = true;
            }
            Some(Err(e)) => app.notice = Some((app.tr(what), e)),
            None => {}
        }
    }
    // Bild per Ziehen aus dem Finder
    if let Some(path) = ui
        .ctx()
        .input(|i| i.raw.dropped_files.first().and_then(|f| f.path.clone()))
    {
        if let Ok(url) = assets::file_to_data_url(&path) {
            *value = Some(url);
            changed = true;
        }
    }
    changed
}

/// Auswahl eines Monitors. `none` = Beschriftung für „kein Monitor“ (None: nicht wählbar)
pub fn monitor_combo(
    app: &App,
    ui: &mut egui::Ui,
    value: &mut String,
    salt: impl std::hash::Hash,
    none: Option<&str>,
) {
    let none = none.map(|n| app.tr(n));
    let current = app
        .monitor_out
        .monitors
        .iter()
        .find(|m| &m.name == value)
        .map(|m| m.label())
        .unwrap_or_else(|| {
            if value.is_empty() {
                none.clone().unwrap_or_else(|| app.tr("– wählen –"))
            } else {
                format!("{} ({})", value, app.tr("nicht angeschlossen"))
            }
        });
    egui::ComboBox::from_id_salt(salt)
        .selected_text(current)
        .width(340.0)
        .show_ui(ui, |ui| {
            if let Some(n) = &none {
                ui.selectable_value(value, String::new(), n);
            }
            for m in &app.monitor_out.monitors {
                ui.selectable_value(value, m.name.clone(), m.label());
            }
        });
}

/// Auswahl aus einer Liste von Namen (z. B. Geräte); Unbekanntes wird als „nicht gefunden“ gezeigt
pub fn name_combo(
    app: &App,
    ui: &mut egui::Ui,
    value: &mut String,
    names: &[String],
    salt: impl std::hash::Hash,
) {
    let cur = if value.is_empty() {
        app.tr("– bitte wählen –")
    } else if names.contains(value) {
        value.clone()
    } else {
        format!("{value} ({})", app.tr("nicht gefunden"))
    };
    egui::ComboBox::from_id_salt(salt)
        .selected_text(cur)
        .width(300.0)
        .show_ui(ui, |ui| {
            for d in names {
                ui.selectable_value(value, d.clone(), d);
            }
        });
}

/// Status eines Ausgabe-Prozesses: Warnung (läuft, aber mit Einschränkung), „Läuft“ bzw. `running_text`,
/// oder die Fehlermeldung mit „Neu starten“. Gibt true zurück, wenn „Neu starten“ geklickt wurde.
pub fn output_status(
    app: &App,
    ui: &mut egui::Ui,
    status: &Status,
    warning: Option<String>,
    running_text: Option<String>,
) -> bool {
    match status {
        Status::Off => false,
        Status::Running => {
            match warning {
                Some(w) => ui.label(RichText::new(w).color(theme::WARN)),
                None => ui.label(
                    RichText::new(running_text.unwrap_or_else(|| app.tr("Läuft"))).color(theme::GO),
                ),
            };
            false
        }
        Status::Stopped(msg) => {
            ui.horizontal(|ui| {
                ui.label(RichText::new(msg).color(theme::LIVE_TEXT));
                theme::button_ex(
                    ui,
                    theme::Kind::Plain,
                    None,
                    &app.tr("Neu starten"),
                    36.0,
                    0.0,
                    true,
                )
                .clicked()
            })
            .inner
        }
    }
}

/// Farbfeld: Farbfläche zum Wählen und daneben der Farbcode zum Eintippen (#RRGGBB). true = geändert
pub fn color_field(ui: &mut egui::Ui, hex: &mut String, salt: impl std::hash::Hash) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        let c = crate::parse_hex_rgb(hex).unwrap_or([0, 0, 0]);
        let h = ui.spacing().interact_size.y;
        if let Some(n) = color_swatch(ui, Color32::from_rgb(c[0], c[1], c[2]), h, false) {
            *hex = format!("#{:02X}{:02X}{:02X}", n.r(), n.g(), n.b());
            changed = true;
        }
        changed |= color_field_text(ui, hex, salt);
    });
    changed
}

/// Nur der Farbcode zum Eintippen (#RRGGBB); gilt, sobald er vollständig ist. true = geändert
pub fn color_field_text(ui: &mut egui::Ui, hex: &mut String, salt: impl std::hash::Hash) -> bool {
    let id = egui::Id::new(("color-text", salt));
    let mut text = ui
        .data_mut(|d| d.get_temp::<String>(id))
        .unwrap_or_else(|| hex.clone());
    let r = ui.add(
        egui::TextEdit::singleline(&mut text)
            .desired_width(76.0)
            .font(egui::TextStyle::Monospace),
    );
    let mut changed = false;
    if r.changed() {
        let t = text.trim().to_uppercase();
        let t = if t.starts_with('#') {
            t
        } else {
            format!("#{t}")
        };
        if crate::parse_hex_rgb(&t).is_some() && t != *hex {
            *hex = t;
            changed = true;
        }
    }
    if r.has_focus() {
        ui.data_mut(|d| d.insert_temp(id, text));
    } else {
        ui.data_mut(|d| d.remove::<String>(id));
    }
    changed
}

/// Farbfläche; Klick öffnet den Farbwähler (feste Größe, springt nicht). `alpha` zeigt die Deckkraft-Leiste. Some = neue Farbe
pub fn color_swatch(ui: &mut egui::Ui, cur: Color32, size: f32, alpha: bool) -> Option<Color32> {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), Sense::click());
    let sq = rect.shrink(1.0);
    checker(ui.painter(), sq);
    ui.painter().rect_filled(sq, 3.0, cur);
    ui.painter().rect_stroke(sq, 3.0, Stroke::new(1.0, theme::LINE_STRONG));
    let pop = resp.id.with("pick");
    if resp.clicked() {
        ui.memory_mut(|m| m.toggle_popup(pop));
    }
    let mut out = None;
    egui::popup_below_widget(ui, pop, &resp, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
        out = picker(ui, pop, cur, alpha);
    });
    out
}


fn checker(p: &egui::Painter, r: Rect) {
    p.rect_filled(r, 3.0, Color32::from_gray(200));
    let n = 4.0;
    let (cw, ch) = (r.width() / n, r.height() / n);
    for i in 0..n as i32 {
        for j in 0..n as i32 {
            if (i + j) % 2 == 0 {
                p.rect_filled(Rect::from_min_size(pos2(r.left() + i as f32 * cw, r.top() + j as f32 * ch), vec2(cw, ch)), 0.0, Color32::from_gray(140));
            }
        }
    }
}

/// Farbwähler in fester Größe: Sättigung/Helligkeit, Farbton, Deckkraft. Farbton bleibt auch bei Grau erhalten.
fn picker(ui: &mut egui::Ui, id: egui::Id, cur: Color32, alpha: bool) -> Option<Color32> {
    use egui::ecolor::Hsva;

    const W: f32 = 220.0;
    let key = id.with("hsva");
    let mut hsva = ui.memory(|m| m.data.get_temp::<(Color32, [f32; 4])>(key)).filter(|(c, _)| *c == cur).map(|(_, h)| Hsva::new(h[0], h[1], h[2], h[3])).unwrap_or_else(|| Hsva::from(cur));
    let before = hsva;
    ui.set_width(W);
    // Sättigung (x) und Helligkeit (y)
    let (r, resp) = ui.allocate_exact_size(vec2(W, 140.0), Sense::click_and_drag());
    {
        let mut mesh = egui::Mesh::default();
        let n = 16;
        for yi in 0..=n {
            for xi in 0..=n {
                let (sx, vy) = (xi as f32 / n as f32, 1.0 - yi as f32 / n as f32);
                let col: Color32 = Hsva::new(hsva.h, sx, vy, 1.0).into();
                mesh.colored_vertex(pos2(r.left() + sx * W, r.top() + yi as f32 / n as f32 * r.height()), col);
            }
        }
        for yi in 0..n {
            for xi in 0..n {
                let a = (yi * (n + 1) + xi) as u32;
                let b = a + 1;
                let c = a + (n + 1) as u32;
                let d = c + 1;
                mesh.add_triangle(a, b, c);
                mesh.add_triangle(b, d, c);
            }
        }
        ui.painter().add(mesh);
    }
    if let Some(p) = resp.interact_pointer_pos() {
        hsva.s = ((p.x - r.left()) / W).clamp(0.0, 1.0);
        hsva.v = (1.0 - (p.y - r.top()) / r.height()).clamp(0.0, 1.0);
    }
    let m = pos2(r.left() + hsva.s * W, r.top() + (1.0 - hsva.v) * r.height());
    ui.painter().circle_stroke(m, 5.0, Stroke::new(2.0, Color32::WHITE));
    ui.painter().circle_stroke(m, 6.0, Stroke::new(1.0, Color32::BLACK));
    ui.add_space(6.0);
    // Farbton
    let (r, resp) = ui.allocate_exact_size(vec2(W, 12.0), Sense::click_and_drag());
    {
        let mut mesh = egui::Mesh::default();
        let n = 24;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let col: Color32 = Hsva::new(t, 1.0, 1.0, 1.0).into();
            mesh.colored_vertex(pos2(r.left() + t * W, r.top()), col);
            mesh.colored_vertex(pos2(r.left() + t * W, r.bottom()), col);
            if i > 0 {
                let k = (i * 2) as u32;
                mesh.add_triangle(k - 2, k - 1, k);
                mesh.add_triangle(k - 1, k + 1, k);
            }
        }
        ui.painter().add(mesh);
    }
    if let Some(p) = resp.interact_pointer_pos() {
        hsva.h = ((p.x - r.left()) / W).clamp(0.0, 1.0);
    }
    let x = r.left() + hsva.h * W;
    ui.painter().rect_stroke(Rect::from_center_size(pos2(x, r.center().y), vec2(4.0, 15.0)), 1.0, Stroke::new(2.0, Color32::WHITE));
    if alpha {
    ui.add_space(6.0);
    // Deckkraft
    let (r, resp) = ui.allocate_exact_size(vec2(W, 12.0), Sense::click_and_drag());
    {
        let p = ui.painter();
        let cells = (W / 6.0) as i32;
        for i in 0..cells {
            for j in 0..2 {
                let g = if (i + j) % 2 == 0 { 200 } else { 140 };
                p.rect_filled(Rect::from_min_size(pos2(r.left() + i as f32 * 6.0, r.top() + j as f32 * 6.0), vec2(6.0, 6.0)), 0.0, Color32::from_gray(g));
            }
        }
        let mut mesh = egui::Mesh::default();
        let solid: Color32 = Hsva::new(hsva.h, hsva.s, hsva.v, 1.0).into();
        let clear = Color32::from_rgba_unmultiplied(solid.r(), solid.g(), solid.b(), 0);
        mesh.colored_vertex(r.left_top(), clear);
        mesh.colored_vertex(r.left_bottom(), clear);
        mesh.colored_vertex(r.right_top(), solid);
        mesh.colored_vertex(r.right_bottom(), solid);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(1, 3, 2);
        p.add(mesh);
    }
    if let Some(p) = resp.interact_pointer_pos() {
        hsva.a = ((p.x - r.left()) / W).clamp(0.0, 1.0);
    }
    let x = r.left() + hsva.a * W;
    ui.painter().rect_stroke(Rect::from_center_size(pos2(x, r.center().y), vec2(4.0, 15.0)), 1.0, Stroke::new(2.0, Color32::WHITE));
    }
    let out: Color32 = hsva.into();
    ui.memory_mut(|m| m.data.insert_temp(key, (out, [hsva.h, hsva.s, hsva.v, hsva.a])));
    (hsva != before && out != cur).then_some(out)
}
