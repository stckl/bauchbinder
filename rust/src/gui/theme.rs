//! Farben, Maße und Bedienelemente – wie die frühere Oberfläche (shell.css, design-ui.css).

use super::assets::{self, font, Icon, BOLD, MEDIUM, SEMIBOLD};
use egui::{Color32, FontId, Rect, Response, Rounding, Sense, Stroke, Ui, Vec2, Visuals};

pub const BG: Color32 = Color32::from_rgb(0x0F, 0x11, 0x13);
pub const TOPBAR: Color32 = Color32::from_rgb(0x13, 0x15, 0x18);
pub const PANEL: Color32 = Color32::from_rgb(0x17, 0x19, 0x1C);
pub const HOVER: Color32 = Color32::from_rgb(0x1D, 0x20, 0x23);
pub const RAISED: Color32 = Color32::from_rgb(0x25, 0x28, 0x2C);
pub const RAISED_HOVER: Color32 = Color32::from_rgb(0x2E, 0x32, 0x37);
pub const LINE: Color32 = Color32::from_rgb(0x2A, 0x2D, 0x31);
pub const LINE_STRONG: Color32 = Color32::from_rgb(0x3A, 0x3E, 0x44);
pub const TEXT: Color32 = Color32::from_rgb(0xEC, 0xED, 0xEE);
pub const SOFT: Color32 = Color32::from_rgb(0xC1, 0xC6, 0xCB);
pub const MUTED: Color32 = Color32::from_rgb(0x9B, 0xA1, 0xA6);
pub const GO: Color32 = Color32::from_rgb(0x3D, 0xD6, 0x8C);
pub const GO_HOVER: Color32 = Color32::from_rgb(0x5C, 0xE3, 0xA2);
pub const GO_TEXT: Color32 = Color32::from_rgb(0x06, 0x15, 0x0E);
pub const LIVE: Color32 = Color32::from_rgb(0xCE, 0x2C, 0x31);
pub const LIVE_HOVER: Color32 = Color32::from_rgb(0xDC, 0x3B, 0x40);
pub const LIVE_BG: Color32 = Color32::from_rgb(0x3B, 0x12, 0x19);
pub const LIVE_ROW: Color32 = Color32::from_rgb(0x1F, 0x14, 0x16);
pub const LIVE_TEXT: Color32 = Color32::from_rgb(0xFF, 0x95, 0x92);
pub const WARN: Color32 = Color32::from_rgb(0xF5, 0xD4, 0x7A);
pub const WARN_BG: Color32 = Color32::from_rgb(0x2A, 0x24, 0x10);

pub fn apply(ctx: &egui::Context) {
    assets::install_fonts(ctx);
    egui_extras::install_image_loaders(ctx);
    let mut v = Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = PANEL;
    v.extreme_bg_color = BG;
    v.faint_bg_color = PANEL;
    v.override_text_color = Some(TEXT);
    v.window_stroke = Stroke::new(1.0, LINE_STRONG);
    v.window_rounding = Rounding::same(12.0);
    v.menu_rounding = Rounding::same(8.0);
    v.selection.bg_fill = Color32::from_rgb(0x1F, 0x5F, 0x46);
    v.selection.stroke = Stroke::new(1.0, GO);
    v.hyperlink_color = GO;
    v.text_cursor.stroke = Stroke::new(2.0, GO);
    for w in [
        &mut v.widgets.noninteractive,
        &mut v.widgets.inactive,
        &mut v.widgets.hovered,
        &mut v.widgets.active,
        &mut v.widgets.open,
    ] {
        w.rounding = Rounding::same(8.0);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, LINE);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, SOFT);
    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.bg_fill = BG;
    v.widgets.inactive.bg_stroke = Stroke::new(1.0, LINE_STRONG);
    v.widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.hovered.weak_bg_fill = HOVER;
    v.widgets.hovered.bg_fill = BG;
    v.widgets.hovered.bg_stroke = Stroke::new(1.0, Color32::from_rgb(0x4A, 0x4F, 0x56));
    v.widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    v.widgets.active.weak_bg_fill = RAISED;
    v.widgets.active.bg_fill = BG;
    v.widgets.active.bg_stroke = Stroke::new(1.0, GO);
    v.widgets.open.weak_bg_fill = RAISED;
    v.popup_shadow = egui::Shadow {
        offset: egui::vec2(0.0, 8.0),
        blur: 24.0,
        spread: 0.0,
        color: Color32::from_black_alpha(140),
    };
    ctx.set_visuals_of(egui::Theme::Dark, v);
    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut_of(egui::Theme::Dark, |s| {
        s.spacing.item_spacing = egui::vec2(10.0, 8.0);
        s.spacing.button_padding = egui::vec2(14.0, 8.0);
        s.spacing.interact_size.y = 32.0;
        s.spacing.text_edit_width = 240.0;
        s.text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(14.5));
        s.text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(14.5));
        s.text_styles
            .insert(egui::TextStyle::Small, FontId::proportional(12.0));
        s.text_styles
            .insert(egui::TextStyle::Monospace, FontId::monospace(14.0));
        s.text_styles
            .insert(egui::TextStyle::Heading, font(BOLD, 24.0));
        s.interaction.tooltip_delay = 0.4;
    });
}

// ------------------------------------------------------------------ Knöpfe

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Rahmen, durchsichtig
    Plain,
    /// gefüllt, etwas heller (Hauptaktion einer Seite)
    Raised,
    /// grün (Einblenden)
    Go,
    /// rot (Ausblenden, ON AIR)
    Live,
}

/// Knopf wie `.bb-btn` (44 px hoch); mit Symbol links
pub fn button(ui: &mut Ui, kind: Kind, icon: Option<Icon>, text: &str) -> Response {
    button_ex(ui, kind, icon, text, 44.0, 0.0, true)
}

pub fn button_ex(
    ui: &mut Ui,
    kind: Kind,
    icon: Option<Icon>,
    text: &str,
    height: f32,
    min_width: f32,
    enabled: bool,
) -> Response {
    let weight = match kind {
        Kind::Go | Kind::Live => BOLD,
        Kind::Raised => SEMIBOLD,
        Kind::Plain => MEDIUM,
    };
    let fg = match kind {
        Kind::Go => GO_TEXT,
        Kind::Live => Color32::WHITE,
        _ => TEXT,
    };
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_string(), font(weight, 14.5), Color32::PLACEHOLDER);
    let icon_w = if icon.is_some() {
        18.0 + if text.is_empty() { 0.0 } else { 8.0 }
    } else {
        0.0
    };
    let pad = if text.is_empty() { 13.0 } else { 14.0 };
    let w = (galley.size().x + icon_w + pad * 2.0)
        .max(min_width)
        .max(if text.is_empty() { height } else { 0.0 });
    let (rect, resp) = ui.allocate_exact_size(
        egui::vec2(w, height),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let hovered = resp.hovered() && enabled;
    let (mut fill, mut stroke) = match kind {
        Kind::Plain => (
            if hovered { HOVER } else { Color32::TRANSPARENT },
            LINE_STRONG,
        ),
        Kind::Raised => (if hovered { RAISED_HOVER } else { RAISED }, LINE_STRONG),
        Kind::Go => (if hovered { GO_HOVER } else { GO }, Color32::TRANSPARENT),
        Kind::Live => (
            if hovered { LIVE_HOVER } else { LIVE },
            Color32::TRANSPARENT,
        ),
    };
    // deaktiviert: grüne und rote Knöpfe nur mit farbigem Rand, ohne Füllung – sonst zu auffällig
    let mut fg = fg;
    if !enabled && matches!(kind, Kind::Go | Kind::Live) {
        let c = if kind == Kind::Go { GO } else { LIVE };
        fill = Color32::TRANSPARENT;
        stroke = c.gamma_multiply(0.55);
        fg = c;
    }
    let offset = if resp.is_pointer_button_down_on() && enabled {
        egui::vec2(0.0, 1.0)
    } else {
        Vec2::ZERO
    };
    let r = rect.translate(offset);
    let p = ui.painter();
    p.rect(r, 8.0, fill, Stroke::new(1.0, stroke));
    if hovered && kind == Kind::Go {
        p.rect_stroke(
            r.expand(3.0),
            10.0,
            Stroke::new(3.0, Color32::from_rgba_unmultiplied(61, 214, 140, 40)),
        );
    }
    let alpha = if enabled { 1.0 } else { 0.45 };
    let total = galley.size().x + icon_w;
    let mut x = r.center().x - total / 2.0;
    if let Some(i) = icon {
        let ir = Rect::from_center_size(egui::pos2(x + 9.0, r.center().y), egui::vec2(18.0, 18.0));
        let col = if kind == Kind::Plain && text.is_empty() && !hovered {
            MUTED
        } else {
            fg
        };
        i.image(18.0, col.gamma_multiply(alpha)).paint_at(ui, ir);
        x += icon_w;
    }
    ui.painter().galley(
        egui::pos2(x, r.center().y - galley.size().y / 2.0),
        galley,
        fg.gamma_multiply(alpha),
    );
    if enabled {
        resp.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        resp
    }
}

/// Symbol-Knopf (44 × 44)
pub fn icon_button(ui: &mut Ui, icon: Icon, tip: &str) -> Response {
    button_ex(ui, Kind::Plain, Some(icon), "", 44.0, 44.0, true).on_hover_text(tip)
}

/// kleiner Knopf (z. B. PANIC, Gruppe +)
pub fn small_button(ui: &mut Ui, icon: Option<Icon>, text: &str, armed: bool) -> Response {
    let galley =
        ui.painter()
            .layout_no_wrap(text.to_string(), font(BOLD, 12.0), Color32::PLACEHOLDER);
    let w = galley.size().x + if icon.is_some() { 20.0 } else { 0.0 } + 22.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 30.0), Sense::click());
    let hovered = resp.hovered();
    let (fill, stroke, fg, ic) = if hovered {
        (LIVE, LIVE, Color32::WHITE, Color32::WHITE)
    } else if armed {
        (
            Color32::TRANSPARENT,
            Color32::from_rgb(0x8A, 0x2A, 0x30),
            LIVE_TEXT,
            LIVE_TEXT,
        )
    } else {
        (Color32::TRANSPARENT, LINE_STRONG, SOFT, LIVE_TEXT)
    };
    let p = ui.painter();
    p.rect(rect, 8.0, fill, Stroke::new(1.0, stroke));
    let mut x = rect.left() + 11.0;
    if let Some(i) = icon {
        i.image(14.0, ic).paint_at(
            ui,
            Rect::from_center_size(egui::pos2(x + 7.0, rect.center().y), egui::vec2(14.0, 14.0)),
        );
        x += 20.0;
    }
    // Laufweite wie letter-spacing: 0.08em
    ui.painter().galley(
        egui::pos2(x, rect.center().y - galley.size().y / 2.0),
        galley,
        fg,
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

// ------------------------------------------------------------------ Anzeigen

/// Pille wie `.bb-pill` (OFF AIR / ON AIR / Countdown)
pub fn pill(ui: &mut Ui, text: &str, fill: Color32, fg: Color32, dot: Option<Color32>) {
    let galley = ui
        .painter()
        .layout_no_wrap(spaced(text), font(BOLD, 12.0), Color32::PLACEHOLDER);
    let w = galley.size().x + 24.0 + if dot.is_some() { 16.0 } else { 0.0 };
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, 28.0), Sense::hover());
    let p = ui.painter();
    p.rect_filled(rect, 14.0, fill);
    let mut x = rect.left() + 12.0;
    if let Some(d) = dot {
        p.circle_filled(egui::pos2(x + 4.0, rect.center().y), 4.0, d);
        x += 16.0;
    }
    p.galley(
        egui::pos2(x, rect.center().y - galley.size().y / 2.0),
        galley,
        fg,
    );
}

/// Großbuchstaben mit etwas Laufweite (letter-spacing ist in egui nicht vorhanden: schmales Leerzeichen)
pub fn spaced(s: &str) -> String {
    // egui kennt keine Laufweite; schmale Leerzeichen fehlen in Inter – Text bleibt, wie er ist
    s.to_string()
}

/// Seitentitel wie `.bb-h1` mit Hinweis daneben
pub fn h1(ui: &mut Ui, title: &str, hint: &str) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(title)
                .font(font(BOLD, 24.0))
                .color(TEXT),
        );
        if !hint.is_empty() {
            ui.add_space(2.0);
            ui.label(egui::RichText::new(hint).color(MUTED).size(15.0));
        }
    });
}

pub fn h2(ui: &mut Ui, text: &str) -> Response {
    ui.label(
        egui::RichText::new(text)
            .font(font(SEMIBOLD, 15.0))
            .color(TEXT),
    )
}

/// Farbe der internen Vorschau (Gestaltung, Animation, Bearbeiten) – nie mit dem Programm zu verwechseln
pub const SANDBOX: Color32 = Color32::from_rgb(0x4F, 0x9D, 0xFF);

/// Karte der internen Vorschau: blau getönt
pub fn sandbox_card() -> egui::Frame {
    card()
        .fill(Color32::from_rgb(0x14, 0x1A, 0x24))
        .stroke(Stroke::new(1.0, Color32::from_rgb(0x2A, 0x3F, 0x5E)))
}

/// Über das Vorschaubild der internen Vorschau: gestrichelter Rahmen in der eigenen Farbe
pub fn sandbox_mark(ui: &Ui, rect: egui::Rect) {
    let p = ui.painter_at(rect.expand(2.0));
    let r = rect.shrink(1.0);
    let corners = [
        r.left_top(),
        r.right_top(),
        r.right_bottom(),
        r.left_bottom(),
        r.left_top(),
    ];
    for w in corners.windows(2) {
        p.extend(egui::Shape::dashed_line(
            &[w[0], w[1]],
            Stroke::new(2.0, SANDBOX),
            8.0,
            6.0,
        ));
    }
}

/// Karte wie `.bb-card`
pub fn card() -> egui::Frame {
    egui::Frame::none()
        .fill(PANEL)
        .stroke(Stroke::new(1.0, LINE))
        .rounding(Rounding::same(12.0))
        .inner_margin(egui::Margin::same(16.0))
        .shadow(egui::Shadow {
            offset: egui::vec2(0.0, 8.0),
            blur: 24.0,
            spread: -18.0,
            color: Color32::from_black_alpha(200),
        })
}

/// Abschnitt wie `.bb-set` (Titel mit kleinem Zusatz, darunter der Inhalt)
pub fn set<R>(ui: &mut Ui, title: &str, small: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    egui::Frame::none()
        .fill(PANEL)
        .stroke(Stroke::new(1.0, LINE))
        .rounding(Rounding::same(12.0))
        .inner_margin(egui::Margin {
            left: 16.0,
            right: 16.0,
            top: 14.0,
            bottom: 16.0,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new(title)
                        .font(font(SEMIBOLD, 15.0))
                        .color(TEXT),
                );
                if !small.is_empty() {
                    ui.label(egui::RichText::new(small).size(13.0).color(MUTED));
                }
            });
            ui.add_space(6.0);
            add(ui)
        })
        .inner
}

/// Segment-Auswahl wie `.bb-seg`
pub fn seg<T: PartialEq + Clone>(ui: &mut Ui, value: &mut T, options: &[(T, String)]) -> bool {
    seg_sized(ui, value, options, 14.0, 32.0, 24.0)
}

/// Ganz kleine Umschalter (Ansicht der Vorschauen): 24 px hoch, wie [`tiny_icon_button`]
pub fn seg_tiny<T: PartialEq + Clone>(ui: &mut Ui, value: &mut T, options: &[(T, String)]) -> bool {
    seg_sized(ui, value, options, 11.0, 20.0, 10.0)
}

/// Symbolknopf in der Höhe von [`seg_tiny`]
pub fn tiny_icon_button(ui: &mut Ui, icon: Icon) -> Response {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(24.0, 24.0), Sense::click());
    let fill = if resp.hovered() { HOVER } else { BG };
    ui.painter()
        .rect(rect, 8.0, fill, Stroke::new(1.0, LINE_STRONG));
    let r = egui::Rect::from_center_size(rect.center(), egui::vec2(14.0, 14.0));
    icon.image(14.0, if resp.hovered() { TEXT } else { SOFT })
        .paint_at(ui, r);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn seg_sized<T: PartialEq + Clone>(
    ui: &mut Ui,
    value: &mut T,
    options: &[(T, String)],
    size: f32,
    h: f32,
    pad: f32,
) -> bool {
    let mut changed = false;
    egui::Frame::none()
        .fill(BG)
        .stroke(Stroke::new(1.0, LINE_STRONG))
        .rounding(8.0)
        .inner_margin(2.0)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.horizontal(|ui| {
                for (v, label) in options {
                    let on = *value == *v;
                    let galley = ui.painter().layout_no_wrap(
                        label.clone(),
                        font(if on { SEMIBOLD } else { MEDIUM }, size),
                        Color32::PLACEHOLDER,
                    );
                    let (rect, resp) = ui.allocate_exact_size(
                        egui::vec2((galley.size().x + pad).max(h + 4.0), h),
                        Sense::click(),
                    );
                    let (fill, fg) = if on {
                        (TEXT, BG)
                    } else if resp.hovered() {
                        (HOVER, TEXT)
                    } else {
                        (Color32::TRANSPARENT, SOFT)
                    };
                    ui.painter().rect_filled(rect, 6.0, fill);
                    ui.painter()
                        .galley(rect.center() - galley.size() / 2.0, galley, fg);
                    if resp
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .clicked()
                        && !on
                    {
                        *value = v.clone();
                        changed = true;
                    }
                }
            });
        });
    changed
}

/// Filter-Chip (Galerien): runder Knopf mit Anzahl
pub fn chip(ui: &mut Ui, label: &str, count: Option<usize>, on: bool) -> Response {
    let fg = if on { BG } else { TEXT };
    let galley = ui.painter().layout_no_wrap(
        label.to_string(),
        font(if on { SEMIBOLD } else { MEDIUM }, 14.5),
        Color32::PLACEHOLDER,
    );
    let cg = count.map(|n| {
        ui.painter().layout_no_wrap(
            n.to_string(),
            FontId::proportional(12.0),
            Color32::PLACEHOLDER,
        )
    });
    let w = galley.size().x + 28.0 + cg.as_ref().map_or(0.0, |g| g.size().x + 8.0);
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, 32.0), Sense::click());
    let fill = if on {
        TEXT
    } else if resp.hovered() {
        HOVER
    } else {
        Color32::TRANSPARENT
    };
    let p = ui.painter();
    p.rect(
        rect,
        16.0,
        fill,
        Stroke::new(1.0, if on { TEXT } else { LINE_STRONG }),
    );
    let x = rect.left() + 14.0;
    let gw = galley.size().x;
    p.galley(
        egui::pos2(x, rect.center().y - galley.size().y / 2.0),
        galley,
        fg,
    );
    if let Some(g) = cg {
        p.galley(
            egui::pos2(x + gw + 8.0, rect.center().y - g.size().y / 2.0 + 1.0),
            g,
            MUTED,
        );
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Schalter wie `.bb-switch` (44 × 26)
pub fn switch(ui: &mut Ui, on: &mut bool) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(egui::vec2(44.0, 26.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let t = ui.ctx().animate_bool_with_time(resp.id, *on, 0.12);
    let p = ui.painter();
    let fill = if *on { TEXT } else { BG };
    p.rect(
        rect,
        13.0,
        fill,
        Stroke::new(1.0, if *on { TEXT } else { LINE_STRONG }),
    );
    let x = rect.left() + 3.0 + 9.0 + t * 18.0;
    p.circle_filled(
        egui::pos2(x, rect.center().y),
        9.0,
        if *on { BG } else { MUTED },
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Eingabefeld im Stil `.bb-input` (Höhe 44)
pub fn text_input<'t>(text: &'t mut dyn egui::TextBuffer, hint: &str) -> egui::TextEdit<'t> {
    egui::TextEdit::singleline(text)
        .hint_text(egui::RichText::new(hint).color(Color32::from_rgb(0x6B, 0x71, 0x78)))
        .margin(egui::Margin::symmetric(12.0, 12.0))
        .font(FontId::proportional(14.5))
}

/// Logo von Bauchbinder (wie das App-Symbol), gezeichnet
pub fn logo(ui: &mut Ui, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    let p = ui.painter();
    let s = size / 1024.0;
    let at = |x: f32, y: f32, w: f32, h: f32| {
        Rect::from_min_size(
            rect.min + egui::vec2(x * s, y * s),
            egui::vec2(w * s, h * s),
        )
    };
    p.rect(
        at(40.0, 40.0, 944.0, 944.0),
        214.0 * s,
        Color32::from_rgb(0x23, 0x27, 0x2E),
        Stroke::new(24.0 * s, Color32::from_white_alpha(36)),
    );
    p.circle_filled(
        rect.min + egui::vec2(258.0 * s, 268.0 * s),
        58.0 * s,
        Color32::from_rgb(0xE5, 0x37, 0x3E),
    );
    p.rect_filled(at(176.0, 548.0, 44.0, 276.0), 22.0 * s, GO);
    p.rect_filled(at(262.0, 548.0, 586.0, 140.0), 30.0 * s, Color32::WHITE);
    p.rect_filled(
        at(262.0, 718.0, 404.0, 106.0),
        26.0 * s,
        Color32::from_rgb(0x8D, 0x97, 0xA5),
    );
}

/// Aufzählungspunkt mit fettem Anfang (Hilfetexte der Seiten Ausgabe und Info)
pub fn bullet(ui: &mut Ui, bold: &str, rest: &str) {
    ui.horizontal_top(|ui| {
        ui.add_space(6.0);
        ui.label(egui::RichText::new("•").color(SOFT));
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            if !bold.is_empty() {
                ui.label(egui::RichText::new(format!("{bold} ")).font(font(SEMIBOLD, 14.5)));
            }
            ui.label(egui::RichText::new(rest).color(SOFT));
        });
    });
}
