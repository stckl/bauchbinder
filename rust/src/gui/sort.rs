//! Fenster „Liste ordnen“: schnell sortieren, Gruppen verwalten (anlegen, umbenennen, löschen, ordnen),
//! mehrere Bauchbinden auswählen und in eine Gruppe legen, ganz nach oben/unten, duplizieren, löschen.
//! Gearbeitet wird an einer Kopie; erst „Übernehmen“ ändert die Liste.

use super::assets::{font, tr, Icon, BOLD, MEDIUM, SEMIBOLD};
use super::items::group_of;
use super::{plain_text, theme};
use egui::{Color32, RichText, Sense, Stroke};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

pub enum Outcome {
    Open,
    Cancel,
    Apply(Vec<Value>, Vec<String>),
}

pub struct SortDialog {
    /// Bauchbinden je Gruppe ("" = ohne Gruppe) und die Reihenfolge der Gruppen
    blocks: HashMap<String, Vec<Value>>,
    order: Vec<String>,
    initial: (Vec<Value>, Vec<String>),
    selected: HashSet<String>,
    search: String,
    note: String,
    new_group: String,
    renaming: Option<(String, String)>,
    deleting: Option<String>,
    move_target_new: String,
    confirm_close: bool,
    new_uids: HashSet<String>,
}

fn uid(v: &Value) -> String {
    v.get("uid")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn name_of(v: &Value) -> String {
    plain_text(v.get("name").and_then(Value::as_str).unwrap_or(""))
}

fn title_of(v: &Value) -> String {
    plain_text(v.get("title").and_then(Value::as_str).unwrap_or(""))
}

fn cmp_text(a: &str, b: &str) -> std::cmp::Ordering {
    a.to_lowercase().cmp(&b.to_lowercase())
}

impl SortDialog {
    pub fn new(items: &[Value], groups: &[String]) -> Self {
        let mut blocks: HashMap<String, Vec<Value>> = HashMap::new();
        let mut order = Vec::new();
        let add = |g: &str, order: &mut Vec<String>, blocks: &mut HashMap<String, Vec<Value>>| {
            if !blocks.contains_key(g) {
                blocks.insert(g.to_string(), Vec::new());
                order.push(g.to_string());
            }
        };
        for it in items {
            let g = group_of(it);
            add(&g, &mut order, &mut blocks);
            blocks.get_mut(&g).expect("Gruppe").push(it.clone());
        }
        for g in groups.iter().filter(|g| !g.is_empty()) {
            add(g, &mut order, &mut blocks);
        }
        add("", &mut order, &mut blocks);
        let mut d = SortDialog {
            blocks,
            order,
            initial: (Vec::new(), Vec::new()),
            selected: HashSet::new(),
            search: String::new(),
            note: String::new(),
            new_group: String::new(),
            renaming: None,
            deleting: None,
            move_target_new: String::new(),
            confirm_close: false,
            new_uids: HashSet::new(),
        };
        d.initial = d.result();
        d
    }

    fn flat(&self) -> Vec<Value> {
        self.order
            .iter()
            .flat_map(|g| self.blocks.get(g).cloned().unwrap_or_default())
            .collect()
    }

    fn result(&self) -> (Vec<Value>, Vec<String>) {
        (
            self.flat(),
            self.order
                .iter()
                .filter(|g| !g.is_empty())
                .cloned()
                .collect(),
        )
    }

    fn changed(&self) -> bool {
        self.result() != self.initial
    }

    fn sync_groups(&mut self) {
        for (g, list) in self.blocks.iter_mut() {
            for it in list.iter_mut() {
                if let Some(o) = it.as_object_mut() {
                    if g.is_empty() {
                        o.remove("group");
                    } else {
                        o.insert("group".into(), json!(g));
                    }
                }
            }
        }
    }

    fn quick(&mut self, how: &str, dir: i32) {
        for list in self.blocks.values_mut() {
            match how {
                "reverse" => list.reverse(),
                "title" => list.sort_by(|a, b| {
                    if dir > 0 {
                        cmp_text(&title_of(a), &title_of(b))
                    } else {
                        cmp_text(&title_of(b), &title_of(a))
                    }
                }),
                _ => list.sort_by(|a, b| {
                    if dir > 0 {
                        cmp_text(&name_of(a), &name_of(b))
                    } else {
                        cmp_text(&name_of(b), &name_of(a))
                    }
                }),
            }
        }
        self.note.clear();
    }

    fn move_selected_to(&mut self, g: &str) {
        let sel: Vec<Value> = self
            .flat()
            .into_iter()
            .filter(|it| self.selected.contains(&uid(it)) && group_of(it) != g)
            .collect();
        if !self.blocks.contains_key(g) {
            self.blocks.insert(g.to_string(), Vec::new());
            self.order.push(g.to_string());
        }
        let ids: HashSet<String> = sel.iter().map(uid).collect();
        for (k, list) in self.blocks.iter_mut() {
            if k != g {
                list.retain(|it| !ids.contains(&uid(it)));
            }
        }
        self.blocks.get_mut(g).expect("Gruppe").extend(sel);
        self.sync_groups();
        self.selected.clear();
    }

    fn to_edge(&mut self, top: bool) {
        for list in self.blocks.values_mut() {
            let (mut sel, rest): (Vec<Value>, Vec<Value>) = list
                .drain(..)
                .partition(|it| self.selected.contains(&uid(it)));
            if top {
                sel.extend(rest);
                *list = sel;
            } else {
                let mut r = rest;
                r.extend(sel);
                *list = r;
            }
        }
    }

    fn duplicate(&mut self, copy_word: &str) {
        for list in self.blocks.values_mut() {
            let mut out = Vec::new();
            for it in list.drain(..) {
                let dup = self.selected.contains(&uid(&it)).then(|| {
                    let mut c = it.clone();
                    let u = uuid::Uuid::new_v4().to_string();
                    c["uid"] = json!(u);
                    let name = c
                        .get("name")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                        .to_string();
                    c["name"] = json!(format!("{name} ({copy_word})"));
                    self.new_uids.insert(u);
                    c
                });
                out.push(it);
                out.extend(dup);
            }
            *list = out;
        }
        self.selected.clear();
    }

    fn delete_selected(&mut self, live: Option<&str>) -> usize {
        let mut kept_live = 0;
        for list in self.blocks.values_mut() {
            list.retain(|it| {
                let u = uid(it);
                if !self.selected.contains(&u) {
                    return true;
                }
                if Some(u.as_str()) == live {
                    kept_live += 1;
                    return true;
                }
                false
            });
        }
        self.selected.clear();
        kept_live
    }

    fn step(&mut self, g: &str, i: usize, dir: i32) {
        if let Some(list) = self.blocks.get_mut(g) {
            let j = i as i32 + dir;
            if j >= 0 && (j as usize) < list.len() {
                list.swap(i, j as usize);
            }
        }
    }

    fn rename_group(&mut self, from: &str, to: &str) {
        let to = crate::core::clean_group_name(to);
        if to.is_empty() || to == from {
            return;
        }
        if self.blocks.contains_key(&to) {
            // zusammenführen
            let moved = self.blocks.remove(from).unwrap_or_default();
            self.blocks.get_mut(&to).expect("Gruppe").extend(moved);
            self.order.retain(|g| g != from);
        } else {
            let list = self.blocks.remove(from).unwrap_or_default();
            self.blocks.insert(to.clone(), list);
            for g in self.order.iter_mut() {
                if g == from {
                    *g = to.clone();
                }
            }
        }
        self.sync_groups();
    }

    fn delete_group(&mut self, g: &str, with_items: bool, live: Option<&str>) {
        let list = self.blocks.remove(g).unwrap_or_default();
        self.order.retain(|x| x != g);
        let keep: Vec<Value> = if with_items {
            list.into_iter()
                .filter(|it| Some(uid(it).as_str()) == live)
                .collect()
        } else {
            list
        };
        self.blocks.entry(String::new()).or_default().extend(keep);
        if !self.order.iter().any(|x| x.is_empty()) {
            self.order.push(String::new());
        }
        self.sync_groups();
    }

    pub fn show(&mut self, ctx: &egui::Context, live: Option<String>, en: bool) -> Outcome {
        let t = |de: &str| tr(en, de);
        let mut out = Outcome::Open;
        let resp = super::dialog::Dialog::new("sort-dialog", t("Liste ordnen"))
            .size(1100.0, 860.0)
            .resizable(860.0, 520.0)
            .margin(0.0)
            .show(ctx, |ui| {
                let w = ui.available_width();
                ui.spacing_mut().item_spacing.y = 0.0;
                let footer_h = 74.0;
                let body_h = ui.available_height() - footer_h;
                let side_w = 360.0;
                let list_w = w - side_w - 24.0 * 3.0;
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(0.0, 8.0);
                    ui.add_space(24.0);
                    ui.allocate_ui_with_layout(
                        egui::vec2(side_w, body_h),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("sort-side")
                                .auto_shrink([false, false])
                                .max_height(body_h)
                                .show(ui, |ui| {
                                    ui.set_width(side_w);
                                    ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                                    ui.add_space(18.0);
                                    self.side(ui, en, live.as_deref());
                                    ui.add_space(18.0);
                                });
                        },
                    );
                    ui.add_space(24.0);
                    ui.allocate_ui_with_layout(
                        egui::vec2(list_w, body_h),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_width(list_w);
                            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
                            ui.add_space(18.0);
                            self.list(ui, en, live.as_deref(), body_h - 18.0);
                        },
                    );
                });
                super::widgets::separator(ui);
                ui.add_space(14.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    ui.add_space(24.0);
                    if theme::button_ex(
                        ui,
                        theme::Kind::Plain,
                        None,
                        &t("Zurücksetzen"),
                        44.0,
                        0.0,
                        self.changed(),
                    )
                    .clicked()
                        && self.changed()
                    {
                        let (items, groups) = self.initial.clone();
                        *self = SortDialog::new(&items, &groups);
                    }
                    if self.confirm_close {
                        ui.label(
                            RichText::new(t("Die Änderungen in „Liste ordnen“ verwerfen?"))
                                .color(theme::WARN),
                        );
                        if theme::button(ui, theme::Kind::Live, None, &t("Verwerfen")).clicked() {
                            out = Outcome::Cancel;
                        }
                        if theme::button(ui, theme::Kind::Plain, None, &t("Weiter bearbeiten"))
                            .clicked()
                        {
                            self.confirm_close = false;
                        }
                    } else if self.changed() {
                        ui.label(
                            RichText::new(t("Geändert – erst „Übernehmen“ ändert die Liste."))
                                .size(13.0)
                                .color(theme::MUTED),
                        );
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(24.0);
                        if theme::button_ex(
                            ui,
                            theme::Kind::Go,
                            None,
                            &t("Übernehmen"),
                            44.0,
                            0.0,
                            self.changed(),
                        )
                        .clicked()
                            && self.changed()
                        {
                            let (l, g) = self.result();
                            out = Outcome::Apply(l, g);
                        }
                        if theme::button(ui, theme::Kind::Plain, None, &t("Abbrechen")).clicked() {
                            out = Outcome::Cancel;
                        }
                    });
                });
            });
        if resp.should_close()
            && matches!(out, Outcome::Open)
            && self.renaming.is_none()
            && self.deleting.is_none()
        {
            if self.changed() {
                self.confirm_close = true;
            } else {
                out = Outcome::Cancel;
            }
        }
        out
    }

    fn side(&mut self, ui: &mut egui::Ui, en: bool, live: Option<&str>) {
        let t = |de: &str| tr(en, de);
        theme::set(ui, &t("Schnell sortieren"), "", |ui| {
            ui.label(
                RichText::new(t("Sortiert innerhalb jeder Gruppe."))
                    .size(13.0)
                    .color(theme::MUTED),
            );
            ui.horizontal_wrapped(|ui| {
                for (label, how, dir) in [
                    ("Name A–Z", "name", 1),
                    ("Name Z–A", "name", -1),
                    ("Titel A–Z", "title", 1),
                    ("Titel Z–A", "title", -1),
                    ("Umdrehen", "reverse", 1),
                ] {
                    if theme::button_ex(ui, theme::Kind::Plain, None, &t(label), 36.0, 0.0, true)
                        .clicked()
                    {
                        self.quick(how, dir);
                    }
                }
            });
        });
        ui.add_space(4.0);
        theme::set(ui, &t("Gruppen"), "", |ui| {
            ui.label(
                RichText::new(t(
                    "Mit den Pfeilen ordnen; Doppelklick auf den Namen benennt um.",
                ))
                .size(13.0)
                .color(theme::MUTED),
            );
            let order = self.order.clone();
            let n = order.len();
            for (gi, g) in order.iter().enumerate() {
                let count = self.blocks.get(g).map_or(0, Vec::len);
                egui::Frame::none()
                    .fill(theme::BG)
                    .stroke(Stroke::new(1.0, theme::LINE))
                    .rounding(8.0)
                    .inner_margin(egui::Margin::symmetric(8.0, 4.0))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            let renaming = self.renaming.as_ref().is_some_and(|(f, _)| f == g);
                            if renaming {
                                let (_, v) = self.renaming.as_mut().expect("Umbenennen");
                                let r = ui.add(egui::TextEdit::singleline(v).desired_width(170.0));
                                r.request_focus();
                                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                    let (f, v) = self.renaming.take().expect("Umbenennen");
                                    self.rename_group(&f, &v);
                                } else if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                                    self.renaming = None;
                                }
                            } else {
                                let label = if g.is_empty() {
                                    t("Ohne Gruppe")
                                } else {
                                    g.clone()
                                };
                                let r = ui.add(
                                    egui::Label::new(
                                        RichText::new(label).font(font(SEMIBOLD, 14.0)).color(
                                            if g.is_empty() {
                                                theme::SOFT
                                            } else {
                                                theme::TEXT
                                            },
                                        ),
                                    )
                                    .truncate()
                                    .sense(Sense::click()),
                                );
                                if !g.is_empty()
                                    && r.on_hover_text(t("Doppelklick zum Umbenennen"))
                                        .double_clicked()
                                {
                                    self.renaming = Some((g.clone(), g.clone()));
                                }
                                ui.label(
                                    RichText::new(count.to_string())
                                        .size(12.0)
                                        .color(theme::MUTED),
                                );
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let small =
                                        |ui: &mut egui::Ui, i: Icon, tip: &str, on: bool| {
                                            theme::button_ex(
                                                ui,
                                                theme::Kind::Plain,
                                                Some(i),
                                                "",
                                                30.0,
                                                30.0,
                                                on,
                                            )
                                            .on_hover_text(tip)
                                            .clicked()
                                                && on
                                        };
                                    if !g.is_empty()
                                        && small(ui, Icon::Trash, &t("Gruppe löschen"), true)
                                    {
                                        self.deleting = Some(g.clone());
                                    }
                                    if !g.is_empty()
                                        && small(ui, Icon::Pencil, &t("Umbenennen"), true)
                                    {
                                        self.renaming = Some((g.clone(), g.clone()));
                                    }
                                    if small(
                                        ui,
                                        Icon::ChevronDown,
                                        &t("Gruppe nach unten"),
                                        gi + 1 < n,
                                    ) {
                                        self.order.swap(gi, gi + 1);
                                    }
                                    if small(ui, Icon::ChevronUp, &t("Gruppe nach oben"), gi > 0) {
                                        self.order.swap(gi, gi - 1);
                                    }
                                },
                            );
                        });
                        if self.deleting.as_deref() == Some(g.as_str()) {
                            ui.label(
                                RichText::new(t("Die Bauchbinden bleiben, nur ohne Gruppe"))
                                    .size(13.0)
                                    .color(theme::SOFT),
                            );
                            ui.horizontal_wrapped(|ui| {
                                if theme::button_ex(
                                    ui,
                                    theme::Kind::Plain,
                                    None,
                                    &t("Nur die Gruppe"),
                                    34.0,
                                    0.0,
                                    true,
                                )
                                .clicked()
                                {
                                    self.delete_group(g, false, live);
                                    self.deleting = None;
                                }
                                if theme::button_ex(
                                    ui,
                                    theme::Kind::Live,
                                    None,
                                    &t("Mit Bauchbinden"),
                                    34.0,
                                    0.0,
                                    true,
                                )
                                .clicked()
                                {
                                    self.delete_group(g, true, live);
                                    self.deleting = None;
                                }
                                if theme::button_ex(
                                    ui,
                                    theme::Kind::Plain,
                                    None,
                                    &t("Abbrechen"),
                                    34.0,
                                    0.0,
                                    true,
                                )
                                .clicked()
                                {
                                    self.deleting = None;
                                }
                            });
                        }
                    });
            }
            ui.horizontal(|ui| {
                let r = ui.add(
                    theme::text_input(&mut self.new_group, &t("Neue Gruppe")).desired_width(200.0),
                );
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                if (theme::button_ex(
                    ui,
                    theme::Kind::Plain,
                    Some(Icon::Plus),
                    "",
                    40.0,
                    40.0,
                    true,
                )
                .on_hover_text(t("Gruppe anlegen"))
                .clicked()
                    || enter)
                    && !self.new_group.trim().is_empty()
                {
                    let g = crate::core::clean_group_name(&self.new_group);
                    if !self.blocks.contains_key(&g) {
                        self.blocks.insert(g.clone(), Vec::new());
                        let pos = self
                            .order
                            .iter()
                            .position(|x| x.is_empty())
                            .unwrap_or(self.order.len());
                        self.order.insert(pos, g);
                    }
                    self.new_group.clear();
                }
            });
            if theme::button_ex(
                ui,
                theme::Kind::Plain,
                None,
                &t("Gruppen A–Z"),
                36.0,
                0.0,
                true,
            )
            .clicked()
            {
                let mut named: Vec<String> = self
                    .order
                    .iter()
                    .filter(|g| !g.is_empty())
                    .cloned()
                    .collect();
                named.sort_by(|a, b| cmp_text(a, b));
                let first = self.order.first().is_some_and(|g| g.is_empty());
                self.order = if first {
                    std::iter::once(String::new()).chain(named).collect()
                } else {
                    named
                        .into_iter()
                        .chain(std::iter::once(String::new()))
                        .collect()
                };
            }
        });
    }

    fn list(&mut self, ui: &mut egui::Ui, en: bool, live: Option<&str>, h: f32) {
        let t = |de: &str| tr(en, de);
        let q = self.search.trim().to_lowercase();
        let matches = |it: &Value, g: &str| {
            q.is_empty()
                || format!("{} {} {}", name_of(it), title_of(it), g)
                    .to_lowercase()
                    .contains(&q)
        };
        // Suche und Auswahl
        ui.horizontal(|ui| {
            ui.add(theme::text_input(&mut self.search, &t("Suchen …")).desired_width(240.0));
            let shown: Vec<String> = self
                .order
                .iter()
                .flat_map(|g| {
                    self.blocks
                        .get(g)
                        .into_iter()
                        .flatten()
                        .filter(|it| matches(it, g))
                        .map(uid)
                        .collect::<Vec<_>>()
                })
                .collect();
            let all = !shown.is_empty() && shown.iter().all(|u| self.selected.contains(u));
            let mut a = all;
            if ui.checkbox(&mut a, t("Alle auswählen")).changed() {
                if all {
                    for u in &shown {
                        self.selected.remove(u);
                    }
                } else {
                    self.selected.extend(shown);
                }
            }
        });
        let sel = self.selected.len();
        if sel > 0 {
            egui::Frame::none()
                .fill(theme::PANEL)
                .stroke(Stroke::new(1.0, theme::LINE_STRONG))
                .rounding(10.0)
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(if en {
                                format!("{sel} selected")
                            } else {
                                format!("{sel} ausgewählt")
                            })
                            .font(font(SEMIBOLD, 14.0)),
                        );
                        let mut target: Option<String> = None;
                        egui::ComboBox::from_id_salt("sort-move")
                            .selected_text(t("In Gruppe …"))
                            .width(170.0)
                            .show_ui(ui, |ui| {
                                if ui.selectable_label(false, t("Ohne Gruppe")).clicked() {
                                    target = Some(String::new());
                                }
                                for g in self.order.iter().filter(|g| !g.is_empty()) {
                                    if ui.selectable_label(false, g).clicked() {
                                        target = Some(g.clone());
                                    }
                                }
                                ui.separator();
                                ui.horizontal(|ui| {
                                    ui.add(
                                        egui::TextEdit::singleline(&mut self.move_target_new)
                                            .hint_text(t("Neue Gruppe"))
                                            .desired_width(120.0),
                                    );
                                    if ui
                                        .button("+")
                                        .on_hover_text(t(
                                            "Neue Gruppe anlegen und die Ausgewählten hineinlegen",
                                        ))
                                        .clicked()
                                        && !self.move_target_new.trim().is_empty()
                                    {
                                        target = Some(crate::core::clean_group_name(
                                            &self.move_target_new,
                                        ));
                                        self.move_target_new.clear();
                                    }
                                });
                            });
                        if let Some(g) = target {
                            self.move_selected_to(&g);
                        }
                        if theme::button_ex(
                            ui,
                            theme::Kind::Plain,
                            None,
                            &t("Ganz nach oben"),
                            34.0,
                            0.0,
                            true,
                        )
                        .clicked()
                        {
                            self.to_edge(true);
                        }
                        if theme::button_ex(
                            ui,
                            theme::Kind::Plain,
                            None,
                            &t("Ganz nach unten"),
                            34.0,
                            0.0,
                            true,
                        )
                        .clicked()
                        {
                            self.to_edge(false);
                        }
                        if theme::button_ex(
                            ui,
                            theme::Kind::Plain,
                            Some(Icon::Copy),
                            &t("Duplizieren"),
                            34.0,
                            0.0,
                            true,
                        )
                        .clicked()
                        {
                            self.duplicate(&t("Kopie"));
                        }
                        if theme::button_ex(
                            ui,
                            theme::Kind::Plain,
                            Some(Icon::Trash),
                            &t("Löschen"),
                            34.0,
                            0.0,
                            true,
                        )
                        .clicked()
                        {
                            let kept = self.delete_selected(live);
                            self.note = if kept > 0 {
                                t("Die Bauchbinde, die gerade ON AIR ist, bleibt.")
                            } else {
                                String::new()
                            };
                        }
                    });
                });
        }
        if !self.note.is_empty() {
            ui.label(RichText::new(&self.note).size(13.0).color(theme::WARN));
        }
        let rest = (h - 120.0).max(120.0);
        egui::ScrollArea::vertical().id_salt("sort-list").auto_shrink([false, false]).max_height(rest).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 4.0;
            let mut pos = 0usize;
            let mut found = false;
            for g in self.order.clone() {
                let list = self.blocks.get(&g).cloned().unwrap_or_default();
                let shown: Vec<(usize, &Value)> = list.iter().enumerate().filter(|(_, it)| matches(it, &g)).collect();
                if !shown.is_empty() || (q.is_empty() && !g.is_empty()) {
                    ui.add_space(6.0);
                    let label = if g.is_empty() { t("Ohne Gruppe") } else { g.clone() };
                    ui.label(RichText::new(theme::spaced(&label.to_uppercase())).font(font(BOLD, 12.0)).color(theme::SOFT));
                }
                let len = list.len();
                for (i, it) in shown {
                    found = true;
                    let u = uid(it);
                    let is_live = live == Some(u.as_str());
                    let fill = if self.selected.contains(&u) { Color32::from_rgb(0x1B, 0x23, 0x1F) } else { theme::PANEL };
                    egui::Frame::none().fill(fill).stroke(Stroke::new(1.0, if is_live { theme::LIVE } else { theme::LINE })).rounding(8.0).inner_margin(egui::Margin::symmetric(10.0, 6.0)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let mut on = self.selected.contains(&u);
                            if ui.checkbox(&mut on, "").changed() {
                                if on {
                                    self.selected.insert(u.clone());
                                } else {
                                    self.selected.remove(&u);
                                }
                            }
                            ui.label(RichText::new(format!("{}", pos + i + 1)).monospace().color(theme::MUTED));
                            let name = name_of(it);
                            ui.add(egui::Label::new(RichText::new(if name.is_empty() { t("Ohne Namen") } else { name }).font(font(MEDIUM, 14.5))).truncate());
                            let title = title_of(it);
                            if !title.is_empty() {
                                ui.add(egui::Label::new(RichText::new(title).color(theme::MUTED)).truncate());
                            }
                            if is_live {
                                theme::pill(ui, "ON AIR", theme::LIVE_BG, theme::LIVE_TEXT, None);
                            }
                            if self.new_uids.contains(&u) {
                                theme::pill(ui, &t("Kopie"), theme::RAISED, theme::SOFT, None);
                            }
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let small = |ui: &mut egui::Ui, ic: Icon, tip: &str, on: bool| theme::button_ex(ui, theme::Kind::Plain, Some(ic), "", 30.0, 30.0, on).on_hover_text(tip).clicked() && on;
                                if small(ui, Icon::ChevronDown, &t("Einen Platz nach unten"), i + 1 < len) {
                                    self.step(&g, i, 1);
                                }
                                if small(ui, Icon::ChevronUp, &t("Einen Platz nach oben"), i > 0) {
                                    self.step(&g, i, -1);
                                }
                            });
                        });
                    });
                }
                pos += len;
            }
            if !found && !q.is_empty() {
                ui.label(RichText::new(t("Nichts gefunden.")).color(theme::MUTED));
            }
        });
    }
}
