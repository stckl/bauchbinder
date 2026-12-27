//! Seite „Bauchbinden“: Liste nach Gruppen, Ein-/Ausblenden, Suche, Ziehen zum Umsortieren (auch in andere
//! Gruppen), leere Gruppen, Standzeit, Rückgängig, Live-Vorschau und das Fenster „Bauchbinde bearbeiten“.
//!
//! Tastatur (wenn kein Eingabefeld aktiv ist): ↑/↓ wählt, Enter blendet die gewählte ein (ist sie ON AIR: aus),
//! Cmd+Z / Cmd+Umschalt+Z nimmt Änderungen an der Liste zurück bzw. stellt sie wieder her.

use super::assets::{font, Icon, BOLD, MEDIUM, SEMIBOLD};
use super::{plain_text, theme, App};
use egui::{Color32, Rect, RichText, Sense, Stroke};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

#[derive(Default)]
pub struct ItemsPage {
    /// gewählte Zeile (ab 0)
    pub selected: Option<usize>,
    pub editor: Option<Editor>,
    pub sort: Option<super::sort::SortDialog>,
    search: String,
    collapsed: HashSet<String>,
    /// Ziehen: welche Zeile, und wohin sie gerade fallen würde
    drag: Option<usize>,
    drop_at: Option<Drop>,
    undo: Vec<Vec<Value>>,
    redo: Vec<Vec<Value>>,
}

#[derive(Clone, PartialEq)]
enum Drop {
    /// vor dieser Zeile einfügen (== Länge: ans Ende)
    Before(usize),
    /// in eine leere Gruppe ("" = ohne Gruppe)
    Group(String),
}

impl ItemsPage {
    /// Stand vor einer Änderung merken (für Rückgängig)
    pub fn remember(&mut self, list: Vec<Value>) {
        if self.undo.last() != Some(&list) {
            self.undo.push(list);
            if self.undo.len() > 50 {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
    }
}

pub fn group_of(v: &Value) -> String {
    crate::core::clean_group_name(v.get("group").and_then(Value::as_str).unwrap_or(""))
}

fn s(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

/// Text aus der Bauchbinde fürs Eingabefeld: <br> als Zeilenumbruch
pub fn html_to_field(s: &str) -> String {
    let mut out = s.to_string();
    for br in ["<br />", "<br/>", "<BR>", "<br>"] {
        out = out.replace(br, "\n");
    }
    out.replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

/// Text aus dem Eingabefeld für die Bauchbinde (wie bisher: Zeilenumbruch → <br>, Leerzeichen geschützt)
pub fn field_to_html(s: &str) -> String {
    s.replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('\n', "<br>")
        .replace(' ', "&nbsp;")
}

pub fn show(app: &mut App, ui: &mut egui::Ui) {
    let total = ui.available_width();
    let side_w = (total * 0.42).max(340.0).min(total * 0.5);
    let list_w = total - side_w - 28.0;
    let h = ui.available_height();
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(list_w, h),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(list_w);
                list_col(app, ui);
            },
        );
        ui.add_space(28.0 - ui.spacing().item_spacing.x);
        ui.allocate_ui_with_layout(
            egui::vec2(side_w, h),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(side_w);
                ui.set_max_width(side_w);
                egui::ScrollArea::vertical()
                    .id_salt("items-side")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        #[allow(unused_mut)]
                        let mut mon_h = f32::INFINITY;
                        live_card(app, ui, mon_h);
                    });
            },
        );
    });
    keys(app, ui);
}

/// Höhe der Program-Karte ohne Monitor (Rand, Kopf, Ansicht)
#[allow(dead_code)]
const PGM_CARD_EXTRA: f32 = 32.0 + 28.0 + 8.0 + 26.0 + 8.0 + 60.0;

fn live_card(app: &mut App, ui: &mut egui::Ui, mon_h: f32) {
    let (active, name) = app.core.with(|s| {
        (
            s.active_id,
            s.active_item
                .as_ref()
                .map(|i| plain_text(i.get("name").and_then(Value::as_str).unwrap_or(""))),
        )
    });
    theme::card().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            // feste Höhe: nichts springt, wenn eine Bauchbinde ON AIR geht
            ui.set_height(20.0);
            ui.spacing_mut().item_spacing.x = 8.0;
            #[allow(unused_mut)]
            let mut title = app.tr("Live");
            theme::h2(ui, &title);
            if let Some(id) = active {
                let (r, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), Sense::hover());
                ui.painter().circle_filled(r.center(), 4.0, theme::LIVE);
                ui.add(
                    egui::Label::new(
                        RichText::new(format!("{id}  {}", name.clone().unwrap_or_default()))
                            .size(13.0)
                            .color(theme::SOFT),
                    )
                    .truncate(),
                );
            }
        });
        ui.add_space(4.0);
        app.preview_block(ui, super::Slot::Pgm, mon_h);
        // feste Zeile: was ON AIR ist, rechts „Ausblenden“
        ui.add_space(8.0);
        let item = app.core.with(|s| s.active_item.clone());
        let w = ui.available_width();
        ui.allocate_ui_with_layout(
            egui::vec2(w, 52.0),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_size(egui::vec2(w, 52.0));
                if let (Some(id), Some(it)) = (active, &item) {
                    let tw = (ui.available_width() - 132.0).max(40.0);
                    let title = plain_text(it.get("title").and_then(Value::as_str).unwrap_or(""));
                    let n = name
                        .clone()
                        .filter(|n| !n.is_empty())
                        .unwrap_or_else(|| app.tr("Ohne Namen"));
                    ui.allocate_ui_with_layout(
                        egui::vec2(tw, 44.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| {
                            ui.set_width(tw);
                            ui.spacing_mut().item_spacing.y = 0.0;
                            ui.add(
                                egui::Label::new(
                                    RichText::new(format!("{id} – {n}")).font(font(SEMIBOLD, 14.5)),
                                )
                                .truncate(),
                            );
                            ui.add(
                                egui::Label::new(
                                    RichText::new(title).size(13.0).color(theme::SOFT),
                                )
                                .truncate(),
                            );
                        },
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if theme::button_ex(
                        ui,
                        theme::Kind::Live,
                        Some(Icon::EyeOff),
                        &app.tr("Ausblenden"),
                        44.0,
                        120.0,
                        active.is_some(),
                    )
                    .clicked()
                        && active.is_some()
                    {
                        app.core.hide();
                    }
                });
            },
        );
    });
}

fn list_col(app: &mut App, ui: &mut egui::Ui) {
    let (list, active, groups, playout) = app.core.with(|s| {
        (
            s.lowerthirds.clone(),
            s.active_id,
            s.groups.clone(),
            s.playout.clone(),
        )
    });
    let animating: Vec<usize> = app.core.with(|s| {
        s.list_json()["animating"]
            .as_object()
            .map(|m| m.keys().filter_map(|k| k.parse::<usize>().ok()).collect())
            .unwrap_or_default()
    });
    let en = app.en();
    #[allow(unused_mut, unused_assignments)]
    let mut mark: Option<Option<usize>> = None;

    // Kopf
    let n = list.len();
    let count = if en {
        format!(
            "{n} {} · drag to reorder",
            if n == 1 { "entry" } else { "entries" }
        )
    } else {
        format!(
            "{n} {} · Reihenfolge per Ziehen ändern",
            if n == 1 { "Eintrag" } else { "Einträge" }
        )
    };
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(app.tr("Bauchbinden")).font(font(BOLD, 24.0)));
        ui.label(RichText::new(count).size(15.0).color(theme::MUTED));
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        let can_sort = !list.is_empty() || !groups.is_empty();
        if theme::button_ex(ui, theme::Kind::Plain, Some(Icon::Sort), &app.tr("Liste ordnen"), 44.0, 0.0, can_sort)
            .on_hover_text(app.tr("Sortieren, Gruppen verwalten, mehrere Bauchbinden in eine Gruppe legen, duplizieren oder löschen – auch für lange Listen"))
            .clicked()
            && can_sort
        {
            app.items.sort = Some(super::sort::SortDialog::new(&list, &groups));
        }
        if theme::button(ui, theme::Kind::Raised, Some(Icon::Plus), &app.tr("Neue Bauchbinde")).clicked() {
            open_editor(app, None, "");
        }
    });
    ui.add_space(12.0);

    if !list.is_empty() {
        ui.horizontal(|ui| {
            // Suche
            let sw = (ui.available_width() - 350.0).clamp(180.0, 420.0);
            let (rect, _) = ui.allocate_exact_size(egui::vec2(sw, 40.0), Sense::hover());
            ui.painter()
                .rect(rect, 8.0, theme::BG, Stroke::new(1.0, theme::LINE_STRONG));
            Icon::Search.image(16.0, theme::MUTED).paint_at(
                ui,
                Rect::from_center_size(
                    rect.left_center() + egui::vec2(20.0, 0.0),
                    egui::vec2(16.0, 16.0),
                ),
            );
            let mut child = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(rect.shrink2(egui::vec2(0.0, 2.0)))
                    .layout(egui::Layout::left_to_right(egui::Align::Center)),
            );
            child.add_space(36.0);
            let hint = app.tr("Name, Titel oder Gruppe suchen …");
            let clear_tip = app.tr("Suche leeren");
            let te = egui::TextEdit::singleline(&mut app.items.search)
                .hint_text(RichText::new(hint).color(Color32::from_rgb(0x6B, 0x71, 0x78)))
                .frame(false)
                .desired_width(sw - 72.0)
                .font(egui::FontId::proportional(14.5));
            let r = child.add(te);
            if r.has_focus() && child.input(|i| i.key_pressed(egui::Key::Escape)) {
                app.items.search.clear();
            }
            if !app.items.search.is_empty()
                && child
                    .add(
                        egui::Label::new(RichText::new("×").size(18.0).color(theme::MUTED))
                            .sense(Sense::click()),
                    )
                    .on_hover_text(clear_tip)
                    .clicked()
            {
                app.items.search.clear();
            }
            ui.add_space(14.0);
            // automatisch ausblenden
            let mut on = playout.auto_hide > 0;
            if theme::switch(ui, &mut on).changed() {
                app.core
                    .set_playout(if on { playout.auto_hide_last.max(1) } else { 0 });
            }
            ui.label(app.tr("Automatisch ausblenden nach"));
            let mut sec = if playout.auto_hide > 0 {
                playout.auto_hide
            } else {
                playout.auto_hide_last.max(1)
            };
            ui.add_enabled_ui(playout.auto_hide > 0, |ui| {
                if ui
                    .add(egui::DragValue::new(&mut sec).range(1..=3600).speed(0.2))
                    .changed()
                {
                    app.core.set_playout(sec);
                }
            });
            ui.label("s");
        });
        ui.add_space(8.0);
        ui.add_space(4.0);
    }

    let search = app.items.search.trim().to_lowercase();
    let searching = !search.is_empty();
    let matches = |it: &Value| {
        !searching
            || [
                plain_text(&s(it, "name")),
                plain_text(&s(it, "title")),
                group_of(it),
            ]
            .iter()
            .any(|t| t.to_lowercase().contains(&search))
    };

    egui::ScrollArea::vertical().id_salt("items-list").drag_to_scroll(false).auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 8.0;
        if list.is_empty() {
            empty_box(ui, &app.tr("Noch keine Bauchbinde angelegt. Mit „Neue Bauchbinde“ legst du die erste an."));
        } else if searching && !list.iter().any(matches) {
            ui.label(RichText::new(app.tr("Keine Bauchbinde gefunden.")).color(theme::MUTED));
        }
        let pointer = ui.ctx().pointer_interact_pos();
        let mut row_rects: Vec<(usize, Rect)> = Vec::new();
        let mut group_zones: Vec<(String, Rect)> = Vec::new();
        let mut start_drag = None;
        let has_groups = list.iter().any(|x| !group_of(x).is_empty()) || !groups.is_empty();
        let mut i = 0;
        while i < list.len() {
            let g = group_of(&list[i]);
            let run = list[i..].iter().take_while(|x| group_of(x) == g).count();
            let shown: Vec<usize> = (i..i + run).filter(|k| matches(&list[*k])).collect();
            if !shown.is_empty() && has_groups {
                let collapsed = app.items.collapsed.contains(&g) && !searching;
                if let Some(act) = group_head(app, ui, &g, run, Some(collapsed)) {
                    match act {
                        HeadAction::Toggle => {
                            if !app.items.collapsed.remove(&g) {
                                app.items.collapsed.insert(g.clone());
                            }
                        }
                        HeadAction::Add => open_editor(app, None, &g),
                    }
                }
            }
            let collapsed = app.items.collapsed.contains(&g) && !searching;
            if !collapsed {
                for k in shown {
                    let live = active == Some(k + 1);
                    let leaving = animating.contains(&k) && !live;
                    let selected = app.items.selected == Some(k);
                    let dragging = app.items.drag == Some(k);
                    let marked = mark.map(|p| p == Some(k));
                    let (rect, act) = row(app, ui, k, &list[k], live, leaving, selected, dragging, !searching, marked);
                    row_rects.push((k, rect));
                    match act {
                        RowAction::None => {}
                        RowAction::Show => {
                            app.items.selected = Some(k);
                            app.core.show_by_id(k + 1);
                        }
                        RowAction::Hide => app.core.hide(),
                        RowAction::Edit => open_editor(app, Some(k), ""),
                        RowAction::Select => app.items.selected = Some(k),
                        RowAction::DragStart => start_drag = Some(k),
                    }
                }
            }
            i += run;
        }
        // Gruppen ohne Bauchbinden: hierher ziehen oder mit + anlegen
        if !searching {
            let used: HashSet<String> = list.iter().map(group_of).collect();
            for g in groups.iter().filter(|g| !used.contains(*g)) {
                let hot = app.items.drop_at == Some(Drop::Group(g.clone()));
                let r = empty_group(app, ui, g, hot);
                group_zones.push((g.clone(), r));
            }
            let has_nogroup = list.iter().any(|x| group_of(x).is_empty());
            if app.items.drag.is_some() && !has_nogroup && list.iter().any(|x| !group_of(x).is_empty()) {
                let hot = app.items.drop_at == Some(Drop::Group(String::new()));
                let r = drop_zone(ui, &app.tr("Ohne Gruppe – eine Bauchbinde hierher ziehen, um sie aus ihrer Gruppe zu nehmen."), hot);
                group_zones.push((String::new(), r));
            }
            ui.add_space(24.0);
        }

        // Ziehen
        if let Some(k) = start_drag {
            app.items.drag = Some(k);
        }
        if let Some(from) = app.items.drag {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            if let Some(p) = pointer {
                app.items.drop_at = group_zones.iter().find(|(_, r)| r.contains(p)).map(|(g, _)| Drop::Group(g.clone())).or_else(|| {
                    // vor der ersten Zeile, deren Mitte unter dem Zeiger liegt
                    let at = row_rects.iter().find(|(_, r)| p.y < r.center().y).map(|(k, _)| *k).unwrap_or(list.len());
                    Some(Drop::Before(at))
                });
                if let Some(Drop::Before(at)) = &app.items.drop_at {
                    if *at != from && *at != from + 1 {
                        let y = row_rects.iter().find(|(k, _)| k == at).map(|(_, r)| r.top() - 4.0).or(row_rects.last().map(|(_, r)| r.bottom() + 4.0));
                        if let (Some(y), Some((_, r0))) = (y, row_rects.first()) {
                            ui.painter().line_segment([egui::pos2(r0.left(), y), egui::pos2(r0.right(), y)], Stroke::new(2.0, theme::GO));
                        }
                    }
                }
                // am Rand automatisch scrollen
                let clip = ui.clip_rect();
                if p.y < clip.top() + 30.0 {
                    ui.scroll_with_delta(egui::vec2(0.0, 8.0));
                } else if p.y > clip.bottom() - 30.0 {
                    ui.scroll_with_delta(egui::vec2(0.0, -8.0));
                }
            }
            if ui.input(|i| !i.pointer.any_down()) {
                let to = app.items.drop_at.take();
                app.items.drag = None;
                if let Some(to) = to {
                    drop_row(app, &list, from, to);
                }
            }
        }
    });
}

/// Zeile `from` fallen lassen. Wie bisher: kommt sie zwischen Zeilen einer anderen Gruppe, gehört sie danach zu
/// der Gruppe darüber (ganz oben: zur Gruppe darunter); bleibt sie an ihrer eigenen Gruppe dran, bleibt die Gruppe.
fn drop_row(app: &mut App, list: &[Value], from: usize, to: Drop) {
    let mut l = list.to_vec();
    match to {
        Drop::Group(g) => {
            let mut el = l.remove(from);
            set_group(&mut el, &g);
            l.push(el);
            app.items.collapsed.remove(&g);
        }
        Drop::Before(at) => {
            if at == from || at == from + 1 {
                return;
            }
            let el = l.remove(from);
            let to = if at > from { at - 1 } else { at };
            l.insert(to, el);
            let own = group_of(&l[to]);
            let above = (to > 0).then(|| group_of(&l[to - 1]));
            let below = l.get(to + 1).map(group_of);
            if above.as_ref() != Some(&own) && below.as_ref() != Some(&own) {
                if let Some(g) = above.or(below) {
                    set_group(&mut l[to], &g);
                }
            }
            app.items.selected = Some(to);
        }
    }
    app.items.remember(list.to_vec());
    app.core.set_lowerthirds(l);
}

fn set_group(v: &mut Value, g: &str) {
    if let Some(o) = v.as_object_mut() {
        if g.is_empty() {
            o.remove("group");
        } else {
            o.insert("group".into(), json!(g));
        }
    }
}

enum HeadAction {
    Toggle,
    Add,
}

/// Kopf einer Gruppe: Pfeil, NAME, Anzahl, + (neue Bauchbinde in der Gruppe)
fn group_head(
    app: &App,
    ui: &mut egui::Ui,
    g: &str,
    count: usize,
    collapsed: Option<bool>,
) -> Option<HeadAction> {
    let mut act = None;
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let name = if g.is_empty() {
            app.tr("Ohne Gruppe")
        } else {
            g.to_string()
        };
        let galley = ui.painter().layout_no_wrap(
            theme::spaced(&name.to_uppercase()),
            font(BOLD, 12.0),
            theme::SOFT,
        );
        let cg = ui
            .painter()
            .layout_no_wrap(count.to_string(), font(MEDIUM, 12.0), theme::MUTED);
        let w = galley.size().x + cg.size().x + if collapsed.is_some() { 22.0 } else { 0.0 } + 26.0;
        let (rect, resp) = ui.allocate_exact_size(
            egui::vec2(w, 28.0),
            if collapsed.is_some() {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        if resp.hovered() && collapsed.is_some() {
            ui.painter().rect_filled(rect, 6.0, theme::HOVER);
        }
        let mut x = rect.left() + 4.0;
        if let Some(c) = collapsed {
            let ic = if c {
                Icon::ChevronRight
            } else {
                Icon::ChevronDown
            };
            ic.image(14.0, theme::MUTED).paint_at(
                ui,
                Rect::from_center_size(
                    egui::pos2(x + 7.0, rect.center().y),
                    egui::vec2(14.0, 14.0),
                ),
            );
            x += 22.0;
        }
        let gw = galley.size().x;
        ui.painter().galley(
            egui::pos2(x, rect.center().y - galley.size().y / 2.0),
            galley,
            theme::SOFT,
        );
        let cr = Rect::from_min_size(
            egui::pos2(x + gw + 8.0, rect.center().y - 9.0),
            egui::vec2(cg.size().x + 12.0, 18.0),
        );
        ui.painter().rect_filled(cr, 9.0, theme::RAISED);
        ui.painter()
            .galley(cr.center() - cg.size() / 2.0, cg, theme::MUTED);
        if collapsed.is_some()
            && resp
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .clicked()
        {
            act = Some(HeadAction::Toggle);
        }
        if !g.is_empty() {
            let tip = if app.en() {
                format!("New lower third in “{g}”")
            } else {
                format!("Neue Bauchbinde in „{g}“")
            };
            if theme::button_ex(
                ui,
                theme::Kind::Plain,
                Some(Icon::Plus),
                "",
                28.0,
                28.0,
                true,
            )
            .on_hover_text(tip)
            .clicked()
            {
                act = Some(HeadAction::Add);
            }
        }
    });
    act
}

fn empty_group(app: &mut App, ui: &mut egui::Ui, g: &str, hot: bool) -> Rect {
    let mut add = false;
    let resp = egui::Frame::none()
        .stroke(Stroke::new(
            1.0,
            if hot { theme::GO } else { theme::LINE_STRONG },
        ))
        .fill(if hot {
            Color32::from_rgba_unmultiplied(61, 214, 140, 18)
        } else {
            Color32::TRANSPARENT
        })
        .rounding(10.0)
        .inner_margin(egui::Margin {
            left: 10.0,
            right: 10.0,
            top: 0.0,
            bottom: 10.0,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            add = matches!(group_head(app, ui, g, 0, None), Some(HeadAction::Add));
            ui.label(
                RichText::new(
                    app.tr("Noch leer – eine Bauchbinde hierher ziehen oder mit + neu anlegen."),
                )
                .size(13.0)
                .color(theme::MUTED),
            );
        });
    if add {
        open_editor(app, None, g);
    }
    resp.response.rect
}

fn drop_zone(ui: &mut egui::Ui, text: &str, hot: bool) -> Rect {
    let resp = egui::Frame::none()
        .fill(if hot {
            Color32::from_rgba_unmultiplied(61, 214, 140, 18)
        } else {
            Color32::TRANSPARENT
        })
        .stroke(Stroke::new(
            1.0,
            if hot { theme::GO } else { theme::LINE_STRONG },
        ))
        .rounding(10.0)
        .inner_margin(14.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(text).size(13.0).color(theme::MUTED));
        });
    resp.response.rect
}

fn empty_box(ui: &mut egui::Ui, text: &str) {
    egui::Frame::none()
        .stroke(Stroke::new(1.0, theme::LINE_STRONG))
        .rounding(12.0)
        .inner_margin(28.0)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.vertical_centered(|ui| ui.label(RichText::new(text).color(theme::SOFT)));
        });
}

enum RowAction {
    None,
    Show,
    Hide,
    Edit,
    Select,
    DragStart,
}

#[allow(clippy::too_many_arguments)]
/// `marked`: Some(vorgemerkt) bei einer zweiten Markierung je Zeile, sonst None
fn row(
    app: &App,
    ui: &mut egui::Ui,
    k: usize,
    it: &Value,
    live: bool,
    leaving: bool,
    selected: bool,
    dragging: bool,
    can_drag: bool,
    marked: Option<bool>,
) -> (Rect, RowAction) {
    let mut act = RowAction::None;
    let w = ui.available_width();
    let name = plain_text(&s(it, "name"));
    let title = plain_text(&s(it, "title"));
    let tag = it
        .get("useOwnAutoHide")
        .and_then(Value::as_bool)
        .unwrap_or(false)
        .then(|| {
            let n = it.get("autoHide").and_then(Value::as_f64).unwrap_or(0.0);
            if n > 0.0 {
                format!("{} {n} s", app.tr("Standzeit"))
            } else {
                app.tr("Bleibt stehen")
            }
        });
    let h = if tag.is_some() { 86.0 } else { 70.0 };
    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(w, h),
        if can_drag {
            Sense::click_and_drag()
        } else {
            Sense::click()
        },
    );
    let hovered = resp.hovered();
    let (fill, stroke) = if live {
        (theme::LIVE_ROW, Stroke::new(2.0, theme::LIVE))
    } else if marked == Some(true) {
        (
            Color32::from_rgb(0x15, 0x1F, 0x1A),
            Stroke::new(2.0, theme::GO),
        )
    } else if selected {
        (
            Color32::from_rgb(0x1B, 0x1E, 0x21),
            Stroke::new(1.0, Color32::from_rgb(0x5A, 0x60, 0x67)),
        )
    } else if hovered {
        (
            Color32::from_rgb(0x1A, 0x1D, 0x20),
            Stroke::new(1.0, theme::LINE_STRONG),
        )
    } else {
        (theme::PANEL, Stroke::new(1.0, theme::LINE))
    };
    ui.painter().rect(rect, 10.0, fill, stroke);
    // Nummer
    let nr = Rect::from_min_size(
        egui::pos2(rect.left() + 14.0, rect.center().y - 18.0),
        egui::vec2(36.0, 36.0),
    );
    ui.painter()
        .rect_filled(nr, 8.0, if live { theme::LIVE } else { theme::RAISED });
    ui.painter().text(
        nr.center(),
        egui::Align2::CENTER_CENTER,
        (k + 1).to_string(),
        egui::FontId::monospace(15.0),
        if live { Color32::WHITE } else { theme::TEXT },
    );

    // Knöpfe rechts
    let bw = 138.0;
    let br = Rect::from_min_size(
        egui::pos2(rect.right() - 14.0 - bw, rect.center().y - 22.0),
        egui::vec2(bw, 44.0),
    );
    #[allow(unused_mut)]
    let mut er = Rect::from_min_size(
        egui::pos2(br.left() - 10.0 - 44.0, br.top()),
        egui::vec2(44.0, 44.0),
    );
    #[allow(unused_mut)]
    let mut row_done = false;
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(er));
    let label = if name.is_empty() {
        format!("{} {}", app.tr("Bauchbinde"), k + 1)
    } else {
        name.clone()
    };
    if theme::icon_button(&mut child, Icon::Pencil, &app.tr("Bearbeiten"))
        .on_hover_text(format!("{label} {}", app.tr("bearbeiten")))
        .clicked()
    {
        act = RowAction::Edit;
    }
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(br));
    if row_done {
    } else if live {
        if theme::button_ex(
            &mut child,
            theme::Kind::Live,
            None,
            &app.tr("Ausblenden"),
            44.0,
            bw,
            true,
        )
        .clicked()
        {
            act = RowAction::Hide;
        }
    } else if theme::button_ex(
        &mut child,
        theme::Kind::Go,
        None,
        &app.tr("Einblenden"),
        44.0,
        bw,
        true,
    )
    .clicked()
    {
        act = RowAction::Show;
    }

    // Text
    let tx = nr.right() + 14.0;
    let tw = (er.left() - 14.0 - tx).max(40.0);
    let shown_name = if name.is_empty() {
        app.tr("Ohne Namen")
    } else {
        name
    };
    let mut job = egui::text::LayoutJob::single_section(
        shown_name,
        egui::TextFormat::simple(font(SEMIBOLD, 16.0), theme::TEXT),
    );
    job.wrap = egui::text::TextWrapping::truncate_at_width(
        tw - if live || leaving || marked == Some(true) {
            60.0
        } else {
            0.0
        },
    );
    let g = ui.painter().layout_job(job);
    let extra_lines =
        if title.is_empty() { 0.0 } else { 1.0 } + if tag.is_some() { 1.0 } else { 0.0 };
    let block_h = g.size().y + extra_lines * 22.0;
    let mut y = rect.center().y - block_h / 2.0;
    let name_w = g.size().x;
    let gh = g.size().y;
    ui.painter().galley(egui::pos2(tx, y), g, theme::TEXT);
    if live || leaving {
        let (txt, col, bg) = if live {
            ("LIVE", Color32::WHITE, theme::LIVE)
        } else {
            ("…", theme::SOFT, theme::RAISED)
        };
        let lg = ui
            .painter()
            .layout_no_wrap(theme::spaced(txt), font(BOLD, 11.0), col);
        let lr = Rect::from_min_size(
            egui::pos2(tx + name_w + 10.0, y + gh / 2.0 - 10.0),
            egui::vec2(lg.size().x + 14.0, 20.0),
        );
        ui.painter().rect_filled(lr, 5.0, bg);
        ui.painter().galley(lr.center() - lg.size() / 2.0, lg, col);
    }
    y += gh + 3.0;
    if !title.is_empty() {
        let mut job = egui::text::LayoutJob::single_section(
            title,
            egui::TextFormat::simple(egui::FontId::proportional(14.5), theme::SOFT),
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width(tw);
        let g = ui.painter().layout_job(job);
        let h = g.size().y;
        ui.painter().galley(egui::pos2(tx, y), g, theme::SOFT);
        y += h + 4.0;
    }
    if let Some(t) = tag {
        let g = ui
            .painter()
            .layout_no_wrap(t, font(MEDIUM, 12.0), theme::SOFT);
        let r = Rect::from_min_size(egui::pos2(tx, y), egui::vec2(g.size().x + 14.0, 20.0));
        ui.painter().rect_filled(r, 6.0, theme::RAISED);
        ui.painter()
            .galley(r.center() - g.size() / 2.0, g, theme::SOFT);
    }
    if dragging {
        ui.painter()
            .rect_filled(rect, 10.0, Color32::from_black_alpha(120));
    }

    if matches!(act, RowAction::None) {
        if resp.drag_started() && can_drag {
            act = RowAction::DragStart;
        } else if resp.double_clicked() {
            act = RowAction::Edit;
        } else if resp.clicked() {
            act = RowAction::Select;
        }
    }
    if can_drag && hovered {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    (rect, act)
}

/// Tastatur auf der Seite (nicht, wenn ein Eingabefeld aktiv ist oder ein Fenster offen ist)
fn keys(app: &mut App, ui: &mut egui::Ui) {
    if ui.ctx().wants_keyboard_input()
        || app.items.editor.is_some()
        || app.items.sort.is_some()
        || app.choice.is_some()
    {
        return;
    }
    let n = app.core.with(|s| s.lowerthirds.len());
    let (up, down, enter, undo, redo) = ui.input_mut(|i| {
        let redo = i.consume_key(
            egui::Modifiers::COMMAND | egui::Modifiers::SHIFT,
            egui::Key::Z,
        ) || i.consume_key(egui::Modifiers::COMMAND, egui::Key::Y);
        (
            i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
            i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
            i.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
            i.consume_key(egui::Modifiers::COMMAND, egui::Key::Z),
            redo,
        )
    });
    if n > 0 {
        if up {
            app.items.selected = Some(app.items.selected.map_or(0, |s| s.saturating_sub(1)));
        }
        if down {
            app.items.selected = Some(app.items.selected.map_or(0, |s| (s + 1).min(n - 1)));
        }
        if enter {
            #[allow(unused_mut)]
            let mut enter_done = false;
            if let Some(s) = app.items.selected.filter(|s| *s < n && !enter_done) {
                if app.core.with(|st| st.active_id) == Some(s + 1) {
                    app.core.hide();
                } else {
                    app.core.show_by_id(s + 1);
                }
            }
        }
    }
    if undo {
        if let Some(prev) = app.items.undo.pop() {
            let now = app.core.with(|s| s.lowerthirds.clone());
            app.items.redo.push(now);
            app.core.set_lowerthirds(prev);
            app.show_toast(app.tr("Rückgängig gemacht"));
        }
    }
    if redo {
        if let Some(next) = app.items.redo.pop() {
            let now = app.core.with(|s| s.lowerthirds.clone());
            app.items.undo.push(now);
            app.core.set_lowerthirds(next);
            app.show_toast(app.tr("Wiederhergestellt"));
        }
    }
}

// ------------------------------------------------------------------ Bauchbinde bearbeiten

/// Bauchbinde bearbeiten (oder neu anlegen)
pub struct Editor {
    index: Option<usize>,
    /// alle Felder der Bauchbinde – unbekannte bleiben beim Speichern erhalten
    item: Value,
    name: String,
    title: String,
    group: String,
    new_group: Option<String>,
    own_hide: bool,
    hide_sec: u32,
    image: Option<String>,
    show_logo: bool,
    confirm_delete: bool,
    sent: Option<Value>,
}

impl Editor {
    fn new(index: Option<usize>, item: Value, group: &str) -> Self {
        let g = if index.is_some() {
            group_of(&item)
        } else {
            group.to_string()
        };
        let own_hide = item
            .get("useOwnAutoHide")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        let hide_sec = item.get("autoHide").and_then(Value::as_f64).unwrap_or(8.0) as u32;
        let image = item
            .get("image")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_string);
        let show_logo = match item.get("showGlobalLogo").and_then(Value::as_bool) {
            Some(b) => b,
            None => !item
                .get("hideGlobalLogo")
                .and_then(Value::as_bool)
                .unwrap_or(false),
        };
        Editor {
            index,
            name: html_to_field(&s(&item, "name")),
            title: html_to_field(&s(&item, "title")),
            item,
            group: g,
            new_group: None,
            own_hide,
            hide_sec,
            image,
            show_logo,
            confirm_delete: false,
            sent: None,
        }
    }

    fn group_name(&self) -> String {
        crate::core::clean_group_name(self.new_group.as_deref().unwrap_or(&self.group))
    }

    fn result(&self) -> Value {
        let mut it = self.item.clone();
        if !it.is_object() {
            it = json!({});
        }
        let o = it.as_object_mut().expect("Objekt");
        o.insert("name".into(), json!(field_to_html(&self.name)));
        o.insert("title".into(), json!(field_to_html(&self.title)));
        let g = self.group_name();
        if g.is_empty() {
            o.remove("group");
        } else {
            o.insert("group".into(), json!(g));
        }
        o.insert("useOwnAutoHide".into(), json!(self.own_hide));
        if self.own_hide {
            o.insert("autoHide".into(), json!(self.hide_sec.min(3600)));
        }
        o.insert(
            "image".into(),
            self.image.clone().map_or(Value::Null, Value::String),
        );
        o.insert("showGlobalLogo".into(), json!(self.show_logo));
        o.remove("hideGlobalLogo");
        o.remove("id");
        it
    }
}

fn empty_entry() -> Value {
    json!({ "name": "", "title": "", "image": null, "showGlobalLogo": true })
}

pub fn open_editor(app: &mut App, index: Option<usize>, group: &str) {
    let item = index
        .and_then(|i| app.core.with(|s| s.lowerthirds.get(i).cloned()))
        .unwrap_or_else(empty_entry);
    app.items.editor = Some(Editor::new(index, item, group));
}

/// Fenster der Seite: „Liste ordnen“ und „Bauchbinde bearbeiten“
pub fn editor_window(app: &mut App, ctx: &egui::Context) {
    if app.items.sort.is_some() {
        let live_uid = app.core.with(|s| {
            s.active_item
                .as_ref()
                .and_then(|i| i.get("uid").and_then(Value::as_str).map(str::to_string))
        });
        let en = app.en();
        let res = app.items.sort.as_mut().map(|d| d.show(ctx, live_uid, en));
        match res {
            Some(super::sort::Outcome::Apply(list, groups)) => {
                let before = app.core.with(|s| s.lowerthirds.clone());
                app.items.remember(before);
                app.core.set_groups(groups);
                app.core.set_lowerthirds(list);
                app.items.sort = None;
            }
            Some(super::sort::Outcome::Cancel) => app.items.sort = None,
            _ => {}
        }
    }
    let Some(mut ed) = app.items.editor.take() else {
        return;
    };
    let (groups, counts, live_idx) = app.core.with(|s| {
        let mut counts = HashMap::new();
        for it in &s.lowerthirds {
            *counts.entry(group_of(it)).or_insert(0usize) += 1;
        }
        (s.groups.clone(), counts, s.active_id.map(|i| i - 1))
    });
    let mut close = false;
    let mut save: Option<bool> = None; // Some(schließen?)
    let mut delete = false;
    let title = match ed.index {
        Some(i) => format!(
            "{} {} {}",
            app.tr("Bauchbinde"),
            i + 1,
            app.tr("bearbeiten")
        ),
        None => app.tr("Neue Bauchbinde"),
    };
    // eigenes Fenster; der Titel steht in der Fensterleiste
    let resp = super::dialog::Dialog::new("entry-editor", title).size(1200.0, 860.0).resizable(860.0, 560.0).margin(0.0).show(ctx, |ui| {
        let w = ui.available_width();
        ui.spacing_mut().item_spacing.y = 0.0;
        if ed.index.is_some() && ed.index == live_idx {
            egui::Frame::none().fill(theme::TOPBAR).inner_margin(egui::Margin::symmetric(24.0, 10.0)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    theme::pill(ui, "ON AIR", theme::LIVE_BG, theme::LIVE_TEXT, Some(Color32::from_rgb(0xFF, 0x63, 0x69)));
                    ui.label(RichText::new(app.tr("Diese Bauchbinde ist gerade auf Sendung – Speichern ändert sie sofort im Bild")).size(13.0).color(theme::LIVE_TEXT));
                });
            });
        }
        let footer_h = 74.0;
        let body_h = ui.available_height() - footer_h;
        let pv_w = (w * 0.42).max(340.0);
        let form_w = w - pv_w - 24.0 * 3.0;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(0.0, 10.0);
            ui.add_space(24.0);
            ui.allocate_ui_with_layout(egui::vec2(form_w, body_h), egui::Layout::top_down(egui::Align::Min), |ui| {
                egui::ScrollArea::vertical().id_salt("entry-form").auto_shrink([false, false]).max_height(body_h).show(ui, |ui| {
                    ui.set_width(form_w);
                    ui.add_space(20.0);
                    entry_form(app, ui, &mut ed, &groups, &counts);
                    ui.add_space(20.0);
                });
            });
            ui.add_space(24.0);
            ui.allocate_ui_with_layout(egui::vec2(pv_w, body_h), egui::Layout::top_down(egui::Align::Min), |ui| {
                ui.set_width(pv_w);
                ui.add_space(20.0);
                theme::sandbox_card().show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        theme::h2(ui, &app.tr("Editor-Vorschau · Bauchbinde"));
                    });
                    ui.add_space(4.0);
                    app.preview_block(ui, super::Slot::Entry, ui.available_height() * 0.6);
                    ui.add_space(6.0);
                    if theme::button(ui, theme::Kind::Plain, Some(Icon::Play), &app.tr("Animation testen")).clicked() {
                        app.entry_pv.post(json!({ "bbPreview": "test", "item": preview_item(&ed) }));
                    }
                });
            });
        });
        // Fuß
        super::widgets::separator(ui);
        ui.add_space(14.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            ui.add_space(24.0);
            if ed.index.is_some() {
                if ed.confirm_delete {
                    ui.label(RichText::new(app.tr("Diese Bauchbinde wirklich löschen?")).color(theme::LIVE_TEXT));
                    if theme::button(ui, theme::Kind::Live, Some(Icon::Trash), &app.tr("Löschen")).clicked() {
                        delete = true;
                    }
                    if theme::button(ui, theme::Kind::Plain, None, &app.tr("Abbrechen")).clicked() {
                        ed.confirm_delete = false;
                    }
                } else if theme::button(ui, theme::Kind::Plain, Some(Icon::Trash), &app.tr("Bauchbinde löschen")).clicked() {
                    ed.confirm_delete = true;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(24.0);
                let label = if ed.index.is_some() { app.tr("Speichern") } else { app.tr("Speichern und schließen") };
                if theme::button(ui, theme::Kind::Go, None, &label).clicked() {
                    save = Some(true);
                }
                if ed.index.is_none() && theme::button(ui, theme::Kind::Raised, None, &app.tr("Speichern und nächste anlegen")).clicked() {
                    save = Some(false);
                }
                if theme::button(ui, theme::Kind::Plain, None, &app.tr("Abbrechen")).clicked() {
                    close = true;
                }
            });
        });
    });
    if resp.should_close() && !ed.confirm_delete && ed.new_group.is_none() {
        close = true;
    }
    // Vorschau aktuell halten
    let pi = preview_item(&ed);
    if ed.sent.as_ref() != Some(&pi) {
        app.entry_pv
            .post_sticky(json!({ "bbPreview": "set", "item": pi.clone() }));
        ed.sent = Some(pi);
    }
    if delete {
        if let Some(i) = ed.index {
            let before = app.core.with(|s| s.lowerthirds.clone());
            app.items.remember(before);
            app.core.delete_entry(i);
        }
        return;
    }
    if let Some(and_close) = save {
        let before = app.core.with(|s| s.lowerthirds.clone());
        app.items.remember(before);
        let pos = app.core.save_entry(ed.index, ed.result());
        app.items.selected = Some(pos);
        if and_close {
            return;
        }
        // nächste neue Bauchbinde: gleich wieder in dieselbe Gruppe
        let g = ed.group_name();
        ed = Editor::new(None, empty_entry(), &g);
    }
    if !close {
        app.items.editor = Some(ed);
    }
}

fn preview_item(ed: &Editor) -> Value {
    let mut it = ed.result();
    if let Some(i) = ed.index {
        it["id"] = json!(i + 1);
    }
    it
}

fn field_label(ui: &mut egui::Ui, text: &str) {
    ui.label(
        RichText::new(text)
            .font(font(MEDIUM, 13.5))
            .color(theme::SOFT),
    );
}

fn note(ui: &mut egui::Ui, text: &str) {
    ui.add(egui::Label::new(RichText::new(text).size(13.0).color(theme::MUTED)).wrap());
}

fn entry_form(
    app: &mut App,
    ui: &mut egui::Ui,
    ed: &mut Editor,
    groups: &[String],
    counts: &HashMap<String, usize>,
) {
    ui.spacing_mut().item_spacing = egui::vec2(10.0, 8.0);
    theme::set(ui, &app.tr("Text"), "", |ui| {
        let half = (ui.available_width() - 14.0) / 2.0;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 14.0;
            let first = ed.sent.is_none();
            for (label, value, focus) in [
                (app.tr("Name"), &mut ed.name, first),
                (app.tr("Titel"), &mut ed.title, false),
            ] {
                ui.vertical(|ui| {
                    ui.set_width(half);
                    field_label(ui, &label);
                    let r = ui.add(
                        egui::TextEdit::multiline(value)
                            .desired_rows(2)
                            .desired_width(half)
                            .margin(egui::Margin::symmetric(12.0, 10.0))
                            .font(egui::FontId::proportional(15.0)),
                    );
                    if focus {
                        r.request_focus();
                    }
                });
            }
        });
        note(
            ui,
            &app.tr("Ein Zeilenumbruch im Feld erscheint auch in der Bauchbinde."),
        );
    });
    ui.add_space(6.0);
    theme::set(ui, &app.tr("Gruppe"), "", |ui| {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
            let cur = crate::core::clean_group_name(&ed.group);
            let none_on = cur.is_empty() && ed.new_group.is_none();
            if theme::chip(ui, &app.tr("Ohne Gruppe"), None, none_on).clicked() {
                ed.group.clear();
                ed.new_group = None;
            }
            for g in groups {
                let on = cur == *g && ed.new_group.is_none();
                let n = counts.get(g).copied().unwrap_or(0);
                if theme::chip(ui, g, Some(n), on).clicked() {
                    ed.group = g.clone();
                    ed.new_group = None;
                }
            }
            if theme::chip(
                ui,
                &format!("+ {}", app.tr("Neue Gruppe")),
                None,
                ed.new_group.is_some(),
            )
            .clicked()
                && ed.new_group.is_none()
            {
                ed.new_group = Some(String::new());
            }
        });
        let mut done = false;
        if let Some(ng) = ed.new_group.as_mut() {
            ui.horizontal(|ui| {
                let hint = if groups.is_empty() {
                    app.tr("ohne Gruppe – z. B. Tag 1")
                } else {
                    app.tr("Name der neuen Gruppe")
                };
                let r = ui.add(theme::text_input(ng, &hint).desired_width(280.0));
                if r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    done = true;
                }
                if theme::button_ex(
                    ui,
                    theme::Kind::Plain,
                    Some(Icon::Close),
                    "",
                    40.0,
                    40.0,
                    true,
                )
                .on_hover_text(app.tr("Abbrechen"))
                .clicked()
                {
                    done = true;
                }
            });
        }
        if done {
            ed.new_group = None;
        }
        note(ui, &app.tr("Optional. Bauchbinden einer Gruppe stehen in der Liste zusammen unter einer Überschrift, die sich zuklappen lässt. Eine neue Bauchbinde kommt ans Ende ihrer Gruppe."));
    });
    ui.add_space(6.0);
    theme::set(ui, &app.tr("Bild und Logo"), "", |ui| {
        super::widgets::image_field(app, ui, &mut ed.image, "Bild", 110.0, false);
        note(
            ui,
            &app.tr("Optional, zum Beispiel ein Porträt. Erscheint nur in dieser Bauchbinde."),
        );
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            theme::switch(ui, &mut ed.show_logo);
            ui.label(app.tr("Logo anzeigen"));
        });
    });
    ui.add_space(6.0);
    theme::set(ui, &app.tr("Standzeit"), "", |ui| {
        ui.horizontal(|ui| {
            theme::switch(ui, &mut ed.own_hide);
            ui.label(app.tr("Eigene Standzeit für diese Bauchbinde"));
        });
        ui.add_enabled_ui(ed.own_hide, |ui| {
            ui.horizontal(|ui| {
                ui.label(app.tr("Automatisch ausblenden nach"));
                ui.add(
                    egui::DragValue::new(&mut ed.hide_sec)
                        .range(0..=3600)
                        .speed(0.2),
                );
                ui.label("s");
            });
        });
        note(ui, &app.tr("0 = bleibt stehen, bis sie ausgeblendet wird"));
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fields() {
        assert_eq!(
            html_to_field("Max&nbsp;Muster<br>Zeile &lt;b&gt;"),
            "Max Muster\nZeile <b>"
        );
        assert_eq!(field_to_html("A B\n<i>"), "A&nbsp;B<br>&lt;i&gt;");
    }
}
