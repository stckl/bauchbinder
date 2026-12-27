//! Oberfläche von Bauchbinder – nativ mit egui (wie kuhplay), im Aussehen der früheren Oberfläche.
//!
//! Aufbau: Navigation links (Seiten, Sprache, Projekt, automatisches Sichern, IP-Adresse), oben die
//! ON-AIR-Leiste mit PANIC und Ausblenden, rechts die gewählte Seite. Alle Änderungen gehen an den Kern
//! ([`crate::core::Core`]); er meldet sie an Ausgabeseiten, Companion und zurück an die Oberfläche.
//! Vorschauen zeigen die echte Ausgabeseite aus dem eingebauten Renderer (siehe [`preview`]).

mod assets;
pub(crate) mod design;
mod dialog;
mod items;
pub mod monitor_out;
mod pages;
mod preview;
mod sort;
mod widgets;
mod theme;

use crate::core::Core;
use assets::{font, tr, Icon, BOLD, MEDIUM, SEMIBOLD};
use egui::{Color32, RichText};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::Duration;

/// Gängige Bildformate: Name, Verhältnis
pub const ASPECTS: [(&str, (u32, u32)); 6] = [
    ("16:9", (16, 9)),
    ("4:3", (4, 3)),
    ("21:9", (21, 9)),
    ("1:1", (1, 1)),
    ("4:5", (4, 5)),
    ("9:16", (9, 16)),
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Items,
    Design,
    Animation,
    Output,
    Info,
    Project,
    Settings,
}

const SETTING_VIEWS: &str = "previewViews";
const SETTING_VIEW_IMAGE: &str = "previewImage";
const SETTING_SAMPLE: &str = "previewSample";

/// Name des Programms (Fenstertitel, Rückfragen)
pub const APP_NAME: &str = "Bauchbinder Free";

/// Oberfläche starten (blockiert bis zum Beenden)
pub fn run(core: Core, port: u16, file: Option<PathBuf>) {
    #[cfg(target_os = "macos")]
    crate::macos::install_open_handler();
    let title = APP_NAME;
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(title)
            .with_icon(assets::app_icon())
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([960.0, 600.0]),
        ..Default::default()
    };
    let res = eframe::run_native(
        title,
        options,
        Box::new(move |cc| {
            theme::apply(&cc.egui_ctx);
            // Änderungen des Kerns (auch von Companion) zeigen sofort
            let ctx = cc.egui_ctx.clone();
            let mut rx = core.subscribe();
            std::thread::spawn(move || loop {
                match rx.blocking_recv() {
                    Ok(_) | Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {
                        ctx.request_repaint()
                    }
                    Err(_) => break,
                }
            });
            let mut app = App::new(core.clone(), port, file);
            app.hotkeys = Hotkeys::register(core, cc.egui_ctx.clone());
            Ok(Box::new(app))
        }),
    );
    if let Err(e) = res {
        eprintln!("[Oberfläche] {e}");
    }
}

pub struct App {
    pub core: Core,
    pub port: u16,
    pub page: Page,
    pub items: items::ItemsPage,
    pub design: design::DesignPage,
    pub project: pages::ProjectState,
    pub luma: monitor_out::LumaSettings,
    pub monitor_out: monitor_out::MonitorOut,
    pub ip: String,
    /// Live-Vorschau (Ausgabeseite, zeigt was ON AIR ist)
    pub live: preview::Preview,
    /// Vorschau der Seiten Gestaltung und Animation (geht nie auf Sendung)
    pub pv: preview::Preview,
    /// Vorschau im Fenster „Bauchbinde bearbeiten“
    pub entry_pv: preview::Preview,
    pub thumbs: preview::Thumbs,
    pub views: HashMap<String, preview::View>,
    pub view_image: Option<String>,
    /// Beispiel in den Vorschauen: Nummer der Bauchbinde (-1 = Beispieltext), Beispiel-Logo, Beispielbild
    pub sample_index: i64,
    pub sample_logo: bool,
    pub sample_photo: bool,
    quit_asking: bool,
    quit_ok: bool,
    /// Meldung als Fenster (Titel, Text)
    pub notice: Option<(String, String)>,
    /// Rückfrage mit mehreren Knöpfen
    pub choice: Option<Choice>,
    /// kurze Meldung unten (Text, bis wann)
    pub toast: Option<(String, std::time::Instant)>,
    thumbs_requested: bool,
    hotkeys: Option<Hotkeys>,
}

/// Tastenkürzel, die auch im Hintergrund wirken: Ctrl+Opt (Strg+Alt) + 1…9 einblenden, + 0 ausblenden,
/// + Rücktaste PANIC
struct Hotkeys {
    _manager: global_hotkey::GlobalHotKeyManager,
    #[allow(dead_code)]
    actions: HashMap<u32, Hotkey>,
}

#[derive(Clone, Copy)]
enum Hotkey {
    Show(usize),
    Hide,
    Panic,
}

impl Hotkeys {
    fn register(core: Core, ctx: egui::Context) -> Option<Self> {
        use global_hotkey::hotkey::{Code, HotKey, Modifiers};
        let manager = match global_hotkey::GlobalHotKeyManager::new() {
            Ok(m) => m,
            Err(e) => {
                eprintln!("[Tastenkürzel] nicht verfügbar: {e}");
                return None;
            }
        };
        let mods = Some(Modifiers::CONTROL | Modifiers::ALT);
        let digits = [
            Code::Digit1,
            Code::Digit2,
            Code::Digit3,
            Code::Digit4,
            Code::Digit5,
            Code::Digit6,
            Code::Digit7,
            Code::Digit8,
            Code::Digit9,
        ];
        let mut list: Vec<(HotKey, Hotkey)> = digits
            .iter()
            .enumerate()
            .map(|(i, c)| (HotKey::new(mods, *c), Hotkey::Show(i + 1)))
            .collect();
        list.push((HotKey::new(mods, Code::Digit0), Hotkey::Hide));
        list.push((HotKey::new(mods, Code::Backspace), Hotkey::Panic));
        let mut actions = HashMap::new();
        for (hk, act) in list {
            match manager.register(hk) {
                Ok(()) => {
                    actions.insert(hk.id(), act);
                }
                Err(e) => eprintln!("[Tastenkürzel] {hk:?}: {e}"),
            }
        }
        // sofort beim Drücken auslösen – auch wenn das Fenster im Hintergrund nicht neu gezeichnet wird
        let map = actions.clone();
        global_hotkey::GlobalHotKeyEvent::set_event_handler(Some(
            move |ev: global_hotkey::GlobalHotKeyEvent| {
                if ev.state != global_hotkey::HotKeyState::Pressed {
                    return;
                }
                match map.get(&ev.id) {
                    Some(Hotkey::Show(n)) => {
                        core.show_by_id(*n);
                    }
                    Some(Hotkey::Hide) => core.hide(),
                    Some(Hotkey::Panic) => core.cancel(),
                    None => {}
                }
                ctx.request_repaint();
            },
        ));
        Some(Hotkeys {
            _manager: manager,
            actions,
        })
    }
}

pub struct Choice {
    pub title: String,
    pub text: String,
    pub buttons: Vec<(String, theme::Kind)>,
    pub on_pick: Box<dyn FnMut(&mut App, usize)>,
}

impl App {
    fn new(core: Core, port: u16, file: Option<PathBuf>) -> Self {
        let luma: monitor_out::LumaSettings = core
            .setting(monitor_out::SETTING)
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        let mut monitor_out = monitor_out::MonitorOut::new(port);
        monitor_out.refresh_monitors();
        monitor_out.apply(&luma);
        let project = pages::ProjectState::load(&core);
        let views = core
            .setting(SETTING_VIEWS)
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        let view_image = core
            .setting(SETTING_VIEW_IMAGE)
            .and_then(|v| v.as_str().map(str::to_string));
        let sample = core.setting(SETTING_SAMPLE).unwrap_or(Value::Null);
        let base = format!("http://127.0.0.1:{port}");
        let thumbs_dir = crate::core::store::default_dir().join("vorschaubilder");
        let mut app = App {
            core,
            port,
            page: Page::Items,
            items: Default::default(),
            design: Default::default(),
            project,
            luma,
            monitor_out,
            ip: local_ip(),
            live: preview::Preview::new(format!("{base}/"), (1280, 720)),
            pv: preview::Preview::new(format!("{base}/?preview=1"), (1280, 720)),
            entry_pv: preview::Preview::new(format!("{base}/?preview=1"), (1280, 720)),
            thumbs: preview::Thumbs::new(format!("{base}/?preview=1"), thumbs_dir),
            views,
            view_image,
            sample_index: -2,
            sample_logo: sample.get("logo").and_then(Value::as_bool).unwrap_or(false),
            sample_photo: sample
                .get("photo")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            quit_asking: false,
            quit_ok: false,
            notice: None,
            choice: None,
            toast: None,
            thumbs_requested: false,
            hotkeys: None,
        };
        if let Some(f) = file {
            app.open_project_path(&f);
        }
        // für Tests und Bildschirmfotos: mit einer bestimmten Seite starten (BB_PAGE=gestaltung …)
        if let Ok(p) = std::env::var("BB_PAGE") {
            app.page = match p.as_str() {
                "gestaltung" => Page::Design,
                "animation" => Page::Animation,
                "ausgabe" => Page::Output,
                "info" => Page::Info,
                "projekt" => Page::Project,
                "einstellungen" => Page::Settings,
                "editor" => Page::Design,
                "editor-motion" | "editor-code" => Page::Animation,
                _ => Page::Items,
            };
        }
        app
    }

    pub fn en(&self) -> bool {
        self.core.with(|s| s.current_lang()) == "en"
    }

    /// Text in der Sprache der Oberfläche (Wörterbuch wie bisher)
    pub fn tr(&self, de: &str) -> String {
        tr(self.en(), de)
    }

    /// Text in der Sprache der Oberfläche, beide Fassungen angegeben
    /// Seitenverhältnis der Vorschauen, z. B. (16, 9)
    pub fn aspect(&self) -> (u32, u32) {
        let s = self
            .core
            .setting("aspect")
            .and_then(|v| v.as_str().map(str::to_string))
            .unwrap_or_default();
        ASPECTS.iter().find(|a| a.0 == s).map_or((16, 9), |a| a.1)
    }

    pub fn t<'a>(&self, de: &'a str, en: &'a str) -> &'a str {
        if self.en() {
            en
        } else {
            de
        }
    }

    pub fn lang(&self) -> String {
        self.core.with(|s| s.current_lang())
    }

    pub fn save_luma(&mut self) {
        self.core.set_setting(
            monitor_out::SETTING,
            serde_json::to_value(&self.luma).unwrap_or_default(),
        );
        self.monitor_out.apply(&self.luma);
        self.core.announce("luma-bg", json!(self.luma.bg));
    }

    pub fn view(&self, name: &str) -> preview::View {
        self.views.get(name).copied().unwrap_or_default()
    }

    pub fn set_view(&mut self, name: &str, v: preview::View) {
        self.views.insert(name.to_string(), v);
        self.core.set_setting(
            SETTING_VIEWS,
            serde_json::to_value(&self.views).unwrap_or_default(),
        );
    }

    pub fn save_sample(&self) {
        self.core.set_setting(
            SETTING_SAMPLE,
            json!({ "logo": self.sample_logo, "photo": self.sample_photo }),
        );
    }

    pub fn show_toast(&mut self, text: impl Into<String>) {
        self.toast = Some((
            text.into(),
            std::time::Instant::now() + Duration::from_millis(2200),
        ));
    }

    /// Ansicht und Hintergrund unter einer Vorschau (wie PreviewViewBar)
    /// Ansicht und Hintergrund in einer Zeile (für die Monitore auf der Seite „Bauchbinden“)
    /// Eine Vorschau samt Ansichtszeile darunter – überall dieselbe Komponente. Editor-Vorschauen bekommen den
    /// blauen gestrichelten Rand, Programm und Preview nicht. `max_h` begrenzt die Höhe (INFINITY = volle Breite).
    pub fn preview_block(&mut self, ui: &mut egui::Ui, slot: Slot, max_h: f32) -> egui::Response {
        let name = slot.view_name();
        let v = self.view(name);
        let img = self.view_image.clone();
        let pv = match slot {
            Slot::Pgm => &mut self.live,
            Slot::Gestaltung | Slot::Animation => &mut self.pv,
            Slot::Entry => &mut self.entry_pv,
        };
        let r = pv.show_max(ui, v, img.as_deref(), max_h);
        if slot.is_editor() {
            theme::sandbox_mark(ui, r.rect);
        }
        ui.add_space(4.0);
        self.view_bar_line(ui, name);
        r
    }

    /// Ansicht einer Vorschau als eine kleine Zeile direkt darunter: Ausschnitt, Hintergrund, eigenes Bild
    pub fn view_bar_line(&mut self, ui: &mut egui::Ui, name: &str) {
        let mut v = self.view(name);
        let zoom_opts = vec![(false, self.tr("Ganzes Bild")), (true, self.tr("Nah dran"))];
        let bg_opts = vec![
            (preview::Bg::Checker, self.tr("Karo")),
            (preview::Bg::Dark, self.tr("Schwarz")),
            (preview::Bg::Light, self.tr("Hell")),
            (preview::Bg::Video, self.tr("Bild")),
        ];
        let mut changed = false;
        let mut pick_image = false;
        let tip = self.tr("Eigenes Bild als Hintergrund wählen");
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            changed |= theme::seg_tiny(ui, &mut v.zoom, &zoom_opts);
            changed |= theme::seg_tiny(ui, &mut v.bg, &bg_opts);
            pick_image = theme::tiny_icon_button(ui, Icon::Image)
                .on_hover_text(tip)
                .clicked();
        });
        if pick_image {
            if let Some(res) = widgets::pick_image() {
                match res {
                    Ok(url) => {
                        self.view_image = Some(url.clone());
                        self.core.set_setting(SETTING_VIEW_IMAGE, json!(url));
                        v.bg = preview::Bg::Video;
                        changed = true;
                    }
                    Err(e) => self.notice = Some((self.tr("Bild"), e)),
                }
            }
        }
        if changed {
            self.set_view(name, v);
        }
    }

    // ------------------------------------------------------------------ Navigation

    fn nav(&mut self, ui: &mut egui::Ui) {
        ui.add_space(2.0);
        ui.horizontal(|ui| {
            ui.add_space(6.0);
            theme::logo(ui, 40.0);
            ui.add_space(2.0);
            ui.label(RichText::new("Bauchbinder").font(font(BOLD, 20.0)));
        });
        ui.add_space(18.0);
        ui.add_space(20.0);
        let test_on = self.core.with(|s| s.test_pattern.pgm);
        let entries = [
            (Page::Items, Icon::Items, "Bauchbinden"),
            (Page::Design, Icon::Design, "Gestaltung"),
            (Page::Animation, Icon::Animation, "Animation"),
            (Page::Output, Icon::Output, "Ausgabe"),
            (Page::Project, Icon::Project, "Projekt"),
            (Page::Settings, Icon::Settings, "Einstellungen"),
            (Page::Info, Icon::Info, "Info & Anbindung"),
        ];
        ui.spacing_mut().item_spacing.y = 6.0;
        for (page, icon, label) in entries {
            let active = self.page == page;
            let (rect, resp) = ui
                .allocate_exact_size(egui::vec2(ui.available_width(), 44.0), egui::Sense::click());
            let p = ui.painter();
            if active {
                p.rect_filled(rect, 8.0, theme::RAISED);
                p.rect_filled(
                    egui::Rect::from_min_max(
                        rect.left_top() + egui::vec2(0.0, 10.0),
                        rect.left_bottom() + egui::vec2(3.0, -10.0),
                    ),
                    2.0,
                    theme::GO,
                );
            } else if resp.hovered() {
                p.rect_filled(rect, 8.0, theme::HOVER);
            }
            let col = if active || resp.hovered() {
                theme::TEXT
            } else {
                theme::MUTED
            };
            icon.image(18.0, col).paint_at(
                ui,
                egui::Rect::from_center_size(
                    egui::pos2(rect.left() + 21.0, rect.center().y),
                    egui::vec2(18.0, 18.0),
                ),
            );
            let g = ui.painter().layout_no_wrap(
                self.tr(label),
                font(if active { SEMIBOLD } else { MEDIUM }, 14.5),
                col,
            );
            let gw = g.size().x;
            ui.painter().galley(
                egui::pos2(rect.left() + 42.0, rect.center().y - g.size().y / 2.0),
                g,
                col,
            );
            if page == Page::Output && test_on {
                ui.painter().circle_filled(
                    egui::pos2(rect.left() + 42.0 + gw + 10.0, rect.center().y),
                    4.0,
                    theme::WARN,
                );
            }
            if resp
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
            {
                self.page = page;
            }
        }
        // unten: Projekt, Sichern, IP, Version
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            ui.spacing_mut().item_spacing.y = 6.0;
            ui.add_space(4.0);
            ui.add(
                egui::Label::new(
                    RichText::new(format!(
                        "2026 - with ❤ from Simon & Stocke version: {}",
                        env!("CARGO_PKG_VERSION")
                    ))
                    .size(12.0)
                    .color(theme::SOFT),
                )
                .wrap(),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(
                    RichText::new(self.tr("IP-Adresse:"))
                        .size(12.5)
                        .color(theme::SOFT),
                );
                ui.label(RichText::new(&self.ip).monospace().size(12.5));
            });
            let info = self.core.with(|s| s.info.clone());
            match info.error {
                Some(e) => {
                    ui.label(RichText::new(e).size(12.0).color(theme::LIVE_TEXT));
                }
                None => {
                    ui.label(
                        RichText::new(self.autosave_text())
                            .size(12.0)
                            .color(theme::SOFT),
                    );
                }
            }
            ui.add_space(4.0);
            let (name, sub) = match &self.project.path {
                Some(_) => (
                    self.project.name(),
                    Some(if self.project.dirty {
                        self.tr("geändert seit dem Speichern")
                    } else {
                        self.tr("gespeichert")
                    }),
                ),
                None => (self.tr("Noch keine Datei"), None),
            };
            if let Some(s) = sub {
                ui.label(RichText::new(s).size(12.0).color(if self.project.dirty {
                    theme::WARN
                } else {
                    theme::MUTED
                }));
            }
            if ui
                .add(
                    egui::Label::new(RichText::new(name).monospace().size(13.5))
                        .sense(egui::Sense::click())
                        .truncate(),
                )
                .on_hover_text(self.tr("Zur Seite Projekt"))
                .clicked()
            {
                self.page = Page::Project;
            }
            ui.label(
                RichText::new(self.tr("Projekt"))
                    .size(12.5)
                    .color(theme::MUTED),
            );
            ui.add_space(10.0);
            ui.separator();
        });
    }

    /// Zustand von Autosave (nur mit Projektdatei): an/aus, Intervall, zuletzt gespeichert
    pub fn autosave_text(&self) -> String {
        let p = &self.project;
        if p.path.is_none() {
            return self.tr("Autosave startet mit dem ersten Speichern als Datei");
        }
        if !p.autosave.enabled {
            return self.tr("Autosave aus");
        }
        let every = if self.en() {
            format!("Autosave every {} min", p.autosave.minutes)
        } else {
            format!("Autosave alle {} min", p.autosave.minutes)
        };
        match &p.last_saved_hm {
            Some(hm) if self.en() => format!("{every} · saved {hm}"),
            Some(hm) => format!("{every} · gespeichert {hm} Uhr"),
            None => every,
        }
    }

    // ------------------------------------------------------------------ ON-AIR-Leiste

    fn topbar(&mut self, ui: &mut egui::Ui) {
        let (active_id, item, at, test_on) = self.core.with(|s| {
            (
                s.active_id,
                s.active_item.clone(),
                s.status()["autoHideAt"].as_u64(),
                s.test_pattern.pgm,
            )
        });
        let animating = self.core.with(|s| {
            s.list_json()["animating"]
                .as_object()
                .is_some_and(|m| !m.is_empty())
        });
        let on_screen = item.is_some() || animating;
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            if item.is_some() {
                theme::pill(
                    ui,
                    "ON AIR",
                    theme::LIVE_BG,
                    theme::LIVE_TEXT,
                    Some(Color32::from_rgb(0xFF, 0x63, 0x69)),
                );
            } else {
                theme::pill(
                    ui,
                    "OFF AIR",
                    theme::RAISED,
                    theme::SOFT,
                    Some(Color32::from_rgb(0x6B, 0x71, 0x78)),
                );
            }
            let tip =
                self.tr("Alles sofort und ohne Animation aus dem Bild nehmen – für den Notfall.");
            if theme::small_button(ui, Some(Icon::Bolt), "PANIC", on_screen)
                .on_hover_text(format!(
                    "{tip} ({}+{})",
                    hotkey_prefix(),
                    self.tr("Rücktaste")
                ))
                .clicked()
            {
                self.core.cancel();
            }
            let right_w = 160.0;
            let avail = (ui.available_width() - right_w).max(80.0);
            ui.allocate_ui_with_layout(
                egui::vec2(avail, 44.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    if let (Some(id), Some(it)) = (active_id, item.as_ref()) {
                        ui.label(
                            RichText::new(id.to_string())
                                .monospace()
                                .color(theme::LIVE_TEXT),
                        );
                        let name = plain_text(it.get("name").and_then(Value::as_str).unwrap_or(""));
                        ui.add(
                            egui::Label::new(RichText::new(name).font(font(SEMIBOLD, 15.0)))
                                .truncate(),
                        );
                        let title =
                            plain_text(it.get("title").and_then(Value::as_str).unwrap_or(""));
                        if !title.is_empty() {
                            ui.add(
                                egui::Label::new(RichText::new(title).color(theme::SOFT))
                                    .truncate(),
                            );
                        }
                        if let Some(at) = at {
                            let left = at.saturating_sub(crate::core::now_millis()).div_ceil(1000);
                            let txt = format!("{} {left} s", self.tr("Aus in"));
                            theme::pill(ui, &txt, theme::WARN_BG, theme::WARN, None);
                            ui.ctx().request_repaint_after(Duration::from_millis(250));
                        }
                    } else {
                        ui.label(
                            RichText::new(self.tr("Keine Bauchbinde im Bild"))
                                .color(theme::SOFT)
                                .size(15.0),
                        );
                    }
                    if test_on {
                        theme::pill(
                            ui,
                            "TESTBILD",
                            theme::WARN_BG,
                            theme::WARN,
                            Some(theme::WARN),
                        );
                    }
                },
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let kind = if item.is_some() {
                    theme::Kind::Live
                } else {
                    theme::Kind::Plain
                };
                let tip = format!(
                    "{} ({}+0)",
                    self.tr("Bauchbinde ausblenden"),
                    hotkey_prefix()
                );
                if theme::button(ui, kind, Some(Icon::EyeOff), &self.tr("Ausblenden"))
                    .on_hover_text(tip)
                    .clicked()
                {
                    self.core.hide();
                }
            });
        });
    }

    // ------------------------------------------------------------------ Fenster: Rückfragen, Meldungen

    fn quit_dialog(&mut self, ctx: &egui::Context) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.quit_ok {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.quit_asking = true;
        }
        if !self.quit_asking {
            return;
        }
        let title = APP_NAME;
        let q = if self.en() {
            format!("Do you really want to quit {title}?")
        } else {
            format!("Willst du {title} wirklich beenden?")
        };
        let (yes, no) = (self.tr("Ja"), self.tr("Nein"));
        let r = dialog::Dialog::new("quit", title)
            .size(420.0, 140.0)
            .show(ctx, |ui| {
                ui.label(RichText::new(q.as_str()).font(font(SEMIBOLD, 16.0)));
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    if theme::button(ui, theme::Kind::Go, None, &yes).clicked() {
                        self.quit_ok = true;
                        self.quit_asking = false;
                        self.monitor_out.stop();
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    if theme::button(ui, theme::Kind::Plain, None, &no).clicked() {
                        self.quit_asking = false;
                    }
                });
            });
        if r.should_close() {
            self.quit_asking = false;
        }
    }

    fn notice_dialog(&mut self, ctx: &egui::Context) {
        if let Some((title, text)) = self.notice.clone() {
            let r = dialog::Dialog::new("notice", title.clone())
                .size(480.0, 160.0)
                .show(ctx, |ui| {
                    ui.label(RichText::new(title.as_str()).font(font(SEMIBOLD, 16.0)));
                    ui.add_space(6.0);
                    ui.label(RichText::new(text.as_str()).color(theme::SOFT));
                    ui.add_space(14.0);
                    if theme::button(ui, theme::Kind::Raised, None, "OK").clicked()
                        || ui.input(|i| i.key_pressed(egui::Key::Enter))
                    {
                        self.notice = None;
                    }
                });
            if r.should_close() {
                self.notice = None;
            }
        }
        let mut picked = None;
        if let Some(c) = &self.choice {
            let r = dialog::Dialog::new("choice", c.title.clone())
                .size(560.0, 170.0)
                .show(ctx, |ui| {
                    ui.label(RichText::new(&c.title).font(font(SEMIBOLD, 16.0)));
                    ui.add_space(6.0);
                    ui.label(RichText::new(&c.text).color(theme::SOFT));
                    ui.add_space(14.0);
                    ui.horizontal_wrapped(|ui| {
                        for (i, (label, kind)) in c.buttons.iter().enumerate() {
                            if theme::button(ui, *kind, None, label).clicked() {
                                picked = Some(i);
                            }
                        }
                    });
                });
            if r.should_close() {
                picked = Some(c.buttons.len() - 1);
            }
        }
        if let Some(i) = picked {
            if let Some(mut c) = self.choice.take() {
                (c.on_pick)(self, i);
            }
        }
        if let Some((text, until)) = self.toast.clone() {
            if std::time::Instant::now() > until {
                self.toast = None;
            } else {
                egui::Area::new(egui::Id::new("toast"))
                    .anchor(egui::Align2::CENTER_BOTTOM, egui::vec2(0.0, -24.0))
                    .order(egui::Order::Foreground)
                    .show(ctx, |ui| {
                        egui::Frame::none()
                            .fill(Color32::from_rgb(0x23, 0x27, 0x2C))
                            .stroke(egui::Stroke::new(1.0, theme::LINE_STRONG))
                            .rounding(10.0)
                            .inner_margin(egui::Margin::symmetric(16.0, 10.0))
                            .show(ui, |ui| {
                                ui.label(text);
                            });
                    });
                ctx.request_repaint_after(Duration::from_millis(200));
            }
        }
    }
}

/// Welche Vorschau [`App::preview_block`] zeigt
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Slot {
    Pgm,
    Gestaltung,
    Animation,
    Entry,
}

impl Slot {
    fn view_name(self) -> &'static str {
        match self {
            Slot::Pgm => "pgm",
            Slot::Gestaltung => "gestaltung",
            Slot::Animation => "animation",
            Slot::Entry => "editor",
        }
    }

    fn is_editor(self) -> bool {
        matches!(self, Slot::Gestaltung | Slot::Animation | Slot::Entry)
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Projektdateien vom System (Doppelklick auf .bbr) oder von einem zweiten Programmstart
        for f in crate::core::take_open_requests() {
            self.open_project_path(&f);
        }
        // Tastenkürzel in der App (die Kürzel für den Hintergrund kommen über das System)
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Backspace)) {
            self.core.cancel();
        }
        // Monitor-Ausgang: läuft er noch, sind Monitore dazugekommen oder weg?
        self.monitor_out.poll();
        self.monitor_out
            .refresh_monitors_if_old(Duration::from_secs(4));
        let monitors_changed = self.monitor_out.take_monitors();
        if monitors_changed && self.luma.enabled && self.luma.fullscreen {
            // gewählter Monitor angesteckt oder abgezogen: Ausgabe neu auf Monitor bzw. ins Fenster
            self.monitor_out.restart();
        }
        self.project.track(&self.core);
        // Seitenverhältnis der Vorschauen (Einstellungen, gespeichert im Projekt)
        let aspect = self.aspect();
        self.live.set_aspect(aspect);
        self.pv.set_aspect(aspect);
        self.entry_pv.set_aspect(aspect);
        // Autosave: nur mit Projektdatei, eingeschaltet und nach dem eingestellten Abstand
        if self.project.autosave_due() {
            self.save_project(false);
        }
        if std::env::var_os("BB_RENDER_THUMBS").is_some() && !self.thumbs_requested {
            self.thumbs_requested = true;
            design::request_all_thumbs(self, ctx);
        }
        self.thumbs.update(ctx);
        ctx.request_repaint_after(Duration::from_secs(1));

        egui::SidePanel::left("nav")
            .exact_width(232.0)
            .resizable(false)
            .frame(
                egui::Frame::none()
                    .fill(theme::PANEL)
                    .inner_margin(egui::Margin {
                        left: 14.0,
                        right: 14.0,
                        top: 20.0,
                        bottom: 14.0,
                    })
                    .stroke(egui::Stroke::new(1.0, theme::LINE)),
            )
            .show(ctx, |ui| self.nav(ui));
        egui::TopBottomPanel::top("topbar")
            .exact_height(72.0)
            .frame(
                egui::Frame::none()
                    .fill(theme::TOPBAR)
                    .inner_margin(egui::Margin::symmetric(28.0, 14.0))
                    .stroke(egui::Stroke::new(1.0, theme::LINE)),
            )
            .show(ctx, |ui| self.topbar(ui));
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(theme::BG)
                    .inner_margin(egui::Margin {
                        left: 28.0,
                        right: 28.0,
                        top: 26.0,
                        bottom: 0.0,
                    }),
            )
            .show(ctx, |ui| match self.page {
                Page::Items => items::show(self, ui),
                Page::Design => design::design_page(self, ui),
                Page::Animation => design::animation_page(self, ui),
                Page::Output => pages::output(self, ui),
                Page::Info => pages::info(self, ui),
                Page::Project => pages::project(self, ui),
                Page::Settings => pages::settings(self, ui),
            });
        items::editor_window(self, ctx);
        pages::open_parts_dialog(self, ctx);
        self.notice_dialog(ctx);
        self.quit_dialog(ctx);
    }
}

/// Tastenkürzel-Anfang wie in der früheren Oberfläche: macOS Ctrl+Opt, sonst Strg+Alt
pub fn hotkey_prefix() -> &'static str {
    if cfg!(target_os = "macos") {
        "Ctrl+Opt"
    } else {
        "Strg+Alt"
    }
}

/// Text ohne HTML (Namen und Titel dürfen Auszeichnungen enthalten), Zeilenumbrüche als Leerzeichen
pub fn plain_text(s: &str) -> String {
    let s = s
        .replace("<br>", " ")
        .replace("<br/>", " ")
        .replace("<br />", " ");
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for c in s.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    let out = out
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&amp;", "&");
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// IP-Adresse im lokalen Netz (für Browser-Quellen auf anderen Rechnern). Es wird nichts gesendet.
fn local_ip() -> String {
    std::net::UdpSocket::bind("0.0.0.0:0")
        .and_then(|s| {
            s.connect("192.0.2.1:9")?;
            s.local_addr()
        })
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|_| "127.0.0.1".into())
}

#[cfg(test)]
mod tests {
    #[test]
    fn plain() {
        assert_eq!(
            super::plain_text("<b>Max</b>&nbsp;Muster<br>Zeile"),
            "Max Muster Zeile"
        );
    }
}
