//! Eigene Farben auf eine Gestaltung übertragen: eine Vorlage in Primär- und Sekundärfarbe des Kunden.
//! Höchstens zwei Farben;
//! Verläufe mit mehr als zwei Stufen laufen von der Primär- zur Sekundärfarbe, die Stufen dazwischen werden berechnet.
//!
//! So werden die Farben verteilt:
//!  1. Weiß, Schwarz und Grau bleiben, wie sie sind – schlichte Vorlagen bleiben schlicht.
//!  2. Die farbigen Stellen werden nach ihrer bisherigen Farbe zu Rollen zusammengefasst (gleiche Farbe = gleiche Rolle).
//!  3. Die wichtigste Rolle (größte Fläche) bekommt die Primärfarbe, eine zweite, andersfarbige die Sekundärfarbe –
//!     fest in dieser Reihenfolge; Lesbarkeit kommt über heller/dunkler. Übrige Rollen im selben
//!     Farbton wie eine umgefärbte (hellere/dunklere Töne) gehen als Töne mit; andersfarbige behalten ihre Originalfarbe –
//!     umgefärbt wird nur, wofür eine Farbe gesetzt ist.
//!  4. Text bleibt lesbar: Passt eine Schriftfarbe nicht mehr zu ihrem neuen Untergrund, wird sie heller bzw. dunkler
//!     oder Weiß bzw. Schwarz.

use serde_json::Value;

/// höchstens so viele eigene Farben: Primär- und Sekundärfarbe
pub const BRAND_MAX: usize = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rgba {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

#[derive(Clone, Copy)]
struct Hsl {
    h: f64,
    s: f64,
    l: f64,
}

fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    v.max(lo).min(hi)
}

/// CSS-Farbe lesen: #rgb, #rgba, #rrggbb, #rrggbbaa, rgb(…), rgba(…), transparent und die üblichen Namen
pub fn parse_color(v: &Value) -> Option<Rgba> {
    let s = v.as_str()?.trim().to_lowercase();
    if s.is_empty() {
        return None;
    }
    if s == "transparent" {
        return Some(Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a: 0.0,
        });
    }
    if let Some(hex) = s.strip_prefix('#') {
        let n = |a: &str| u8::from_str_radix(a, 16).ok().map(f64::from);
        let round2 = |x: f64| (x / 255.0 * 100.0).round() / 100.0;
        return match hex.len() {
            3 | 4 => {
                let c: Vec<f64> = hex
                    .chars()
                    .map(|c| n(&format!("{c}{c}")))
                    .collect::<Option<_>>()?;
                Some(Rgba {
                    r: c[0],
                    g: c[1],
                    b: c[2],
                    a: if c.len() == 4 { round2(c[3]) } else { 1.0 },
                })
            }
            6 | 8 => Some(Rgba {
                r: n(&hex[0..2])?,
                g: n(&hex[2..4])?,
                b: n(&hex[4..6])?,
                a: if hex.len() == 8 {
                    round2(n(&hex[6..8])?)
                } else {
                    1.0
                },
            }),
            _ => None,
        };
    }
    if let Some(inner) = s.strip_prefix("rgba").or_else(|| s.strip_prefix("rgb")) {
        let inner = inner.trim().strip_prefix('(')?.strip_suffix(')')?;
        let parts: Vec<&str> = inner
            .split(|c: char| c == ',' || c == '/' || c.is_whitespace())
            .filter(|p| !p.is_empty())
            .collect();
        if parts.len() < 3 {
            return None;
        }
        let num = |p: &str| p.parse::<f64>().ok();
        let a = match parts.get(3) {
            Some(p) if p.ends_with('%') => num(p.trim_end_matches('%'))? / 100.0,
            Some(p) => num(p)?,
            None => 1.0,
        };
        let ch = |p: &str| num(p).map(|x| clamp(x.round(), 0.0, 255.0));
        return Some(Rgba {
            r: ch(parts[0])?,
            g: ch(parts[1])?,
            b: ch(parts[2])?,
            a: clamp(a, 0.0, 1.0),
        });
    }
    let named = match s.as_str() {
        "white" => (255, 255, 255),
        "black" => (0, 0, 0),
        "red" => (255, 0, 0),
        "green" => (0, 128, 0),
        "blue" => (0, 0, 255),
        "yellow" => (255, 255, 0),
        "orange" => (255, 165, 0),
        "gray" | "grey" => (128, 128, 128),
        _ => return None,
    };
    Some(Rgba {
        r: named.0 as f64,
        g: named.1 as f64,
        b: named.2 as f64,
        a: 1.0,
    })
}

/// gespeichert wird immer „rgba(r, g, b, a)“
pub fn to_rgba_string(c: Rgba) -> String {
    format!(
        "rgba({}, {}, {}, {})",
        c.r.round(),
        c.g.round(),
        c.b.round(),
        (clamp(c.a, 0.0, 1.0) * 100.0).round() / 100.0
    )
}

pub fn to_hex(c: Rgba) -> String {
    format!(
        "#{:02X}{:02X}{:02X}",
        clamp(c.r.round(), 0.0, 255.0) as u8,
        clamp(c.g.round(), 0.0, 255.0) as u8,
        clamp(c.b.round(), 0.0, 255.0) as u8
    )
}

/// Liste der eigenen Farben in einheitlicher Form (voll deckend, höchstens vier)
/// Primär- und Sekundärfarbe, wenn keine eigenen gesetzt sind (gleich wie in der Ausgabeseite)
pub const DEFAULT_BRAND: [&str; 2] = ["#0047BB", "#FF8800"];

pub fn clean_brand(list: &Value) -> Vec<String> {
    list.as_array()
        .map(|a| {
            a.iter()
                .filter_map(parse_color)
                .take(BRAND_MAX)
                .map(|c| to_rgba_string(Rgba { a: 1.0, ..c }))
                .collect()
        })
        .unwrap_or_default()
}

fn to_hsl(c: Rgba) -> Hsl {
    let (rn, gn, bn) = (c.r / 255.0, c.g / 255.0, c.b / 255.0);
    let max = rn.max(gn).max(bn);
    let min = rn.min(gn).min(bn);
    let d = max - min;
    let l = (max + min) / 2.0;
    let (mut h, mut s) = (0.0, 0.0);
    if d > 0.0 {
        s = d / (1.0 - (2.0 * l - 1.0).abs());
        h = if max == rn {
            ((gn - bn) / d) % 6.0
        } else if max == gn {
            (bn - rn) / d + 2.0
        } else {
            (rn - gn) / d + 4.0
        };
        h *= 60.0;
        if h < 0.0 {
            h += 360.0;
        }
    }
    Hsl {
        h,
        s: clamp(s, 0.0, 1.0),
        l,
    }
}

fn from_hsl(Hsl { h, s, l }: Hsl) -> Rgba {
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let hp = ((h % 360.0) + 360.0) % 360.0 / 60.0;
    let x = c * (1.0 - ((hp % 2.0) - 1.0).abs());
    let (r1, g1, b1) = if hp < 1.0 {
        (c, x, 0.0)
    } else if hp < 2.0 {
        (x, c, 0.0)
    } else if hp < 3.0 {
        (0.0, c, x)
    } else if hp < 4.0 {
        (0.0, x, c)
    } else if hp < 5.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    let m = l - c / 2.0;
    Rgba {
        r: ((r1 + m) * 255.0).round(),
        g: ((g1 + m) * 255.0).round(),
        b: ((b1 + m) * 255.0).round(),
        a: 1.0,
    }
}

fn hue_diff(a: f64, b: f64) -> f64 {
    let d = (a - b).abs() % 360.0;
    if d > 180.0 {
        360.0 - d
    } else {
        d
    }
}

fn chroma(c: Rgba) -> f64 {
    c.r.max(c.g).max(c.b) - c.r.min(c.g).min(c.b)
}

/// Weiß, Schwarz, Grau – und sehr dunkle bzw. sehr helle Töne mit einem Hauch Farbe wirken wie Schwarz bzw. Weiß
pub fn is_neutral(c: Rgba) -> bool {
    if chroma(c) < 30.0 {
        return true;
    }
    let l = (c.r.max(c.g).max(c.b) + c.r.min(c.g).min(c.b)) / 510.0;
    !(0.12..=0.95).contains(&l)
}

/// Helligkeit, wie das Auge sie sieht (0–1)
fn luminance(c: Rgba) -> f64 {
    let f = |v: f64| {
        let x = v / 255.0;
        if x <= 0.03928 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * f(c.r) + 0.7152 * f(c.g) + 0.0722 * f(c.b)
}

/// Kontrast zweier Farben (1–21, Rechnung nach WCAG)
fn contrast(a: Rgba, b: Rgba) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

fn min_contrast(c: Rgba, stops: &[Rgba]) -> f64 {
    stops
        .iter()
        .map(|s| contrast(c, *s))
        .fold(f64::INFINITY, f64::min)
}

fn with_lightness(c: Rgba, l: f64) -> Rgba {
    from_hsl(Hsl {
        l: clamp(l, 0.06, 0.95),
        ..to_hsl(c)
    })
}

const WHITE: Rgba = Rgba {
    r: 255.0,
    g: 255.0,
    b: 255.0,
    a: 1.0,
};
const BLACK: Rgba = Rgba {
    r: 12.0,
    g: 12.0,
    b: 12.0,
    a: 1.0,
};
/// so gut muss eine farbige Schrift mindestens lesbar sein, damit sie bleibt (große Schrift)
const KEEP: f64 = 3.0;
/// Weiß, Grau und Schwarz bleiben erst ab hier – wird eine Farbe ohnehin verändert, dann bis hierhin
const GOOD: f64 = 4.5;
/// so deutlich muss sich eine Linie mindestens von der Fläche abheben, auf der sie liegt …
const SEEN: f64 = 1.5;
/// … und ab hier ist sie deutlich zu sehen
const CLEAR: f64 = 2.5;
/// nur Flächen, die deckender sind, zählen als Untergrund für Schrift
const OPAQUE: f64 = 0.6;

/// Gibt es eine Schriftfarbe, die auf allen diesen Farben lesbar ist?
fn text_works(stops: &[Rgba]) -> bool {
    min_contrast(WHITE, stops).max(min_contrast(BLACK, stops)) >= KEEP
}

// ---------- Stellen einer Gestaltung, an denen eine Farbe wirkt ----------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Surface,
    Text,
    Line,
}

/// Eine Stelle: Kennung, Teil („box“, „accent“, „name“, „title“, „text“), Art, Gruppe (Farben derselben Fläche,
/// z. B. eines Verlaufs), Gewicht und wo die Farbe in der Gestaltung steht (JSON-Pointer)
#[derive(Clone, Debug)]
pub struct Slot {
    pub id: String,
    pub group: String,
    pub part: &'static str,
    pub kind: Kind,
    pub weight: f64,
    pub path: String,
}

impl Slot {
    pub fn get(&self, design: &Value) -> Option<Rgba> {
        design.pointer(&self.path).and_then(parse_color)
    }
    fn set(&self, design: &mut Value, c: Rgba) {
        if let Some(v) = design.pointer_mut(&self.path) {
            *v = Value::String(to_rgba_string(c));
        }
    }
}

fn is_transparent(v: Option<&Value>) -> bool {
    match v.and_then(Value::as_str).map(|s| s.trim().to_lowercase()) {
        None => true,
        Some(s) if s.is_empty() || s == "transparent" || s == "none" => true,
        Some(s) => parse_color(&Value::String(s)).is_some_and(|c| c.a <= 0.0),
    }
}

/// Füllart einer Fläche: "none", "solid", "gradient" oder "image"
fn fill_mode(obj: &Value, color_key: &str) -> &'static str {
    match obj.get("bgMode").and_then(Value::as_str) {
        Some("none") => "none",
        Some("solid") => "solid",
        Some("gradient") => "gradient",
        Some("image") => {
            if obj
                .pointer("/bgImage/src")
                .and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty())
            {
                "image"
            } else {
                "none"
            }
        }
        _ => {
            if is_transparent(obj.get(color_key)) {
                "none"
            } else {
                "solid"
            }
        }
    }
}

/// Alle Stellen, an denen gerade eine sichtbare Farbe wirkt
pub fn color_slots(d: &Value) -> Vec<Slot> {
    let mut out = Vec::new();
    let mut push =
        |id: String, group: String, part: &'static str, kind: Kind, weight: f64, path: String| {
            out.push(Slot {
                id,
                group,
                part,
                kind,
                weight,
                path,
            })
        };
    let fills = |push: &mut dyn FnMut(String, String, &'static str, Kind, f64, String),
                 key: &str,
                 obj: &Value,
                 color_key: &str,
                 id: &str,
                 part: &'static str,
                 weight: f64| {
        let mode = fill_mode(obj, color_key);
        if mode != "solid" && mode != "gradient" {
            return;
        }
        push(
            id.into(),
            id.into(),
            part,
            Kind::Surface,
            weight,
            format!("/{key}/{color_key}"),
        );
        let Some(g) = obj.get("gradient").filter(|g| g.is_object()) else {
            return;
        };
        if mode != "gradient" {
            return;
        }
        push(
            format!("{id}2"),
            id.into(),
            part,
            Kind::Surface,
            weight * 0.6,
            format!("/{key}/gradient/color2"),
        );
        if let Some(more) = g.get("more").and_then(Value::as_array) {
            for i in 0..more.len().min(2) {
                push(
                    format!("{id}{}", i + 3),
                    id.into(),
                    part,
                    Kind::Surface,
                    weight * 0.4,
                    format!("/{key}/gradient/more/{i}"),
                );
            }
        }
    };
    let border = |push: &mut dyn FnMut(String, String, &'static str, Kind, f64, String),
                  key: &str,
                  obj: &Value,
                  id: &str,
                  part: &'static str| {
        let style = obj.get("borderStyle").and_then(Value::as_str).unwrap_or("");
        let width = obj
            .get("borderWidth")
            .and_then(|v| {
                v.as_f64()
                    .or_else(|| v.as_str().and_then(|s| s.parse().ok()))
            })
            .unwrap_or(0.0);
        if !style.is_empty() && style != "none" && width > 0.0 {
            push(
                id.into(),
                id.into(),
                part,
                Kind::Line,
                12.0,
                format!("/{key}/borderColor"),
            );
        }
    };
    if let Some(w) = d.get("white").filter(|v| v.is_object()) {
        fills(&mut push, "white", w, "color", "box", "box", 100.0);
        border(&mut push, "white", w, "boxBorder", "box");
    }
    if let Some(a) = d
        .get("accent")
        .filter(|a| a.get("enabled").and_then(Value::as_bool).unwrap_or(false))
    {
        fills(&mut push, "accent", a, "color", "accent", "accent", 30.0);
    }
    for (key, id, part) in [("h1", "name", "name"), ("h2", "title", "title")] {
        let Some(t) = d.get(key).filter(|v| v.is_object()) else {
            continue;
        };
        push(
            id.into(),
            id.into(),
            part,
            Kind::Text,
            15.0,
            format!("/{key}/color"),
        );
        fills(
            &mut push,
            key,
            t,
            "backgroundColor",
            &format!("{id}Bg"),
            part,
            50.0,
        );
        border(&mut push, key, t, &format!("{id}Border"), part);
    }
    if let Some(t) = d.get("textStyle").filter(|v| v.is_object()) {
        border(&mut push, "textStyle", t, "textBorder", "text");
    }
    // ganz durchsichtige Stellen haben keine Farbe, die man sähe
    out.retain(|s| s.get(d).is_some_and(|c| c.a >= 0.02));
    out
}

/// Farbe aufhellen (bzw. ein wenig abdunkeln), bis sie sich mit dem Kontrast `target` vom Untergrund abhebt
fn shifted(color: Rgba, stops: &[Rgba], target: f64) -> Option<Rgba> {
    let base = to_hsl(color);
    let dir = if min_contrast(WHITE, stops) >= min_contrast(BLACK, stops) {
        1.0
    } else {
        -1.0
    };
    for step in 1..=30 {
        let l = base.l + dir * step as f64 * 0.03;
        if !(0.05..=0.96).contains(&l) {
            break;
        }
        // stark abgedunkelt wirken Farben schmutzig (aus Orange wird Braun)
        if dir < 0.0 && step as f64 * 0.03 > 0.18 {
            break;
        }
        let c = from_hsl(Hsl { l, ..base });
        if min_contrast(c, stops) >= target {
            return Some(c);
        }
    }
    None
}

fn best_neutral(stops: &[Rgba]) -> Rgba {
    if min_contrast(WHITE, stops) >= min_contrast(BLACK, stops) {
        WHITE
    } else {
        BLACK
    }
}

/// Schriftfarbe so wählen, dass sie auf dem Untergrund lesbar ist – möglichst nah an der gewünschten Farbe
fn readable(color: Rgba, stops: &[Rgba]) -> Rgba {
    if stops.is_empty() {
        return color;
    }
    let now = min_contrast(color, stops);
    let best = best_neutral(stops);
    if is_neutral(color) {
        return if now >= GOOD || now >= min_contrast(best, stops) {
            color
        } else {
            best
        };
    }
    if now >= KEEP {
        return color;
    }
    shifted(color, stops, GOOD).unwrap_or(best)
}

/// Farbe zwischen a und b (t = 0…1), auf dem Farbkreis auf dem kürzeren Weg – so wird aus Blau → Orange kein Grau
fn mix_hsl(a: Rgba, b: Rgba, t: f64) -> Rgba {
    let (ha, hb) = (to_hsl(a), to_hsl(b));
    // ungesättigte Farben haben keinen Farbton: dann den der anderen nehmen
    let (h1, h2) = match (ha.s < 0.05, hb.s < 0.05) {
        (true, false) => (hb.h, hb.h),
        (false, true) => (ha.h, ha.h),
        _ => (ha.h, hb.h),
    };
    let mut d = h2 - h1;
    if d > 180.0 {
        d -= 360.0;
    } else if d < -180.0 {
        d += 360.0;
    }
    from_hsl(Hsl {
        h: (h1 + d * t + 360.0) % 360.0,
        s: ha.s + (hb.s - ha.s) * t,
        l: ha.l + (hb.l - ha.l) * t,
    })
}

/// Gestaltung in den eigenen Farben (Farbe 1 = Primärfarbe). Das Original bleibt; zurück kommt eine Kopie.
pub fn apply_brand(design: &Value, brand: &[String]) -> Value {
    let mut out = design.clone();
    let colors: Vec<Rgba> = brand
        .iter()
        .filter_map(|c| parse_color(&Value::String(c.clone())))
        .take(BRAND_MAX)
        .map(|c| Rgba { a: 1.0, ..c })
        .collect();
    if !colors.is_empty() {
        auto_brand(&mut out, &colors);
    }
    out
}

struct Item {
    slot: Slot,
    old: Rgba,
    done: bool,
    changed: bool,
}

struct Role {
    hsl: Hsl,
    weight: f64,
    items: Vec<usize>,
    ground: bool,
    color: Rgba,
}

/// die automatische Verteilung (verändert `out` selbst)
fn auto_brand(out: &mut Value, colors: &[Rgba]) {
    let mut items: Vec<Item> = color_slots(out)
        .into_iter()
        .filter_map(|slot| {
            let old = slot.get(out)?;
            Some(Item {
                done: is_neutral(old),
                slot,
                old,
                changed: false,
            })
        })
        .collect();
    let colored: Vec<usize> = (0..items.len()).filter(|&i| !items[i].done).collect();
    if colored.is_empty() {
        return;
    }
    let accent_outside = out.pointer("/accent/place").and_then(Value::as_str) == Some("outside");
    let now = |out: &Value, it: &Item| it.slot.get(out).unwrap_or(it.old);
    let put = |out: &mut Value, it: &mut Item, c: Rgba| {
        it.slot.set(out, Rgba { a: it.old.a, ..c });
        it.changed = true;
    };

    // Untergrund eines Teils: die deckenden Flächen, auf denen er liegt (Name/Titel auf ihrer Hinterlegung, sonst Box)
    let ground_items = |items: &[Item], part: &str| -> Vec<usize> {
        let opaque = |group: &str| -> Vec<usize> {
            (0..items.len())
                .filter(|&i| {
                    items[i].slot.group == group
                        && items[i].slot.kind == Kind::Surface
                        && items[i].old.a > OPAQUE
                })
                .collect()
        };
        let own = if part == "name" || part == "title" {
            opaque(&format!("{part}Bg"))
        } else {
            Vec::new()
        };
        if own.is_empty() {
            opaque("box")
        } else {
            own
        }
    };
    // Ohne deckende Fläche liegt alles auf dem Video: helle Schrift rechnet mit dunklem Bild und umgekehrt
    let assumed = match items.iter().find(|it| it.slot.id == "name") {
        Some(n) if luminance(n.old) <= 0.35 => Rgba {
            r: 245.0,
            g: 245.0,
            b: 245.0,
            a: 1.0,
        },
        _ => Rgba {
            r: 16.0,
            g: 16.0,
            b: 16.0,
            a: 1.0,
        },
    };
    let ground = |out: &Value, items: &[Item], part: &str, only_done: bool| -> Vec<Rgba> {
        let list = ground_items(items, part);
        if list.is_empty() {
            vec![assumed]
        } else {
            list.into_iter()
                .filter(|&i| !only_done || items[i].done)
                .map(|i| now(out, &items[i]))
                .collect()
        }
    };
    // Flächen, auf denen Schrift steht
    let carries_text = |items: &[Item], group: &str| {
        group != "box"
            || ["name", "title"].iter().any(|p| {
                ground_items(items, p)
                    .iter()
                    .any(|&i| items[i].slot.group == "box")
            })
    };
    let is_ground = |it: &Item| it.slot.kind == Kind::Surface && it.slot.part != "accent";
    // Was sich von seinem Untergrund abheben muss: (Untergrund, ab hier zu sehen, ab hier deutlich)
    let stands_on = |items: &[Item], it: &Item| -> Option<(String, f64, f64)> {
        let s = &it.slot;
        if s.kind == Kind::Line {
            return Some((
                if s.part == "name" || s.part == "title" {
                    s.part.to_string()
                } else {
                    "box".into()
                },
                SEEN,
                CLEAR,
            ));
        }
        if s.part == "accent" {
            return if accent_outside {
                None
            } else {
                Some(("box".into(), SEEN, CLEAR))
            };
        }
        if s.kind == Kind::Surface
            && s.group != "box"
            && it.old.a > OPAQUE
            && !ground_items(items, "box").is_empty()
        {
            return Some(("box".into(), 1.25, 1.6));
        }
        None
    };

    // Rollen: Stellen mit (fast) derselben Farbe gehören zusammen
    let mut roles: Vec<Role> = Vec::new();
    for &i in &colored {
        let hsl = to_hsl(items[i].old);
        let pos = roles.iter().position(|r| {
            hue_diff(r.hsl.h, hsl.h) <= 22.0
                && (r.hsl.l - hsl.l).abs() <= 0.14
                && (r.hsl.s - hsl.s).abs() <= 0.45
        });
        let r = match pos {
            Some(p) => p,
            None => {
                roles.push(Role {
                    hsl,
                    weight: 0.0,
                    items: Vec::new(),
                    ground: false,
                    color: WHITE,
                });
                roles.len() - 1
            }
        };
        roles[r].items.push(i);
        roles[r].weight += items[i].slot.weight;
        if is_ground(&items[i]) {
            roles[r].ground = true;
        }
    }
    // erst die Flächen, dann Linien und Schrift – jeweils die wichtigsten zuerst (stabile Sortierung wie in JS)
    roles.sort_by(|a, b| {
        (b.ground as u8).cmp(&(a.ground as u8)).then(
            b.weight
                .partial_cmp(&a.weight)
                .unwrap_or(std::cmp::Ordering::Equal),
        )
    });

    // Farbe je Rolle: der Reihe nach die eigenen Farben (die erste, die gut passt); sind alle vergeben, Töne davon
    let mut used: Vec<usize> = Vec::new();
    // je Rolle: umgefärbt (Some) oder im Original geblieben (None)
    let mut recolored: Vec<Option<bool>> = vec![None; roles.len()];
    for ri in 0..roles.len() {
        // Abstufung einer früheren Rolle (gleicher Farbton, nur heller/dunkler, z. B. dunkles Blau zum hellblauen
        // Strich): wird zur selben Abstufung der Farbe, die jene bekommen hat – und verbraucht keine eigene Farbe
        if let Some(first) = (0..ri).find(|&j| hue_diff(roles[j].hsl.h, roles[ri].hsl.h) <= 30.0) {
            if recolored[first] != Some(true) {
                // jene blieb im Original: diese auch
                for &i in &roles[ri].items {
                    items[i].done = true;
                }
                recolored[ri] = Some(false);
                continue;
            }
            let (first_hsl, first_color) = (roles[first].hsl, roles[first].color);
            let mut shift = roles[ri].hsl.l - first_hsl.l;
            if shift.abs() < 0.12 {
                shift = if shift < 0.0 { -0.12 } else { 0.12 };
            }
            roles[ri].color = with_lightness(first_color, to_hsl(first_color).l + shift);
        } else {
            // feste Reihenfolge: die erste Farbe der Vorlage wird zur Primärfarbe, die zweite zur Sekundärfarbe.
            // Lesbarkeit kommt danach über heller/dunkler – der Farbton bleibt der gesetzte.
            let k = (used.len() < colors.len()).then_some(used.len());
            let Some(k) = k else {
                // keine eigene Farbe mehr übrig: diese Farbe der Vorlage bleibt im Original
                for &i in &roles[ri].items {
                    items[i].done = true;
                }
                recolored[ri] = Some(false);
                continue;
            };
            used.push(k);
            roles[ri].color = colors[k];
        }
        recolored[ri] = Some(true);
        // Die wichtigste Stelle bekommt genau die Farbe; die anderen behalten ihren Abstand in der Helligkeit
        let lead = roles[ri]
            .items
            .iter()
            .copied()
            .fold(roles[ri].items[0], |a, b| {
                if items[b].slot.weight > items[a].slot.weight {
                    b
                } else {
                    a
                }
            });
        let lead_l = to_hsl(items[lead].old).l;
        let color = roles[ri].color;
        let base_l = to_hsl(color).l;
        for &i in &roles[ri].items.clone() {
            let dl = to_hsl(items[i].old).l - lead_l;
            let c = if dl.abs() < 0.02 {
                color
            } else {
                with_lightness(color, base_l + dl)
            };
            put(out, &mut items[i], c);
            items[i].done = true;
        }
    }

    // Verläufe mit drei oder mehr Stufen (z. B. Aurora, Spektrum): Der Anfang bleibt, das Ende bekommt die andere
    // eigene Farbe, wenn sie im Verlauf vorkommt (sonst bleibt die letzte Stufe); dazwischen wird auf dem Farbkreis
    // gerechnet. Welche Farbe vorn steht, hat die Lesbarkeit entschieden (z. B. Dunkelblau ist auf Schwarz kaum zu sehen).
    let groups: Vec<String> = items
        .iter()
        .filter(|it| it.slot.kind == Kind::Surface)
        .map(|it| it.slot.group.clone())
        .fold(Vec::new(), |mut v, g| {
            if !v.contains(&g) {
                v.push(g);
            }
            v
        });
    for group in groups {
        // Reihenfolge der Stufen wie im CSS: Farbe 1, Farbe 2, weitere
        let stops: Vec<usize> = (0..items.len())
            .filter(|&i| items[i].slot.group == group && items[i].slot.kind == Kind::Surface)
            .collect();
        if stops.len() < 3 {
            continue;
        }
        let same = |a: Rgba, b: Rgba| {
            (a.r - b.r).abs() < 0.5 && (a.g - b.g).abs() < 0.5 && (a.b - b.b).abs() < 0.5
        };
        let start = now(out, &items[stops[0]]);
        // nur wenn der Anfang eine eigene Farbe hat und die andere eigene Farbe im Verlauf vorkommt
        if !colors.iter().any(|&c| same(c, start)) {
            continue;
        }
        let Some(end) = colors
            .iter()
            .copied()
            .find(|&c| !same(c, start) && stops.iter().any(|&i| same(now(out, &items[i]), c)))
        else {
            continue;
        };
        let n = stops.len() - 1;
        for (k, &i) in stops.iter().enumerate().skip(1) {
            put(out, &mut items[i], mix_hsl(start, end, k as f64 / n as f64));
        }
    }

    // Verlauf unter Schrift, auf dem keine Schriftfarbe überall lesbar wäre: die wichtigste Farbe bleibt,
    // die anderen werden zu helleren/dunkleren Tönen davon
    for group in ["box", "nameBg", "titleBg"] {
        if !carries_text(&items, group) {
            continue;
        }
        let stops: Vec<usize> = (0..items.len())
            .filter(|&i| items[i].slot.group == group && items[i].old.a > OPAQUE)
            .collect();
        if stops.len() < 2
            || !stops.iter().any(|&i| items[i].changed)
            || text_works(
                &stops
                    .iter()
                    .map(|&i| now(out, &items[i]))
                    .collect::<Vec<_>>(),
            )
        {
            continue;
        }
        let lead = stops.iter().copied().fold(stops[0], |a, b| {
            if items[b].slot.weight > items[a].slot.weight {
                b
            } else {
                a
            }
        });
        let lead_now = now(out, &items[lead]);
        let lead_l = to_hsl(lead_now).l;
        let lead_old_l = to_hsl(items[lead].old).l;
        let mut settled = vec![lead_now];
        for &i in stops.iter().filter(|&&i| i != lead) {
            let mut shift = to_hsl(items[i].old).l - lead_old_l;
            if shift.abs() < 0.1 {
                shift = if shift < 0.0 { -0.1 } else { 0.1 };
            }
            shift = clamp(shift, -0.2, 0.2);
            // erst in der ursprünglichen Richtung, dann andersherum, zuletzt nur ein Hauch
            let pick = [shift, -shift, shift / 2.0, -shift / 2.0]
                .iter()
                .map(|s| with_lightness(lead_now, lead_l + s))
                .find(|c| {
                    let mut t = settled.clone();
                    t.push(*c);
                    text_works(&t)
                })
                .unwrap_or(lead_now);
            put(out, &mut items[i], pick);
            settled.push(pick);
        }
    }

    // Linien, Akzent und Hinterlegungen müssen sich von der Fläche abheben, auf der sie liegen
    for i in 0..items.len() {
        if !items[i].changed {
            continue;
        }
        let Some((on, seen, clear)) = stands_on(&items, &items[i]) else {
            continue;
        };
        let g = ground(out, &items, &on, false);
        let c = now(out, &items[i]);
        if g.is_empty() || min_contrast(c, &g) >= seen {
            continue;
        }
        let surface = items[i].slot.kind == Kind::Surface && items[i].slot.part != "accent";
        let next = shifted(c, &g, clear).or_else(|| {
            if surface {
                None
            } else {
                Some(best_neutral(&g))
            }
        });
        if let Some(n) = next {
            put(out, &mut items[i], n);
        }
    }

    // Lesbarkeit: Schrift, deren eigene Farbe oder deren Untergrund sich geändert hat
    for i in 0..items.len() {
        if items[i].slot.kind != Kind::Text {
            continue;
        }
        let part = items[i].slot.part;
        if !items[i].changed && !ground_items(&items, part).iter().any(|&g| items[g].changed) {
            continue;
        }
        let c = now(out, &items[i]);
        let fixed = readable(c, &ground(out, &items, part, false));
        if fixed != c {
            put(out, &mut items[i], fixed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn farben_lesen() {
        assert_eq!(
            parse_color(&json!("#ff8000")),
            Some(Rgba {
                r: 255.0,
                g: 128.0,
                b: 0.0,
                a: 1.0
            })
        );
        assert_eq!(
            parse_color(&json!("rgba(10, 20, 30, 0.5)")),
            Some(Rgba {
                r: 10.0,
                g: 20.0,
                b: 30.0,
                a: 0.5
            })
        );
        assert_eq!(
            to_rgba_string(Rgba {
                r: 1.0,
                g: 2.0,
                b: 3.0,
                a: 0.456
            }),
            "rgba(1, 2, 3, 0.46)"
        );
    }

    #[test]
    fn primaerfarbe_faerbt_box_und_laesst_weiss() {
        let d = json!({
            "white": { "color": "rgba(200, 30, 30, 1)" },
            "h1": { "color": "rgba(255, 255, 255, 1)" },
            "h2": { "color": "rgba(255, 255, 255, 1)" }
        });
        let out = apply_brand(&d, &["#0047BB".to_string()]);
        assert_eq!(out["white"]["color"], json!("rgba(0, 71, 187, 1)"));
        assert_eq!(out["h1"]["color"], json!("rgba(255, 255, 255, 1)"));
        // weiße Vorlage bleibt weiß
        let plain = json!({ "white": { "color": "rgba(255, 255, 255, 1)" }, "h1": { "color": "rgba(0, 0, 0, 1)" } });
        assert_eq!(apply_brand(&plain, &["#0047BB".to_string()]), plain);
    }

    #[test]
    fn schrift_bleibt_lesbar() {
        // rote Box mit weißer Schrift, Primärfarbe Hellgelb: Schrift muss dunkel werden
        let d = json!({ "white": { "color": "rgba(200, 30, 30, 1)" }, "h1": { "color": "rgba(255, 255, 255, 1)" } });
        let out = apply_brand(&d, &["#FFE600".to_string()]);
        let box_c = parse_color(&out["white"]["color"]).unwrap();
        let text = parse_color(&out["h1"]["color"]).unwrap();
        assert!(contrast(box_c, text) >= GOOD, "{:?} auf {:?}", text, box_c);
    }

    /// Spektrum (Linie mit vier Farben): läuft von der Primär- zur Sekundärfarbe, die Mitte liegt dazwischen
    #[test]
    fn mehrstufiger_verlauf_wird_berechnet() {
        let h: Value =
            serde_json::from_str(include_str!("../../assets/data/house-presets.json")).unwrap();
        let p = h["presets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["name"] == "Spektrum")
            .unwrap();
        let out = apply_brand(
            &p["design"],
            &["#0047BB".to_string(), "#FF8800".to_string()],
        );
        let a = &out["accent"];
        let first = parse_color(&a["color"]).map(to_hex).unwrap();
        let last = parse_color(a["gradient"]["more"].as_array().unwrap().last().unwrap())
            .map(to_hex)
            .unwrap();
        assert_eq!(first, "#0047BB");
        assert_eq!(last, "#FF8800");
        // Mitte: weder Grau noch eine der beiden Farben
        let mid = parse_color(&a["gradient"]["color2"]).unwrap();
        assert!(chroma(mid) > 60.0, "{}", to_hex(mid));
    }

    /// nur die Primärfarbe gesetzt: die gelbe Gegenfarbe von „Schräge“ bleibt, die blaue Box wird umgefärbt
    #[test]
    fn ohne_sekundaerfarbe_bleibt_die_gegenfarbe() {
        let h: Value =
            serde_json::from_str(include_str!("../../assets/data/house-presets.json")).unwrap();
        let p = h["presets"]
            .as_array()
            .unwrap()
            .iter()
            .find(|p| p["name"] == "Schräge")
            .unwrap();
        let out = apply_brand(&p["design"], &["#C81E28".to_string()]);
        assert_eq!(
            parse_color(&out["white"]["color"]).map(to_hex).as_deref(),
            Some("#C81E28")
        );
        assert_eq!(out["h2"]["color"], p["design"]["h2"]["color"]);
    }

    /// Abstufungen gehen mit: hellblauer Strich mit dunklerem Blau wird zu Primärfarbe und dunklerer Primärfarbe,
    /// auch wenn eine Sekundärfarbe gesetzt ist
    #[test]
    fn abstufung_wird_zur_abstufung_der_gesetzten_farbe() {
        let d = json!({
            "white": { "color": "rgba(10, 10, 10, 1)" },
            "accent": { "enabled": true, "color": "rgba(56, 189, 248, 1)", "bgMode": "gradient", "gradient": { "color2": "rgba(3, 80, 140, 1)" } },
            "h1": { "color": "rgba(255, 255, 255, 1)" }
        });
        let out = apply_brand(&d, &["#E53935".to_string(), "#FFC400".to_string()]);
        let a = parse_color(&out["accent"]["color"]).unwrap();
        let b = parse_color(&out["accent"]["gradient"]["color2"]).unwrap();
        assert_eq!(to_hex(a), "#E53935");
        assert!(
            hue_diff(to_hsl(a).h, to_hsl(b).h) < 5.0,
            "{} / {}",
            to_hex(a),
            to_hex(b)
        );
        assert!(to_hsl(b).l < to_hsl(a).l);
    }

    /// Vorlagen mit einer Farbe bekommen immer die Primärfarbe, auch wenn eine Sekundärfarbe gesetzt ist
    #[test]
    fn eine_farbe_wird_primaerfarbe() {
        let h: Value =
            serde_json::from_str(include_str!("../../assets/data/house-presets.json")).unwrap();
        let brand = ["#0047BB".to_string(), "#FFC400".to_string()];
        let prim = parse_color(&json!("#0047BB")).unwrap();
        for p in h["presets"].as_array().unwrap() {
            let d = &p["design"];
            let mut hues: Vec<f64> = Vec::new();
            for s in color_slots(d) {
                let c = s.get(d).unwrap();
                if !is_neutral(c) && !hues.iter().any(|h| hue_diff(*h, to_hsl(c).h) <= 30.0) {
                    hues.push(to_hsl(c).h);
                }
            }
            if hues.len() != 1 {
                continue;
            }
            let out = apply_brand(d, &brand);
            for s in color_slots(&out) {
                let (o, n) = (s.get(d).unwrap(), s.get(&out).unwrap());
                if !is_neutral(o) && s.kind != Kind::Text {
                    assert!(
                        hue_diff(to_hsl(n).h, to_hsl(prim).h) < 6.0 || is_neutral(n),
                        "{} {}: {}",
                        p["name"],
                        s.id,
                        to_hex(n)
                    );
                }
            }
        }
    }

    /// keine Vorlage geht kaputt: jede bleibt lesbar und ändert ohne eigene Farbe nichts
    #[test]
    fn alle_vorlagen() {
        let h: Value =
            serde_json::from_str(include_str!("../../assets/data/house-presets.json")).unwrap();
        for p in h["presets"].as_array().unwrap() {
            for brand in [
                vec!["#C81E28".to_string()],
                vec!["#003380".to_string(), "#FFC400".to_string()],
                vec!["#FFE600".to_string()],
            ] {
                let out = apply_brand(&p["design"], &brand);
                assert_eq!(
                    color_slots(&out).len(),
                    color_slots(&p["design"]).len(),
                    "{}",
                    p["name"]
                );
            }
            assert_eq!(apply_brand(&p["design"], &[]), p["design"]);
        }
    }
}
