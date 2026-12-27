//! Seiten „Gestaltung“ und „Animation“.
//!
//! Gestaltung: ein Aussehen für alle Bauchbinden, gewählt aus den Hausvorlagen (mit Vorschaubildern), dazu ein
//! Logo. Animation: eine fertige Animation für alle Bauchbinden. Beide mit einer Vorschau, die nie auf Sendung geht.
//! Das CSS baut die Ausgabeseite selbst aus den Daten der Gestaltung (playout-engine.js, cssOfDesign).

use super::assets::{font, Icon, BOLD, MEDIUM, SEMIBOLD};
use super::{plain_text, theme, App};
use egui::{Color32, Rect, RichText, Sense, Stroke};
use serde_json::{json, Value};
use std::sync::OnceLock;

/// Teile einer Gestaltung, die zum Aussehen gehören (Logo, Schriften und CSS-Zusätze bleiben beim Übernehmen)
const STYLE_KEYS: [&str; 9] = [
    "white",
    "container",
    "layoutOrder",
    "logoStyle",
    "imageStyle",
    "textStyle",
    "h1",
    "h2",
    "accent",
];

pub struct Data {
    pub house_groups: Vec<(String, String)>,
    pub house: Vec<Value>,
    pub anim_groups: Vec<(String, String, String)>,
    pub anims: Vec<Value>,
    pub sample_logo: String,
    pub sample_photo: String,
}

pub fn data() -> &'static Data {
    static D: OnceLock<Data> = OnceLock::new();
    D.get_or_init(|| {
        let h: Value = serde_json::from_str(include_str!("../../assets/data/house-presets.json"))
            .unwrap_or_default();
        let a: Value =
            serde_json::from_str(include_str!("../../assets/data/animation-presets.json"))
                .unwrap_or_default();
        let m: Value = serde_json::from_str(include_str!("../../assets/data/sample-media.json"))
            .unwrap_or_default();
        let st = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        Data {
            house_groups: h["groups"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|g| (st(g, "id"), st(g, "label")))
                .collect(),
            house: h["presets"].as_array().cloned().unwrap_or_default(),
            anim_groups: a["groups"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|g| (st(g, "id"), st(g, "label"), st(g, "note")))
                .collect(),
            anims: a["presets"].as_array().cloned().unwrap_or_default(),
            sample_logo: st(&m, "logo"),
            sample_photo: st(&m, "photo"),
        }
    })
}

#[derive(Default)]
pub struct DesignPage {
    house_group: String,
    anim_group: String,
    /// Animation-Vorschau: ist die Bauchbinde gerade zu sehen?
    anim_shown: bool,
    sent_item: Option<Value>,
    sent_logo: Option<String>,
}

pub(crate) fn st(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}

/// Welche fertige Animation ist eingestellt? (gleiche Schritte für Ein- und Ausblenden)
pub fn preset_id_of(animation: &Value) -> Option<String> {
    data()
        .anims
        .iter()
        .find(|p| p.get("show") == animation.get("show") && p.get("hide") == animation.get("hide"))
        .map(|p| st(p, "id"))
}

fn anim_by_id(id: &str) -> Option<&'static Value> {
    data().anims.iter().find(|p| st(p, "id") == id)
}

pub(crate) fn anim_label(p: &Value, en: bool) -> String {
    super::assets::tr(en, &st(p, "label"))
}

/// Wann ist ein Ablauf fertig? Bei „Wort für Wort“ / „Buchstabe für Buchstabe“ zählt der Text der Bauchbinde mit.
pub fn phase_total_for(steps: &Value, item: &Value) -> f64 {
    let mut max: f64 = 0.0;
    for s in steps.as_array().into_iter().flatten() {
        let n = |k: &str| s.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        let mut end = n("delay") + n("duration");
        if let Some(split) = s.get("split").and_then(Value::as_str) {
            let sel = st(s, "selector");
            let key = if sel.trim() == "h2" || sel.ends_with(" h2") {
                "title"
            } else {
                "name"
            };
            let text = plain_text(&st(item, key));
            let parts = if split == "chars" {
                text.chars().filter(|c| !c.is_whitespace()).count()
            } else {
                text.split_whitespace().count()
            };
            end += n("stagger") * (parts.max(1) - 1) as f64;
        }
        max = max.max(end);
    }
    max
}

/// Fertige Animation übernehmen; der Wechsel ist danach „nacheinander“ (die neue kommt, wenn die alte weg ist)
fn apply_animation(app: &App, preset: &Value, item: &Value) {
    app.core.set_animation(template_animation(app, preset, item));
}

/// Animation nach einer fertigen Vorlage (Grundlage: die aktuelle)
pub(crate) fn template_animation(app: &App, preset: &Value, item: &Value) -> Value {
    template_animation_for(app.core.with(|s| s.animation.clone()), preset, item)
}

/// Fertige Animation auf eine vorhandene Animation anwenden
pub(crate) fn template_animation_for(mut a: Value, preset: &Value, item: &Value) -> Value {
    if !a.is_object() {
        a = json!({});
    }
    a["type"] = json!("structured");
    a["show"] = preset["show"].clone();
    a["hide"] = preset["hide"].clone();
    a["switchDelay"] = json!(phase_total_for(&a["hide"], item));
    a
}

/// Eigene Farben der Gestaltung (Primär-, Sekundärfarbe) als #RRGGBB
fn brand_of(design: &Value) -> Vec<String> {
    crate::core::brand::clean_brand(&design["brandColors"])
        .iter()
        .filter_map(|c| crate::core::brand::parse_color(&json!(c)))
        .map(crate::core::brand::to_hex)
        .collect()
}

/// Vorlage in den eigenen Farben
fn branded(p: &Value, brand: &[String]) -> Value {
    crate::core::brand::apply_brand(&p["design"], brand)
}

/// Aussehen einer Vorlage übernehmen (in den eigenen Farben). Die Vorlage wird gemerkt, damit eine neue Farbe
/// die Gestaltung gleich mit umfärbt.
fn apply_style(app: &App, p: &Value) {
    app.core.set_design(template_design(app, p));
}

/// Gestaltung nach einer Hausvorlage in den eigenen Farben (Grundlage: die aktuelle, Logo bleibt)
pub(crate) fn template_design(app: &App, p: &Value) -> Value {
    template_design_for(app.core.with(|s| s.design.clone()), p)
}

/// Hausvorlage auf eine vorhandene Gestaltung anwenden (Logo und eigene Farben bleiben)
pub(crate) fn template_design_for(mut d: Value, p: &Value) -> Value {
    if !d.is_object() {
        d = json!({});
    }
    let preset_design = branded(p, &brand_of(&d));
    for k in STYLE_KEYS {
        if let Some(v) = preset_design.get(k) {
            d[k] = v.clone();
        }
    }
    d["templateId"] = json!(st(p, "id"));
    // das CSS baut die Ausgabeseite aus den Daten; leer heißt für ältere Versionen: neu erzeugen
    d["unifiedCss"] = json!("");
    d
}

/// Beispiel-Bauchbinde der Vorschauen: eine aus der Liste oder ein Beispieltext
pub(crate) fn sample_item(app: &mut App) -> Value {
    let list = app.core.with(|s| s.lowerthirds.clone());
    if app.sample_index < 0 || app.sample_index as usize >= list.len() {
        app.sample_index = if list.is_empty() { -1 } else { 0 };
    }
    let mut it = if app.sample_index >= 0 {
        list[app.sample_index as usize].clone()
    } else {
        json!({ "name": "Max Mustermann", "title": "Beispiel-Titel", "image": null })
    };
    it["id"] = json!("preview");
    if app.sample_photo
        && it
            .get("image")
            .and_then(Value::as_str)
            .is_none_or(str::is_empty)
    {
        it["image"] = json!(data().sample_photo);
    }
    it
}

fn sample_select(app: &mut App, ui: &mut egui::Ui, width: f32) {
    let list = app.core.with(|s| s.lowerthirds.clone());
    let label_of = |i: i64| {
        if i < 0 {
            format!("{}: Max Mustermann", app.tr("Beispiel"))
        } else {
            let n = plain_text(&st(&list[i as usize], "name"));
            format!(
                "{} · {}",
                i + 1,
                if n.is_empty() {
                    app.tr("Ohne Namen")
                } else {
                    n
                }
            )
        }
    };
    let cur = label_of(app.sample_index);
    let mut pick = None;
    egui::ComboBox::from_id_salt(("sample", ui.id()))
        .selected_text(cur)
        .width(width)
        .height(400.0)
        .show_ui(ui, |ui| {
            if list.is_empty() {
                let _ = ui.selectable_label(true, label_of(-1));
            }
            for i in 0..list.len() as i64 {
                if ui
                    .selectable_label(app.sample_index == i, label_of(i))
                    .clicked()
                {
                    pick = Some(i);
                }
            }
        });
    if let Some(i) = pick {
        app.sample_index = i;
    }
}

/// Vorschau auf aktuellem Stand halten (Beispiel-Bauchbinde, Beispiel-Logo)
fn sync_preview(app: &mut App) {
    let item = sample_item(app);
    let hold = false;
    if !hold && app.design.sent_item.as_ref() != Some(&item) {
        app.pv
            .post_sticky(json!({ "bbPreview": "set", "item": item.clone() }));
        app.design.sent_item = Some(item);
        app.design.anim_shown = true;
    }
    let logo = if app.sample_logo {
        data().sample_logo.clone()
    } else {
        String::new()
    };
    if app.design.sent_logo.as_ref() != Some(&logo) {
        app.pv
            .post_sticky(json!({ "bbPreview": "sampleLogo", "src": logo.clone() }));
        app.design.sent_logo = Some(logo);
    }
}

/// zwei Spalten: links die Seite (scrollt), rechts die Vorschau
fn two_cols(
    app: &mut App,
    ui: &mut egui::Ui,
    main: impl FnOnce(&mut App, &mut egui::Ui),
    side: impl FnOnce(&mut App, &mut egui::Ui),
) {
    let total = ui.available_width();
    let side_w = (total * 0.42).max(340.0).min(total * 0.5);
    let main_w = total - side_w - 28.0;
    let h = ui.available_height();
    ui.horizontal_top(|ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(main_w, h),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                egui::ScrollArea::vertical()
                    .id_salt("page-main")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.set_width(main_w - 12.0);
                        main(app, ui);
                        ui.add_space(28.0);
                    });
            },
        );
        ui.add_space(28.0 - ui.spacing().item_spacing.x);
        ui.allocate_ui_with_layout(
            egui::vec2(side_w, h),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(side_w);
                side(app, ui);
            },
        );
    });
}

fn preview_head(app: &mut App, ui: &mut egui::Ui, title: &str) {
    ui.horizontal(|ui| {
        theme::h2(ui, &app.tr(title));
    });
}

// ------------------------------------------------------------------ Gestaltung

pub fn design_page(app: &mut App, ui: &mut egui::Ui) {
    sync_preview(app);
    two_cols(app, ui, design_main, |app, ui| {
        theme::sandbox_card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            preview_head(app, ui, "Editor-Vorschau · Gestaltung");
            app.preview_block(ui, super::Slot::Gestaltung, ui.available_height() * 0.55);
            ui.label(
                RichText::new(app.tr("Beispieltext aus"))
                    .size(13.5)
                    .color(theme::SOFT),
            );
            ui.horizontal(|ui| {
                let w = ui.available_width() - 170.0;
                sample_select(app, ui, w);
                if theme::button(ui, theme::Kind::Plain, None, &app.tr("Animation testen"))
                    .clicked()
                {
                    let it = sample_item(app);
                    app.pv.post(json!({ "bbPreview": "test", "item": it }));
                }
            });
        });
        // Farben direkt bei der Vorschau: man sieht sofort, wie sie wirken
        ui.add_space(12.0);
        theme::set(ui, &app.tr("Farben"), "", |ui| brand_colors(app, ui));
        ui.add_space(12.0);
        theme::set(ui, &app.tr("Größe"), "", |ui| size_slider(app, ui));
    });
}

/// Galerie der Hausvorlagen (Gruppen als Chips, Karten mit Vorschaubild). Rückgabe: angeklickte Vorlage
pub(crate) fn house_gallery(app: &mut App, ui: &mut egui::Ui, logo: Option<&str>) -> Option<Value> {
    let en = app.en();
    let d = data();
    if app.design.house_group.is_empty() {
        app.design.house_group = "alle".into();
    }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
            if theme::chip(
                ui,
                &app.tr("Alle"),
                Some(d.house.len()),
                app.design.house_group == "alle",
            )
            .clicked()
            {
                app.design.house_group = "alle".into();
                app.thumbs.clear_queue();
            }
            for (id, label) in &d.house_groups {
                let n = d.house.iter().filter(|p| st(p, "group") == *id).count();
                if theme::chip(ui, &app.tr(label), Some(n), app.design.house_group == *id).clicked()
                {
                    app.design.house_group = id.clone();
                    app.thumbs.clear_queue();
                }
            }
        });
        ui.add_space(8.0);
        let shown: Vec<&Value> = d
            .house
            .iter()
            .filter(|p| {
                app.design.house_group == "alle" || st(p, "group") == app.design.house_group
            })
            .collect();
        let gap = 12.0;
        let cols = ((ui.available_width() + gap) / (180.0 + gap))
            .floor()
            .max(1.0) as usize;
        let cw = (ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32;
        let mut clicked = None;
        for chunk in shown.chunks(cols) {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for p in chunk {
                    if preset_card(app, ui, p, cw, logo, en).clicked() {
                        clicked = Some((*p).clone());
                    }
                }
            });
            ui.add_space(gap - ui.spacing().item_spacing.y);
        }
    clicked
}

fn design_main(app: &mut App, ui: &mut egui::Ui) {
    let hint = "Ein Aussehen für alle Bauchbinden";
    theme::h1(ui, &app.tr("Gestaltung"), &app.tr(hint));
    ui.add_space(12.0);
    let logo = app.core.with(|s| {
        s.design
            .get("logo")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_string)
    });
    let anim_now = app.core.with(|s| preset_id_of(&s.animation));
    if app.design.house_group.is_empty() {
        app.design.house_group = "alle".into();
    }
    theme::set(ui, &app.tr("Vorlagen"), "", |ui| {
        if let Some(p) = house_gallery(app, ui, logo.as_deref()) {
            ask_apply_house(app, p, anim_now.clone());
        }
    });
    ui.add_space(12.0);
    theme::set(ui, &app.tr("Logo für alle Bauchbinden"), "", |ui| {
        let mut logo = logo.clone();
        if super::widgets::image_field(app, ui, &mut logo, "Logo", 120.0, true) {
            let mut d = app.core.with(|s| s.design.clone());
            d["logo"] = logo.map(Value::String).unwrap_or(Value::Null);
            app.core.set_design(d);
        }
        ui.label(
            RichText::new(app.tr("PNG mit durchsichtigem Hintergrund eignet sich am besten."))
                .size(13.0)
                .color(theme::MUTED),
        );
        ui.label(RichText::new(app.tr("Ob das Logo bei einer einzelnen Bauchbinde erscheint, stellst du beim Bearbeiten dieser Bauchbinde ein.")).size(13.0).color(theme::MUTED));
    });

}

/// Primär- und Sekundärfarbe ändern; stammt die Gestaltung aus einer Vorlage, wird sie gleich mit umgefärbt
fn set_brand(app: &mut App, brand: Vec<String>) {
    let mut d = app.core.with(|s| s.design.clone());
    if !d.is_object() {
        d = json!({});
    }
    d["brandColors"] = json!(brand);
    let tpl = d
        .get("templateId")
        .and_then(Value::as_str)
        .and_then(|id| data().house.iter().find(|p| st(p, "id") == id))
        .cloned();
    if let Some(p) = tpl {
        let preset_design = branded(&p, &brand);
        for k in STYLE_KEYS {
            if let Some(v) = preset_design.get(k) {
                d[k] = v.clone();
            }
        }
        d["unifiedCss"] = json!("");
    }
    app.core.set_design(d);
}

/// Primär- und Sekundärfarbe
/// Größe der ganzen Bauchbinde in Prozent (die Teile behalten ihr Verhältnis zueinander)
fn size_slider(app: &mut App, ui: &mut egui::Ui) {
    let cur = app.core.with(|s| {
        s.design
            .get("scale")
            .and_then(Value::as_f64)
            .unwrap_or(100.0)
    });
    let mut v = cur;
    ui.horizontal(|ui| {
        ui.spacing_mut().slider_width = (ui.available_width() - 190.0).max(120.0);
        ui.add(
            egui::Slider::new(&mut v, 50.0..=200.0)
                .step_by(1.0)
                .suffix(" %"),
        );
        if v != 100.0
            && theme::button_ex(
                ui,
                theme::Kind::Plain,
                None,
                &app.tr("100 %"),
                30.0,
                0.0,
                true,
            )
            .clicked()
        {
            v = 100.0;
        }
    });
    if v != cur {
        let mut d = app.core.with(|s| s.design.clone());
        if d.is_object() {
            d["scale"] = json!(v);
            app.core.set_design(d);
        }
    }
}

fn brand_colors(app: &mut App, ui: &mut egui::Ui) {
    let brand = app.core.with(|s| brand_of(&s.design));
    let mut next = brand.clone();
    egui::Grid::new("brand-grid")
        .num_columns(2)
        .spacing([14.0, 10.0])
        .show(ui, |ui| {
            for (i, label) in ["Primärfarbe", "Sekundärfarbe"].into_iter().enumerate() {
                if i > next.len() {
                    break;
                }
                ui.label(RichText::new(app.tr(label)).color(theme::SOFT));
                ui.horizontal(|ui| {
                    if let Some(c) = next.get_mut(i) {
                        super::widgets::color_field(ui, c, ("brand", i));
                        if theme::button_ex(
                            ui,
                            theme::Kind::Plain,
                            Some(Icon::Close),
                            "",
                            30.0,
                            30.0,
                            true,
                        )
                        .on_hover_text(app.tr("Farbe entfernen"))
                        .clicked()
                        {
                            next.remove(i);
                        }
                    } else {
                        let add = if i == 0 {
                            app.tr("Primärfarbe festlegen")
                        } else {
                            app.tr("Sekundärfarbe hinzufügen")
                        };
                        if theme::button_ex(
                            ui,
                            theme::Kind::Plain,
                            Some(Icon::Plus),
                            &add,
                            34.0,
                            0.0,
                            true,
                        )
                        .clicked()
                        {
                            next.push(crate::core::brand::DEFAULT_BRAND[i].into());
                        }
                    }
                });
                ui.end_row();
            }
        });
    if next != brand {
        set_brand(app, next);
    }
}

fn ask_apply_house(app: &mut App, p: Value, anim_now: Option<String>) {
    let en = app.en();
    let name = app.tr(&st(&p, "name"));
    let text = if en {
        format!("Apply template “{name}”?\n\nThe look of the lower thirds is replaced. The logo is kept.")
    } else {
        format!("Vorlage „{name}“ übernehmen?\n\nDas Aussehen der Bauchbinden wird ersetzt. Das Logo bleibt erhalten.")
    };
    let anim =
        anim_by_id(&st(&p, "anim")).filter(|a| anim_now.as_deref() != Some(st(a, "id").as_str()));
    let title = app.tr("Vorlage übernehmen");
    match anim {
        Some(a) => {
            let label = anim_label(a, en);
            let text = if en {
                format!("{text}\n\nThe animation “{label}” goes with it. If you take it too, the current animation is replaced.")
            } else {
                format!("{text}\n\nDazu passt die Animation „{label}“. Übernimmst du sie mit, wird die bisherige Animation ersetzt.")
            };
            let with = if en {
                format!("With animation “{label}”")
            } else {
                format!("Mit Animation „{label}“")
            };
            app.choice = Some(super::Choice {
                title,
                text,
                buttons: vec![
                    (with, theme::Kind::Go),
                    (app.tr("Nur das Aussehen"), theme::Kind::Raised),
                    (app.tr("Abbrechen"), theme::Kind::Plain),
                ],
                on_pick: Box::new(move |app, i| {
                    if i <= 1 {
                        apply_style(app, &p);
                    }
                    if i == 0 {
                        let it = sample_item(app);
                        apply_animation(app, a, &it);
                    }
                }),
            });
        }
        None => {
            app.choice = Some(super::Choice {
                title,
                text,
                buttons: vec![
                    (app.tr("Übernehmen"), theme::Kind::Go),
                    (app.tr("Abbrechen"), theme::Kind::Plain),
                ],
                on_pick: Box::new(move |app, i| {
                    if i == 0 {
                        apply_style(app, &p);
                    }
                }),
            });
        }
    }
}

/// Was das Vorschaubild einer Hausvorlage zeigt: ihre Gestaltung mit dem eigenen Logo (sonst bei Logo-Vorlagen
/// dem Beispiel-Logo) und den Beispieltext, bei Foto-Vorlagen mit Beispielfoto
pub fn thumb_input(p: &Value, logo: Option<&str>) -> (String, Value, Value) {
    let d = data();
    let mut design = p["design"].clone();
    let shown_logo = logo.map(str::to_string).or_else(|| {
        p.get("logo")
            .and_then(Value::as_bool)
            .unwrap_or(false)
            .then(|| d.sample_logo.clone())
    });
    design["logo"] = shown_logo.map_or(Value::Null, Value::String);
    let photo = p.get("photo").and_then(Value::as_bool).unwrap_or(false);
    let item = json!({ "name": "Max Mustermann", "title": "Beispiel-Titel", "image": if photo { json!(d.sample_photo) } else { Value::Null }, "id": "preview", "showGlobalLogo": true });
    (st(p, "id"), design, item)
}

/// Alle Vorschaubilder anfordern (zum Erzeugen der mitgelieferten Bilder: BB_RENDER_THUMBS=1)
pub fn request_all_thumbs(app: &mut App, ctx: &egui::Context) {
    for p in &data().house {
        let (id, design, item) = thumb_input(p, None);
        let _ = app.thumbs.want(ctx, &id, &design, &item);
    }
}

/// Karte einer Hausvorlage: Vorschaubild, Name, Beschreibung, passende Animation
fn preset_card(
    app: &mut App,
    ui: &mut egui::Ui,
    p: &Value,
    w: f32,
    logo: Option<&str>,
    en: bool,
) -> egui::Response {
    let thumb_h = (w * 0.5).round();
    let name = app.tr(&st(p, "name"));
    let note = app.tr(&st(p, "note"));
    let anim = anim_by_id(&st(p, "anim")).map(|a| anim_label(a, en));
    // Höhe der Texte
    let tw = w - 28.0;
    let ng = ui
        .painter()
        .layout(name, font(SEMIBOLD, 15.0), theme::TEXT, tw);
    let og = ui
        .painter()
        .layout(note, egui::FontId::proportional(13.5), theme::SOFT, tw);
    let ag = anim.map(|a| {
        let mut job = egui::text::LayoutJob::default();
        job.append(
            &format!("{}: ", app.tr("Animation")),
            0.0,
            egui::TextFormat::simple(egui::FontId::proportional(13.0), theme::SOFT),
        );
        job.append(
            &a,
            0.0,
            egui::TextFormat::simple(font(SEMIBOLD, 13.0), theme::TEXT),
        );
        job.wrap.max_width = tw;
        ui.painter().layout_job(job)
    });
    let text_h = 12.0
        + ng.size().y
        + 4.0
        + og.size().y
        + ag.as_ref().map_or(0.0, |g| 8.0 + g.size().y)
        + 14.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, thumb_h + text_h), Sense::click());
    let hovered = resp.hovered();
    let p_ = ui.painter();
    p_.rect(
        rect,
        10.0,
        theme::PANEL,
        Stroke::new(
            1.0,
            if hovered {
                Color32::from_rgb(0x5A, 0x60, 0x67)
            } else {
                theme::LINE_STRONG
            },
        ),
    );
    // Vorschaubild auf ruhigem Verlauf
    let tr_ = Rect::from_min_size(rect.min, egui::vec2(w, thumb_h)).shrink(1.0);
    let mut mesh = egui::Mesh::default();
    let (a, b) = (
        Color32::from_rgb(0x3A, 0x41, 0x4A),
        Color32::from_rgb(0x1E, 0x22, 0x27),
    );
    mesh.colored_vertex(tr_.left_top(), a);
    mesh.colored_vertex(tr_.right_top(), a);
    mesh.colored_vertex(tr_.right_bottom(), b);
    mesh.colored_vertex(tr_.left_bottom(), b);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p_.add(egui::Shape::Mesh(mesh.into()));
    // Vorschaubilder zeigen die Vorlage in ihren Originalfarben (eigene Farben gelten beim Übernehmen)
    let (id, design, item) = thumb_input(p, logo);
    let ctx = ui.ctx().clone();
    if ui.is_rect_visible(rect) {
        if let Some(t) = app.thumbs.want(&ctx, &id, &design, &item) {
            let sz = t.size_vec2();
            let s = ((tr_.width() - 20.0) / sz.x).min((tr_.height() - 16.0) / sz.y);
            let r = Rect::from_center_size(tr_.center(), sz * s);
            ui.painter().image(
                t.id(),
                r,
                Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        } else {
            ui.painter().text(
                tr_.center(),
                egui::Align2::CENTER_CENTER,
                "…",
                egui::FontId::proportional(18.0),
                theme::MUTED,
            );
        }
    }
    let mut y = tr_.bottom() + 12.0;
    let x = rect.left() + 14.0;
    let nh = ng.size().y;
    ui.painter().galley(egui::pos2(x, y), ng, theme::TEXT);
    y += nh + 4.0;
    let oh = og.size().y;
    ui.painter().galley(egui::pos2(x, y), og, theme::SOFT);
    y += oh + 8.0;
    if let Some(g) = ag {
        ui.painter().galley(egui::pos2(x, y), g, theme::TEXT);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

// ------------------------------------------------------------------ Animation

pub fn animation_page(app: &mut App, ui: &mut egui::Ui) {
    sync_preview(app);
    two_cols(app, ui, animation_main, |app, ui| {
        theme::sandbox_card().show(ui, |ui| {
            ui.set_width(ui.available_width());
            preview_head(app, ui, "Editor-Vorschau · Animation");
            app.preview_block(ui, super::Slot::Animation, ui.available_height() * 0.55);
            ui.add_space(4.0);
            let w = ui.available_width();
            if app.design.anim_shown {
                if theme::button_ex(
                    ui,
                    theme::Kind::Raised,
                    Some(Icon::EyeOff),
                    &app.tr("Ausblenden"),
                    44.0,
                    w,
                    true,
                )
                .clicked()
                {
                    app.design.anim_shown = false;
                    app.pv.post(json!({ "bbPreview": "hide" }));
                }
            } else if theme::button_ex(
                ui,
                theme::Kind::Raised,
                Some(Icon::Play),
                &app.tr("Einblenden"),
                44.0,
                w,
                true,
            )
            .clicked()
            {
                test_show(app);
            }
            ui.label(
                RichText::new(app.tr("Mit welcher Bauchbinde testen?"))
                    .size(13.5)
                    .color(theme::SOFT),
            );
            sample_select(app, ui, w - 8.0);
            let mut logo = app.sample_logo;
            let mut photo = app.sample_photo;
            let a = ui
                .checkbox(
                    &mut logo,
                    app.tr("Beispiel-Logo zeigen (solange kein eigenes Logo geladen ist)"),
                )
                .changed();
            let b = ui
                .checkbox(
                    &mut photo,
                    app.tr("Beispielbild zeigen (wenn die Bauchbinde kein eigenes Bild hat)"),
                )
                .changed();
            if a || b {
                app.sample_logo = logo;
                app.sample_photo = photo;
                app.save_sample();
            }
        });
    });
}

pub(crate) fn test_show(app: &mut App) {
    app.design.anim_shown = true;
    let it = sample_item(app);
    app.pv.post(json!({ "bbPreview": "show", "item": it }));
}

fn animation_main(app: &mut App, ui: &mut egui::Ui) {
    theme::h1(
        ui,
        &app.tr("Animation"),
        &app.tr("Wie Bauchbinden ins Bild kommen und wieder gehen"),
    );
    ui.add_space(12.0);
    {
        let active = app.core.with(|s| preset_id_of(&s.animation));
        theme::set(ui, &app.tr("Vorlagen"), "", |ui| {
            if let Some(p) = anim_gallery(app, ui, active.as_deref()) {
                if active.as_deref() != Some(st(&p, "id").as_str()) {
                    let it = sample_item(app);
                    apply_animation(app, &p, &it);
                    app.pv.post(json!({ "bbPreview": "js", "animation": app.core.with(|s| s.animation.clone()) }));
                }
                test_show(app);
            }
        });
    }
}

/// Galerie der fertigen Animationen. Rückgabe: angeklickte Animation
pub(crate) fn anim_gallery(app: &mut App, ui: &mut egui::Ui, active: Option<&str>) -> Option<Value> {
    let en = app.en();
    let d = data();
    if app.design.anim_group.is_empty() {
        app.design.anim_group = "alle".into();
    }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(8.0, 8.0);
            if theme::chip(
                ui,
                &app.tr("Alle"),
                Some(d.anims.len()),
                app.design.anim_group == "alle",
            )
            .clicked()
            {
                app.design.anim_group = "alle".into();
            }
            for (id, label, note) in &d.anim_groups {
                let n = d.anims.iter().filter(|p| st(p, "group") == *id).count();
                if theme::chip(ui, &app.tr(label), Some(n), app.design.anim_group == *id)
                    .on_hover_text(app.tr(note))
                    .clicked()
                {
                    app.design.anim_group = id.clone();
                }
            }
        });
        ui.add_space(8.0);
        let shown: Vec<&Value> = d
            .anims
            .iter()
            .filter(|p| app.design.anim_group == "alle" || st(p, "group") == app.design.anim_group)
            .collect();
        let gap = 12.0;
        let cols = ((ui.available_width() + gap) / (180.0 + gap))
            .floor()
            .max(1.0) as usize;
        let cw = (ui.available_width() - gap * (cols as f32 - 1.0)) / cols as f32;
        let mut clicked = None;
        for chunk in shown.chunks(cols) {
            // gleiche Höhe in einer Reihe
            let h = chunk
                .iter()
                .map(|p| anim_card_height(app, ui, p, cw, en))
                .fold(0.0, f32::max);
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for p in chunk {
                    let on = active == Some(st(p, "id").as_str());
                    if anim_card(app, ui, p, cw, h, on, en).clicked() {
                        clicked = Some((*p).clone());
                    }
                }
            });
            ui.add_space(gap - ui.spacing().item_spacing.y);
        }
    clicked
}

fn anim_texts(
    app: &App,
    ui: &egui::Ui,
    p: &Value,
    w: f32,
    en: bool,
) -> (std::sync::Arc<egui::Galley>, std::sync::Arc<egui::Galley>) {
    let tw = w - 28.0;
    let ng = ui
        .painter()
        .layout(anim_label(p, en), font(SEMIBOLD, 15.0), theme::TEXT, tw);
    let og = ui.painter().layout(
        app.tr(&st(p, "note")),
        egui::FontId::proportional(13.5),
        theme::SOFT,
        tw,
    );
    (ng, og)
}

fn anim_card_height(app: &App, ui: &egui::Ui, p: &Value, w: f32, en: bool) -> f32 {
    let (ng, og) = anim_texts(app, ui, p, w, en);
    12.0 + ng.size().y + 4.0 + og.size().y + 14.0
}

fn anim_card(
    app: &App,
    ui: &mut egui::Ui,
    p: &Value,
    w: f32,
    h: f32,
    on: bool,
    en: bool,
) -> egui::Response {
    let (ng, og) = anim_texts(app, ui, p, w, en);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), Sense::click());
    let hovered = resp.hovered();
    let (fill, stroke) = if on {
        (
            Color32::from_rgb(0x15, 0x24, 0x1D),
            Stroke::new(2.0, theme::GO),
        )
    } else {
        (
            theme::PANEL,
            Stroke::new(
                1.0,
                if hovered {
                    Color32::from_rgb(0x5A, 0x60, 0x67)
                } else {
                    theme::LINE_STRONG
                },
            ),
        )
    };
    ui.painter().rect(rect, 10.0, fill, stroke);
    let x = rect.left() + 14.0;
    let mut y = rect.top() + 12.0;
    let nh = ng.size().y;
    let nw = ng.size().x;
    ui.painter().galley(egui::pos2(x, y), ng, theme::TEXT);
    if on {
        Icon::Check.image(14.0, theme::GO).paint_at(
            ui,
            Rect::from_center_size(
                egui::pos2(x + nw + 12.0, y + nh / 2.0),
                egui::vec2(14.0, 14.0),
            ),
        );
    }
    y += nh + 4.0;
    ui.painter().galley(egui::pos2(x, y), og, theme::SOFT);
    let _ = (MEDIUM, BOLD);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn presets_loaded() {
        assert_eq!(data().house.len(), 59);
        assert_eq!(data().anims.len(), 22);
        assert!(data().sample_logo.starts_with("data:image/"));
    }
    #[test]
    fn stagger() {
        let steps = json!([{ "selector": "h1", "split": "words", "stagger": 100, "delay": 0, "duration": 500 }, { "selector": ".x", "delay": 100, "duration": 300 }]);
        assert_eq!(
            phase_total_for(&steps, &json!({ "name": "Max&nbsp;Muster Mann" })),
            700.0
        );
    }
}
