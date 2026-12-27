//! Seiten „Projekt“, „Ausgabe“ und „Info & Anbindung“.

use super::assets::{font, Icon, SEMIBOLD};
use super::monitor_out::Status;
use super::{hotkey_prefix, theme, App};
use crate::core::store::{self, PROJECT_EXT};
use egui::{Color32, RichText, Stroke};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

const SETTING_PROJECT: &str = "projectFile";
const SETTING_RECENT: &str = "recentFiles";
const SETTING_AUTOSAVE: &str = "autosave";
const PARTS: [&str; 4] = ["lowerthirds", "design", "animation", "settings"];

/// Zu welcher Datei der aktuelle Stand gehört und ob er seitdem geändert wurde
pub struct ProjectState {
    pub path: Option<PathBuf>,
    pub dirty: bool,
    saved_rev: u64,
    pub recent: Vec<PathBuf>,
    /// was „Als Datei speichern“ hineinschreibt
    save_parts: [bool; 4],
    /// geöffnete Datei, deren Teile gerade gewählt werden
    pending: Option<(PathBuf, store::ProjectFile, [bool; 4])>,
    /// Zusatz zu den zuletzt benutzten Dateien (Teile, gespeichert am)
    recent_info: HashMap<PathBuf, Option<String>>,
    /// Autosave in die Projektdatei
    pub autosave: Autosave,
    /// wann zuletzt in die Projektdatei gespeichert wurde (Uhrzeit)
    pub last_saved_hm: Option<String>,
    last_save: std::time::Instant,
}

/// Autosave: schreibt alle N Minuten in die Projektdatei, wenn sich etwas geändert hat (nur mit Projektdatei)
#[derive(Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Autosave {
    pub enabled: bool,
    pub minutes: u32,
}

impl Default for Autosave {
    fn default() -> Self {
        Autosave {
            enabled: true,
            minutes: 2,
        }
    }
}

impl ProjectState {
    pub fn load(core: &crate::core::Core) -> Self {
        let p = core.setting(SETTING_PROJECT).unwrap_or(Value::Null);
        let path = p
            .get("path")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(PathBuf::from);
        let dirty = p.get("dirty").and_then(Value::as_bool).unwrap_or(false);
        let recent = core
            .setting(SETTING_RECENT)
            .and_then(|v| v.as_array().cloned())
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(PathBuf::from)
                    .collect()
            })
            .unwrap_or_default();
        let autosave = core
            .setting(SETTING_AUTOSAVE)
            .and_then(|v| serde_json::from_value(v).ok())
            .unwrap_or_default();
        ProjectState {
            path,
            dirty,
            saved_rev: core.revision(),
            recent,
            save_parts: [true; 4],
            pending: None,
            recent_info: HashMap::new(),
            autosave,
            last_saved_hm: None,
            last_save: std::time::Instant::now(),
        }
    }

    pub fn name(&self) -> String {
        self.path
            .as_ref()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default()
    }

    fn persist(&self, core: &crate::core::Core) {
        core.set_setting(
            SETTING_PROJECT,
            json!({ "path": self.path.as_ref().map(|p| p.to_string_lossy()), "dirty": self.dirty }),
        );
        core.set_setting(
            SETTING_RECENT,
            json!(self
                .recent
                .iter()
                .map(|p| p.to_string_lossy())
                .collect::<Vec<_>>()),
        );
    }

    fn remember(&mut self, path: &Path) {
        self.recent.retain(|p| p != path);
        self.recent.insert(0, path.to_path_buf());
        self.recent.truncate(8);
        self.recent_info.remove(path);
    }

    /// Nach jeder Änderung prüfen, ob der Stand noch zur Datei passt
    pub fn track(&mut self, core: &crate::core::Core) {
        if !self.dirty && self.path.is_some() && core.revision() != self.saved_rev {
            self.dirty = true;
            self.persist(core);
        }
    }

    /// Ist es Zeit für Autosave? (Projektdatei da, geändert, Intervall vorbei)
    pub fn autosave_due(&self) -> bool {
        self.autosave.enabled
            && self.dirty
            && self
                .path
                .as_ref()
                .is_some_and(|p| p.extension().is_some_and(|e| e == PROJECT_EXT))
            && self.last_save.elapsed()
                >= std::time::Duration::from_secs(self.autosave.minutes.max(1) as u64 * 60)
    }

    fn mark_saved(&mut self, core: &crate::core::Core, path: &Path) {
        self.last_save = std::time::Instant::now();
        self.last_saved_hm = Some(chrono::Local::now().format("%H:%M").to_string());
        self.path = Some(path.to_path_buf());
        self.dirty = false;
        self.saved_rev = core.revision();
        self.remember(path);
        self.persist(core);
    }
}

fn part_label(app: &App, p: &str) -> String {
    match p {
        "lowerthirds" => app.tr("Bauchbinden"),
        "design" => app.tr("Gestaltung"),
        "settings" => app.tr("Einstellungen"),
        _ => app.tr("Animation"),
    }
}

fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_default()
}

impl App {
    pub fn open_project_dialog(&mut self) {
        let mut d = rfd::FileDialog::new()
            .add_filter(self.tr("Bauchbinder-Projekt"), &[PROJECT_EXT, "json"]);
        if let Some(dir) = self.project.path.as_ref().and_then(|p| p.parent()) {
            d = d.set_directory(dir);
        }
        if let Some(path) = d.pick_file() {
            self.ask_open_parts(&path);
        }
    }

    /// Datei lesen und fragen, welche Teile übernommen werden
    pub fn ask_open_parts(&mut self, path: &Path) {
        match store::read_project(path) {
            Ok(pf) => {
                let has = PARTS.map(|p| pf.parts.iter().any(|x| x == p));
                self.project.pending = Some((path.to_path_buf(), pf, has));
            }
            Err(e) => {
                self.project.recent.retain(|p| p != path);
                self.project.persist(&self.core);
                self.notice = Some((self.tr("Öffnen nicht möglich"), e));
            }
        }
    }

    /// Datei ganz öffnen (beim Start oder Doppelklick auf eine .bbr-Datei)
    pub fn open_project_path(&mut self, path: &Path) {
        match store::read_project(path) {
            Ok(pf) => self.apply_project_file(path, pf, [true; 4]),
            Err(e) => {
                self.project.recent.retain(|p| p != path);
                self.notice = Some((self.tr("Öffnen nicht möglich"), e));
            }
        }
    }

    fn apply_project_file(&mut self, path: &Path, mut pf: store::ProjectFile, take: [bool; 4]) {
        if !take[0] {
            pf.lowerthirds = None;
            pf.groups = None;
        }
        if !take[1] {
            pf.design = None;
        }
        if !take[2] {
            pf.animation = None;
        }
        let settings = if take[3] {
            pf.raw.get("settings").and_then(Value::as_object).cloned()
        } else {
            None
        };
        let whole = pf.lowerthirds.is_some() && pf.design.is_some() && pf.animation.is_some();
        // Datei eines anderen Programms mit Funktionen, die es hier nicht gibt
        let foreign = pf.requires.as_deref().is_some_and(|r| r != super::APP_NAME);
        self.core.open_project_file(pf);
        if let Some(set) = settings {
            for k in store::project_setting_keys() {
                if let Some(v) = set.get(k) {
                    self.core.set_setting(k, v.clone());
                }
            }
            if let Some(a) = set
                .get(SETTING_AUTOSAVE)
                .and_then(|v| serde_json::from_value(v.clone()).ok())
            {
                self.project.autosave = a;
            }
            if let Some(l) = set
                .get(super::monitor_out::SETTING)
                .and_then(|v| serde_json::from_value(v.clone()).ok())
            {
                self.luma = l;
                self.save_luma();
            }
        }
        if whole {
            self.project.mark_saved(&self.core, path);
        } else {
            // nur ein Teil (z. B. der „Look“): der Stand gehört danach zu keiner Datei mehr ganz
            self.project.remember(path);
            self.project.track(&self.core);
            self.project.persist(&self.core);
        }
        if foreign {
            self.notice = Some((self.tr("Datei aus einem anderen Programm"), self.tr("Die Datei nutzt Funktionen, die es hier nicht gibt. Sie wird so gut wie möglich gezeigt.")));
        } else {
            self.show_toast(format!("{} {}", self.tr("Geöffnet:"), file_name(path)));
        }
    }

    /// Ganzes Projekt speichern (in die aktuelle Datei, sonst mit Rückfrage nach dem Namen)
    pub fn save_project(&mut self, ask: bool) {
        self.save_parts(ask, [true; 4]);
    }

    fn save_parts(&mut self, ask: bool, parts: [bool; 4]) {
        let whole = parts[..3] == [true; 3];
        let target = match (&self.project.path, ask || !whole) {
            (Some(p), false) if p.extension().is_some_and(|e| e == PROJECT_EXT) => Some(p.clone()),
            _ => {
                let stem = if whole {
                    self.project
                        .path
                        .as_ref()
                        .and_then(|p| p.file_stem())
                        .map(|s| s.to_string_lossy().to_string())
                        .unwrap_or_else(|| "Bauchbinder".into())
                } else if parts == [false, true, true, false] {
                    self.tr("Look")
                } else {
                    self.tr("Bauchbinden")
                };
                let mut d = rfd::FileDialog::new()
                    .add_filter(self.tr("Bauchbinder-Projekt"), &[PROJECT_EXT])
                    .set_file_name(format!("{stem}.{PROJECT_EXT}"));
                if let Some(dir) = self.project.path.as_ref().and_then(|p| p.parent()) {
                    d = d.set_directory(dir);
                }
                d.save_file().map(|p| {
                    if p.extension().is_none() {
                        p.with_extension(PROJECT_EXT)
                    } else {
                        p
                    }
                })
            }
        };
        let Some(path) = target else { return };
        let list: Vec<&str> = PARTS
            .iter()
            .zip(parts)
            .filter(|(_, on)| *on)
            .map(|(p, _)| *p)
            .collect();
        match self.core.with(|st| store::write_project(&path, st, &list)) {
            Ok(()) => {
                if whole {
                    self.project.mark_saved(&self.core, &path);
                } else {
                    self.project.remember(&path);
                    self.project.persist(&self.core);
                }
                self.show_toast(format!("{} {}", self.tr("Gespeichert:"), file_name(&path)));
            }
            Err(e) => self.notice = Some((self.tr("Speichern nicht möglich"), e)),
        }
    }
}

/// Zeile Beschriftung – Wert (wie in „Aktuelles Projekt“)
fn kv(ui: &mut egui::Ui, k: &str, v: impl Into<egui::WidgetText>) {
    ui.horizontal(|ui| {
        ui.add_sized(
            [90.0, 22.0],
            egui::Label::new(RichText::new(k).color(theme::MUTED)),
        );
        ui.label(v);
    });
}

pub(super) fn note(ui: &mut egui::Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).color(theme::SOFT)).wrap());
}

fn page<R>(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::ScrollArea::vertical()
        .id_salt("page")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let w = ui.available_width().min(880.0);
            ui.set_width(w);
            ui.spacing_mut().item_spacing.y = 12.0;
            let r = add(ui);
            ui.add_space(28.0);
            r
        })
        .inner
}

// ------------------------------------------------------------------ Projekt

// ------------------------------------------------------------------ Einstellungen

const SETTINGS_SUB: &str = "Sprache und Darstellung";

pub fn settings(app: &mut App, ui: &mut egui::Ui) {
    theme::h1(
        ui,
        &app.tr("Einstellungen"),
        &app.tr(SETTINGS_SUB),
    );
    ui.add_space(12.0);
    page(ui, |ui| {
        theme::set(ui, &app.tr("Sprache"), "", |ui| {
            let mut lang = app.lang();
            if theme::seg(
                ui,
                &mut lang,
                &[
                    ("de".to_string(), "Deutsch".to_string()),
                    ("en".to_string(), "English".to_string()),
                ],
            ) {
                app.core.set_lang(&lang);
            }
        });
        ui.add_space(12.0);
        theme::set(ui, &app.tr("Bildformat der Vorschauen"), "", |ui| {
            let mut cur = format!("{}:{}", app.aspect().0, app.aspect().1);
            let opts: Vec<(String, String)> = super::ASPECTS
                .iter()
                .map(|a| (a.0.to_string(), a.0.to_string()))
                .collect();
            if theme::seg(ui, &mut cur, &opts) {
                app.core.set_setting("aspect", json!(cur));
            }
        });
    });
}

pub fn project(app: &mut App, ui: &mut egui::Ui) {
    app.project.track(&app.core);
    theme::h1(
        ui,
        &app.tr("Projekt"),
        &app.tr("Speichern, öffnen und Teile zwischen Projekten austauschen"),
    );
    ui.add_space(12.0);
    page(ui, |ui| {
        theme::set(ui, &app.tr("Aktuelles Projekt"), "", |ui| {
            let file = match &app.project.path {
                Some(p) => RichText::new(p.to_string_lossy()).monospace(),
                None => {
                    RichText::new(app.tr("Noch nicht als Datei gespeichert")).color(theme::SOFT)
                }
            };
            kv(ui, &app.tr("Datei"), file);
            let stand = match (&app.project.path, app.project.dirty) {
                (None, _) => RichText::new(app.tr("nicht gespeichert")).color(theme::WARN),
                (Some(_), true) => {
                    RichText::new(app.tr("geändert seit dem Speichern")).color(theme::WARN)
                }
                (Some(_), false) => RichText::new(app.tr("gespeichert")).color(theme::SOFT),
            };
            kv(ui, &app.tr("Stand"), stand);
            ui.add_space(4.0);
            // Autosave
            let mut a = app.project.autosave;
            ui.horizontal(|ui| {
                theme::switch(ui, &mut a.enabled);
                ui.label(RichText::new(app.tr("Autosave")).font(font(SEMIBOLD, 14.5)));
                ui.add_enabled_ui(a.enabled, |ui| {
                    ui.label(RichText::new(app.tr("alle")).color(theme::SOFT));
                    theme::seg(
                        ui,
                        &mut a.minutes,
                        &[1, 2, 5, 10, 15].map(|m| (m, format!("{m} min"))),
                    );
                });
            });
            if a != app.project.autosave {
                app.project.autosave = a;
                app.core.set_setting(
                    SETTING_AUTOSAVE,
                    serde_json::to_value(a).unwrap_or_default(),
                );
            }
            note(
                ui,
                &if app.project.path.is_none() {
                    app.tr("Autosave speichert in die Projektdatei – es beginnt, sobald das Projekt einmal als Datei gespeichert ist.")
                } else {
                    app.autosave_text()
                },
            );
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if theme::button(ui, theme::Kind::Go, None, &app.tr("Speichern")).clicked() {
                    app.save_project(false);
                }
                if theme::button(ui, theme::Kind::Plain, Some(Icon::Plus), &app.tr("Neues Projekt")).clicked() {
                    app.choice = Some(super::Choice {
                        title: app.tr("Neues Projekt"),
                        text: app.tr("Neues Projekt anfangen? Bauchbinden, Gestaltung und Animation werden auf den Anfangszustand gesetzt. Was nicht als Datei gespeichert ist, geht verloren."),
                        buttons: vec![(app.tr("Neues Projekt"), theme::Kind::Live), (app.tr("Abbrechen"), theme::Kind::Plain)],
                        on_pick: Box::new(|app, i| {
                            if i == 0 {
                                app.core.new_project();
                                app.project.path = None;
                                app.project.dirty = false;
                                app.project.persist(&app.core);
                            }
                        }),
                    });
                }
            });
        });
        let n = app.core.with(|s| s.lowerthirds.len());
        theme::set(
            ui,
            &app.tr("Als Datei speichern"),
            &app.tr("wähle, was in die Datei soll"),
            |ui| {
                let presets = [
                    ([true, true, true, true], app.tr("Ganzes Projekt")),
                    (
                        [false, true, true, false],
                        app.tr("Nur der Look (Gestaltung + Animation)"),
                    ),
                    ([true, false, false, false], app.tr("Nur die Bauchbinden")),
                ];
                let mut parts = app.project.save_parts;
                if theme::seg(ui, &mut parts, &presets) {
                    app.project.save_parts = parts;
                }
                ui.add_space(4.0);
                let count = if app.en() {
                    format!(
                        "{n} {}",
                        if n == 1 {
                            "lower third"
                        } else {
                            "lower thirds"
                        }
                    )
                } else {
                    format!("{n} {}", if n == 1 { "Bauchbinde" } else { "Bauchbinden" })
                };
                let rows = [
                    (app.tr("Bauchbinden"), count),
                    (app.tr("Gestaltung"), app.tr("Aussehen")),
                    (
                        app.tr("Animation"),
                        app.tr("Ein- und Ausblenden, Wechsel zur nächsten Bauchbinde"),
                    ),
                    (
                        app.tr("Einstellungen"),
                        app.tr(
                            "Ausgänge (Monitor, Fenster oder Vollbild, Luma-Farbe) und Autosave",
                        ),
                    ),
                ];
                for (i, (label, sub)) in rows.into_iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.checkbox(
                            &mut app.project.save_parts[i],
                            RichText::new(label).font(font(SEMIBOLD, 14.5)),
                        );
                        ui.label(RichText::new(sub).color(theme::MUTED));
                    });
                }
                let parts = app.project.save_parts;
                let any = parts.iter().any(|p| *p);
                let txt = if parts[..3] == [true; 3] {
                    app.tr("Die Datei enthält alles. Sie wird zur aktuellen Projektdatei, in die „Speichern“ künftig schreibt.")
                } else if any {
                    app.tr("Die Datei enthält nur einen Teil. Beim Öffnen in einem anderen Projekt ersetzt sie nur diesen Teil.")
                } else {
                    app.tr("Wähle mindestens einen Teil.")
                };
                note(ui, &txt);
                if theme::button_ex(
                    ui,
                    theme::Kind::Raised,
                    None,
                    &app.tr("Speichern unter …"),
                    44.0,
                    0.0,
                    any,
                )
                .clicked()
                    && any
                {
                    app.save_parts(true, parts);
                }
            },
        );
        theme::set(
            ui,
            &app.tr("Datei öffnen"),
            &app.tr("du entscheidest, was daraus übernommen wird"),
            |ui| {
                if theme::button(
                    ui,
                    theme::Kind::Plain,
                    Some(Icon::Project),
                    &app.tr("Datei wählen …"),
                )
                .clicked()
                {
                    app.open_project_dialog();
                }
                if !app.project.recent.is_empty() {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(app.tr("Zuletzt benutzt"))
                            .font(font(SEMIBOLD, 14.0))
                            .color(theme::SOFT),
                    );
                    let recent = app.project.recent.clone();
                    for p in recent {
                        let info = app
                            .project
                            .recent_info
                            .entry(p.clone())
                            .or_insert_with(|| recent_info(&p))
                            .clone();
                        let mut open = false;
                        egui::Frame::none()
                            .fill(theme::BG)
                            .stroke(Stroke::new(1.0, theme::LINE))
                            .rounding(8.0)
                            .inner_margin(egui::Margin::symmetric(12.0, 8.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.vertical(|ui| {
                                        ui.spacing_mut().item_spacing.y = 2.0;
                                        ui.label(
                                            RichText::new(file_name(&p)).font(font(SEMIBOLD, 14.5)),
                                        );
                                        let sub = match &info {
                                            Some(i) => translate_parts(app, i),
                                            None => app.tr("nicht gefunden"),
                                        };
                                        ui.label(RichText::new(sub).size(12.5).color(theme::MUTED))
                                            .on_hover_text(p.to_string_lossy());
                                    });
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            open = theme::button_ex(
                                                ui,
                                                theme::Kind::Plain,
                                                None,
                                                &app.tr("Öffnen"),
                                                38.0,
                                                0.0,
                                                info.is_some(),
                                            )
                                            .clicked()
                                                && info.is_some();
                                        },
                                    );
                                });
                            });
                        if open {
                            app.ask_open_parts(&p);
                        }
                    }
                }
            },
        );
    });
}

/// Teile und Datum einer Datei für „Zuletzt benutzt“ (Teile als Schlüssel, übersetzt beim Zeigen)
fn recent_info(p: &Path) -> Option<String> {
    let pf = store::read_project(p).ok()?;
    let when = pf
        .raw
        .get("savedAt")
        .and_then(Value::as_str)
        .and_then(store::parse_iso_ms)
        .and_then(|ms| chrono::DateTime::from_timestamp_millis(ms as i64))
        .map(|d| {
            d.with_timezone(&chrono::Local)
                .format("%d.%m.%Y, %H:%M")
                .to_string()
        });
    Some(format!(
        "{}|{}",
        pf.parts.join(","),
        when.unwrap_or_default()
    ))
}

fn translate_parts(app: &App, info: &str) -> String {
    let (parts, when) = info.split_once('|').unwrap_or((info, ""));
    let names: Vec<String> = parts
        .split(',')
        .filter(|s| !s.is_empty())
        .map(|p| part_label(app, p))
        .collect();
    let names = if names.len() == 3 {
        app.tr("Ganzes Projekt")
    } else {
        names.join(" + ")
    };
    if when.is_empty() {
        names
    } else if app.en() {
        format!("{names} · {when}")
    } else {
        format!("{names} · {when} Uhr")
    }
}

/// Rückfrage nach dem Öffnen: welche Teile der Datei übernommen werden
pub fn open_parts_dialog(app: &mut App, ctx: &egui::Context) {
    let Some((path, has, mut take)) = app
        .project
        .pending
        .as_ref()
        .map(|(p, f, t)| (p.clone(), PARTS.map(|x| f.parts.iter().any(|y| y == x)), *t))
    else {
        return;
    };
    let mut result = None;
    let title = app.tr("Datei öffnen");
    let r = super::dialog::Dialog::new("open-parts", title).size(500.0, 300.0).show(ctx, |ui| {
        ui.label(RichText::new(file_name(&path)).monospace().color(theme::SOFT));
        ui.add_space(8.0);
        ui.label(app.tr("Was soll aus der Datei übernommen werden?"));
        for (i, p) in PARTS.iter().enumerate() {
            ui.add_enabled_ui(has[i], |ui| {
                let label = if has[i] { part_label(app, p) } else { format!("{} – {}", part_label(app, p), app.tr("nicht in der Datei")) };
                ui.checkbox(&mut take[i], label);
            });
        }
        if take[0] {
            ui.label(RichText::new(app.tr("Die Bauchbinden der Datei ersetzen die jetzige Liste; was ON AIR ist, wird ausgeblendet.")).size(13.0).color(theme::WARN));
        }
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let any = take.iter().any(|t| *t);
            if theme::button_ex(ui, theme::Kind::Go, None, &app.tr("Übernehmen"), 44.0, 0.0, any).clicked() && any {
                result = Some(true);
            }
            if theme::button(ui, theme::Kind::Plain, None, &app.tr("Abbrechen")).clicked() {
                result = Some(false);
            }
        });
    });
    if r.should_close() {
        result = Some(false);
    }
    if let Some((_, _, t)) = app.project.pending.as_mut() {
        *t = take;
    }
    match result {
        Some(true) => {
            if let Some((p, pf, t)) = app.project.pending.take() {
                app.apply_project_file(&p, pf, t);
            }
        }
        Some(false) => app.project.pending = None,
        None => {}
    }
}

// ------------------------------------------------------------------ Ausgabe

/// Kleine Kennzeichnung wie „IMMER AKTIV“, „AUS“, „AN“
pub(super) fn badge(ui: &mut egui::Ui, text: &str, on: bool) {
    let (fill, fg) = if on {
        (Color32::from_rgb(0x12, 0x2B, 0x20), theme::GO)
    } else {
        (theme::RAISED, theme::SOFT)
    };
    theme::pill(ui, text, fill, fg, None);
}

pub(super) fn card_head(ui: &mut egui::Ui, title: &str, badge_text: &str, on: bool) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).font(font(SEMIBOLD, 16.0)));
        if !badge_text.is_empty() {
            badge(ui, badge_text, on);
        }
    });
}

/// Adresse mit Knopf „Adresse kopieren“
pub(super) fn link_box(app: &mut App, ui: &mut egui::Ui, title: &str, sub: &str, url: &str) {
    let mut copy = false;
    egui::Frame::none()
        .fill(theme::BG)
        .stroke(Stroke::new(1.0, theme::LINE))
        .rounding(10.0)
        .inner_margin(12.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new(title).font(font(SEMIBOLD, 14.5)));
                    ui.label(RichText::new(sub).size(13.0).color(theme::SOFT));
                    ui.add_space(4.0);
                    ui.label(RichText::new(url).monospace().color(theme::TEXT));
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    copy = theme::button(
                        ui,
                        theme::Kind::Plain,
                        Some(Icon::Copy),
                        &app.tr("Adresse kopieren"),
                    )
                    .clicked();
                });
            });
        });
    if copy {
        ui.ctx().copy_text(url.to_string());
        app.show_toast(app.tr("Adresse kopiert"));
    }
}

pub fn output(app: &mut App, ui: &mut egui::Ui) {
    app.monitor_out
        .refresh_monitors_if_old(std::time::Duration::from_secs(3));
    theme::h1(
        ui,
        &app.tr("Ausgabe"),
        &app.tr("Wohin die Bauchbinden gesendet werden"),
    );
    ui.add_space(12.0);
    let base = format!("http://127.0.0.1:{}", app.port);
    let net = if app.en() {
        format!(
            "instead of 127.0.0.1 use this computer's address in the network: {}.",
            app.ip
        )
    } else {
        format!(
            "statt 127.0.0.1 die Adresse dieses Rechners im Netzwerk nehmen: {}.",
            app.ip
        )
    };
    page(ui, |ui| {
        // Testbild
        let on = app.core.with(|s| s.test_pattern.pgm);
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            #[allow(unused_mut)]
            let mut any = on;
            card_head(ui, &app.tr("Testbild"), if any { "AN" } else { "AUS" }, any);
            {
                ui.label(
                    RichText::new(app.tr("Alle Ausgänge: Browser-Quelle und Luma-Key"))
                        .color(theme::SOFT),
                );
                let label = if on {
                    app.tr("Testbild beenden")
                } else {
                    app.tr("Testbild zeigen")
                };
                if theme::button(
                    ui,
                    if on {
                        theme::Kind::Live
                    } else {
                        theme::Kind::Raised
                    },
                    None,
                    &label,
                )
                .clicked()
                {
                    app.core.set_test_pattern(!on);
                }
            }
            theme::bullet(
                ui,
                &app.tr("Wofür:"),
                &app.tr("Am Mischer prüfen, ob alles richtig verkabelt ist."),
            );
            theme::bullet(
                ui,
                &app.tr("Was du siehst:"),
                &app.tr(
                    "Jeder Ausgang zeigt groß seinen Namen, z. B. „BAUCHBINDER · BROWSER-QUELLE“.",
                ),
            );
            theme::bullet(
                ui,
                &app.tr("Zu sehen:"),
                &app.tr("Farbbalken, Raster und die sicheren Bereiche."),
            );
            theme::bullet(
                ui,
                "",
                &app.tr("Nach einem Neustart der App ist das Testbild aus."),
            );
        });
        // Browser-Quelle
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            card_head(
                ui,
                &app.tr("Browser-Quelle (OBS, vMix)"),
                &app.tr("IMMER AKTIV"),
                true,
            );
            link_box(
                app,
                ui,
                &app.tr("Ausgabe"),
                &app.tr("Zeigt, was ON AIR ist."),
                &base,
            );
            theme::bullet(
                ui,
                &app.tr("So geht’s:"),
                &app.tr("Adresse kopieren und in OBS oder vMix als Browser-Quelle einfügen."),
            );
            theme::bullet(
                ui,
                &app.tr("Größe:"),
                &app.tr("1920 × 1080 einstellen – oder die Größe deines Bildes (16:9)."),
            );
            theme::bullet(
                ui,
                &app.tr("Hintergrund:"),
                &app.tr("durchsichtig – die Bauchbinde liegt direkt über deinem Bild."),
            );
            theme::bullet(ui, &app.tr("Anderer Rechner:"), &net);
        });
        // Luma-Key
        theme::card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            card_head(ui, &app.tr("Luma-Key (Hardware-Mischer)"), &app.tr("IMMER AKTIV"), true);
            note(ui, &app.tr("Die Bauchbinde auf einer Hintergrundfarbe – der Mischer stanzt die Farbe aus. Die Farbe gilt für die Adresse und für die Ausgabe auf einem Monitor."));
            luma_color(app, ui);
            let cname = luma_color_name(app);
            let title = if app.en() { format!("Output on {cname}") } else { format!("Ausgabe auf {cname}") };
            link_box(app, ui, &title, &app.tr("Zeigt, was ON AIR ist – auf der gewählten Hintergrundfarbe."), &format!("{base}/luma"));
            theme::bullet(ui, &app.tr("So geht’s:"), &app.tr("Adresse in einem Browser im Vollbild öffnen (z. B. mit F11) – auf dem Bildschirm-Ausgang, der zum Mischer geht. Oder in vMix/OBS als Quelle verwenden und von dort ausgeben. Noch einfacher: unten die Ausgabe auf einem Monitor einschalten."));
            theme::bullet(ui, &app.tr("Am Mischer:"), &app.tr("diesen Eingang als Luma- oder Farb-Key einrichten und so einstellen, dass die Hintergrundfarbe verschwindet."));
            theme::bullet(ui, &app.tr("Gestaltung:"), &app.tr("die Bauchbinde sollte sich deutlich von der Hintergrundfarbe abheben – Flächen in ähnlicher Farbe werden mit ausgestanzt."));
            theme::bullet(ui, &app.tr("Anderer Rechner:"), &net);
            ui.add_space(6.0);
            monitor_output(app, ui);
        });
    });
}

const LUMA_PRESETS: [(&str, &str); 3] = [
    ("#000000", "Schwarz"),
    ("#0047BB", "Blau"),
    ("#00B140", "Grün"),
];

fn luma_color_name(app: &App) -> String {
    let bg = app.luma.bg.to_uppercase();
    LUMA_PRESETS
        .iter()
        .find(|(h, _)| *h == bg)
        .map(|(_, n)| app.tr(n))
        .unwrap_or_else(|| format!("{} {bg}", app.tr("Farbe")))
}

/// Hintergrundfarbe des Luma-Keys: Schwarz, Blau, Grün oder eine eigene Farbe (für /luma und den Monitor-Ausgang)
fn luma_color(app: &mut App, ui: &mut egui::Ui) {
    let mut s = app.luma.clone();
    let bg = s.bg.to_uppercase();
    let mut cur = if LUMA_PRESETS.iter().any(|(h, _)| *h == bg) {
        bg.clone()
    } else {
        "custom".to_string()
    };
    let mut opts: Vec<(String, String)> = LUMA_PRESETS
        .iter()
        .map(|(h, n)| (h.to_string(), app.tr(n)))
        .collect();
    opts.push(("custom".into(), app.tr("Eigene Farbe")));
    ui.horizontal(|ui| {
        ui.label(RichText::new(app.tr("Hintergrundfarbe")).color(theme::SOFT));
        if theme::seg(ui, &mut cur, &opts) {
            if cur == "custom" {
                // eigene Farbe: mit der zuletzt eigenen beginnen
                s.bg = app
                    .core
                    .setting("lumaCustomColor")
                    .and_then(|v| v.as_str().map(str::to_string))
                    .unwrap_or_else(|| "#FF00FF".into());
            } else {
                s.bg = cur.clone();
            }
        }
        if super::widgets::color_field(ui, &mut s.bg, "luma-bg") {
            app.core.set_setting("lumaCustomColor", json!(s.bg));
        }
    });
    if s != app.luma {
        app.luma = s;
        app.save_luma();
    }
}

/// Luma-Key direkt auf einem Monitor ausgeben (ohne Browser): Monitor, Vollbild/Fenster
fn monitor_output(app: &mut App, ui: &mut egui::Ui) {
    super::widgets::inner_box().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let mut s = app.luma.clone();
        ui.horizontal(|ui| {
            theme::switch(ui, &mut s.enabled);
            ui.label(RichText::new(app.tr("Auf einem Monitor ausgeben")).font(font(SEMIBOLD, 14.5)));
            let on = matches!(app.monitor_out.luma.status, Status::Running);
            badge(ui, if on { "AN" } else { "AUS" }, on);
        });
        note(ui, &app.tr("Ohne Browser: Bauchbinder gibt den Luma-Key selbst auf dem gewählten Monitor aus – mit der Bildwiederholrate des Monitors."));
        ui.add_space(4.0);
        egui::Grid::new("luma-grid").num_columns(2).spacing([14.0, 10.0]).show(ui, |ui| {
            ui.label(RichText::new(app.tr("Monitor")).color(theme::SOFT));
            super::widgets::monitor_combo(app, ui, &mut s.monitor, "luma-monitor", None);
            ui.end_row();
            ui.label(RichText::new(app.tr("Anzeige")).color(theme::SOFT));
            theme::seg(ui, &mut s.fullscreen, &[(true, app.tr("Vollbild")), (false, app.tr("Fenster"))]);
            ui.end_row();
        });
        if s != app.luma {
            app.luma = s;
            app.save_luma();
        }
        let missing = app.luma.enabled && app.luma.fullscreen && !app.luma.monitor.is_empty() && !app.monitor_out.monitor_present(&app.luma.monitor) && !app.monitor_out.monitors.is_empty();
        let warning = if missing {
            Some(app.tr("Der gewählte Monitor ist nicht angeschlossen – die Ausgabe läuft im Fenster und wechselt von selbst, sobald er wieder da ist."))
        } else if app.luma.fullscreen && app.luma.monitor.is_empty() {
            Some(app.tr("Läuft im Fenster – für Vollbild einen Monitor wählen."))
        } else {
            None
        };
        if super::widgets::output_status(app, ui, &app.monitor_out.luma.status.clone(), warning, None) {
            app.monitor_out.restart();
        }
    });
}

// ------------------------------------------------------------------ Info & Anbindung

pub fn info(app: &mut App, ui: &mut egui::Ui) {
    theme::h1(
        ui,
        &app.tr("Info & Anbindung"),
        &app.tr("Companion, Schnittstelle und Tastenkürzel"),
    );
    ui.add_space(12.0);
    let port = app.port;
    page(ui, |ui| {
        theme::set(ui, &app.tr("Bitfocus Companion (ab Version 4)"), "", |ui| {
            note(ui, &app.tr("Mit dem Bauchbinder-Modul steuerst du Bauchbinder aus Companion – über eine Bedienoberfläche mit Tasten oder die Web-Tasten von Companion. Das Modul holt die Namen direkt aus Bauchbinder und zeigt auf jeder Taste, ob die Bauchbinde ON AIR ist."));
            let items = [
                ("Installieren:", "Das Modul gibt es als eigenen Download (Datei bauchbinder-companion-….tgz). In Companion links „Modules“ wählen, „Import module package“ klicken und die Datei laden. Ist dieselbe Version schon installiert, sie dort vorher entfernen – Companion nimmt eine Version nicht zweimal an."),
                ("Verbindung anlegen:", "unter „Connections“ das Modul „Bauchbinder“ hinzufügen. Läuft Companion auf demselben Rechner: IP-Adresse 127.0.0.1, Port 5001. Auf einem anderen Rechner die IP-Adresse dieses Rechners eintragen. Bauchbinder muss laufen, sonst zeigen die Tasten „OFFLINE“. Unter „Sprache / Language“ wählst du Deutsch oder English für alle Texte und die Beschriftung der Tasten."),
                ("Aktion „Bauchbinde“:", "Zuordnung: „Feste Bauchbinde“ – die Taste bleibt bei der Person, auch wenn die Liste umsortiert oder der Name geändert wird – oder „Platz in der Liste“ – die Taste zeigt, wer gerade an dieser Stelle steht. Beim Drücken: nur rein oder rein/raus umschalten. Das Tastenbild („Aussehen: Bauchbinde“) richtet sich von selbst nach dieser Aktion – die Bauchbinde wird nur einmal gewählt."),
                ("Steuer-Aktionen:", "Ausblenden und PANIC (alles sofort weg)."),
                ("Fertige Tasten (Presets):", "unter „Presets“ → Bauchbinder: Steuerung (Status, Anzahl, ON AIR, ON AIR Name, ON AIR Titel, Ausblenden, PANIC), „Program – feste Bauchbinde“ (je Person aus der Liste eine Taste, sie bleibt bei der Person) sowie „Program“ und „Program umschalten“ für Platz 1–64 (die Taste zeigt, wer gerade an diesem Platz steht). Bei mehr als 64 Bauchbinden in der Aktion „Platz in der Liste“ wählen und die Nummer eintippen."),
                ("Farben auf den Tasten:", "Das Modul zeichnet die Tasten selbst. Rot = ON AIR, gelb = blendet gerade aus bzw. Standzeit läuft gleich ab („Aus in N s“), orange = keine Verbindung („OFFLINE“) oder Bauchbinde fehlt, blaues Band = reine Anzeige, grau = Drücken hat gerade keine Wirkung. Program-Tasten tragen oben „PGM n“; „leer“ = an diesem Platz steht keine Bauchbinde."),
                ("Variablen für eigene Tasten-Texte:", "zum Beispiel Name und Titel dessen, was ON AIR ist, die Sekunden bis zum automatischen Ausblenden, die Anzahl der Bauchbinden sowie Name, Titel und Gruppe für Platz 1–64."),
            ];
            for (b, r) in items {
                theme::bullet(ui, &app.tr(b), &app.tr(r));
            }
        });
        theme::set(
            ui,
            &app.tr("HTTP-Schnittstelle (für „Generic HTTP“ und andere Werkzeuge)"),
            "",
            |ui| {
                note(ui, &app.tr("Jedes Werkzeug, das HTTP-Anfragen senden kann, kann Bauchbinder steuern – zum Beispiel das Companion-Modul „Generic HTTP“, eine Mediensteuerung oder ein eigenes Skript. Von einem anderen Rechner aus statt 127.0.0.1 die IP-Adresse dieses Rechners verwenden."));
                ui.add_space(4.0);
                let rows = vec![
                (format!("http://127.0.0.1:{port}/v1/"), app.tr("Basis-Adresse")),
                ("GET list".to_string(), app.tr("Liste aller Bauchbinden mit Nummer, fester Kennung (uid), Name, Titel und Gruppe, dazu was ON AIR ist und in wie vielen Sekunden automatisch ausgeblendet wird")),
                ("POST show/X".to_string(), app.tr("Bauchbinde X auf Sendung bringen, z. B. „show/1“")),
                ("POST hide".to_string(), app.tr("Ausblenden")),
                ("POST cut".to_string(), app.tr("Alles sofort und ohne Animation vom Programm nehmen")),
            ];
                table(ui, "http", rows);
                note(ui, &app.tr("X ist die Nummer in der Liste (ab 1). Wird die Liste umsortiert, ändern sich die Nummern."));
            },
        );
        theme::set(ui, &app.tr("Ausgabe an OBS, vMix und Mischer"), "", |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing.x = 0.0;
                ui.label(RichText::new(app.tr("Die Browser-Quelle für OBS und vMix, die Luma-Ausgabe für den Mischer und das Testbild findest du auf der Seite")).color(theme::SOFT));
                ui.label(" ");
                if ui.link(app.tr("Ausgabe")).clicked() {
                    app.page = super::Page::Output;
                }
                ui.label(RichText::new(".").color(theme::SOFT));
            });
        });
        theme::set(ui, &app.tr("Tastenkürzel"), "", |ui| {
            let p = hotkey_prefix();
            let cmd = if cfg!(target_os = "macos") {
                "Cmd"
            } else {
                "Strg"
            };
            let undo = if app.en() {
                format!("On the “Lower thirds” page: undo the last change to the list (redo: {cmd}+Shift+Z)")
            } else {
                format!("Auf der Seite „Bauchbinden“: letzte Änderung an der Liste rückgängig machen (wiederholen: {cmd}+Umschalt+Z)")
            };
            let rows = vec![
                (
                    format!("{p}+1 … 9"),
                    app.tr("Bauchbinde mit dieser Nummer einblenden"),
                ),
                (format!("{p}+0"), app.tr("Ausblenden")),
                (
                    format!("{p}+{}", app.tr("Rücktaste")),
                    app.tr("PANIC: alles sofort ohne Animation vom Programm nehmen"),
                ),
                (format!("{cmd}+Z"), undo),
            ];
            table(ui, "keys", rows);
            note(
                ui,
                &app.tr("Die Kürzel funktionieren auch, wenn die App im Hintergrund läuft."),
            );
        });
    });
}

fn table(ui: &mut egui::Ui, id: &str, rows: Vec<(String, String)>) {
    egui::Grid::new(id)
        .num_columns(2)
        .spacing([18.0, 10.0])
        .show(ui, |ui| {
            for (a, b) in rows {
                egui::Frame::none()
                    .fill(theme::RAISED)
                    .rounding(6.0)
                    .inner_margin(egui::Margin::symmetric(8.0, 4.0))
                    .show(ui, |ui| {
                        ui.label(RichText::new(a).monospace().size(13.0));
                    });
                ui.add(egui::Label::new(RichText::new(b).color(theme::SOFT)).wrap());
                ui.end_row();
            }
        });
}
