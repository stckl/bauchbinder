//! Vorschauen in der Oberfläche: die echte Ausgabeseite im eingebauten Renderer, als Bild in egui.
//!
//! - Live: die Ausgabeseite `/` – zeigt, was ON AIR ist.
//! - Vorschau: `/?preview=1` – zeigt nur, was die Oberfläche schickt (Beispiel-Bauchbinde, Animation testen),
//!   geht nie auf Sendung. Befehle wie bisher per postMessage (siehe setupPreviewCommands in playout-engine.js).
//! - Vorschaubilder der Hausvorlagen: eine Vorschau-Seite rendert sie nacheinander; sie werden auf der Platte
//!   zwischengespeichert.
//!
//! Die Seite meldet über `window.bbHost` (Seitentitel), wann sie bereit ist und wo die Box liegt („Nah dran“).

use crate::renderer::{self, Command, Renderer};
use egui::{Color32, ColorImage, Rect, TextureHandle, TextureOptions};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Hintergrund hinter der Vorschau (nur Ansicht, an den Ausgängen ändert sich nichts)
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Bg {
    #[default]
    Checker,
    Dark,
    Light,
    Video,
}

/// Ansicht eines Bildes in der Oberfläche; jedes merkt sich seine eigene
#[derive(Clone, Copy, PartialEq, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct View {
    pub zoom: bool,
    pub bg: Bg,
}

#[derive(Clone, Copy, Debug, Default)]
struct BoxRect {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    text_x: f32,
    text_w: f32,
}

fn parse_box(msg: &str) -> Option<BoxRect> {
    let v: Value = serde_json::from_str(msg.strip_prefix("box")?).ok()?;
    let r = v.get("bbPreviewBox")?;
    let n = |k: &str| r.get(k).and_then(Value::as_f64).unwrap_or(0.0) as f32;
    let b = BoxRect {
        x: n("x"),
        y: n("y"),
        w: n("w"),
        h: n("h"),
        text_x: n("textX"),
        text_w: n("textW"),
    };
    (b.w > 0.0 && b.h > 0.0).then_some(b)
}

/// Seite bereit machen: Rückkanal einrichten und melden, sobald sie Befehle annimmt
fn ready_js() -> String {
    format!(
        "{} (function(){{ var go=function(){{ window.bbHost('ready'); }}; if (document.readyState==='complete') go(); else window.addEventListener('load', go); }})();",
        renderer::MESSAGE_JS
    )
}

pub struct Preview {
    url: String,
    size: (u32, u32),
    renderer: Option<Renderer>,
    started: Option<Instant>,
    last_inject: Option<Instant>,
    ready: bool,
    /// Befehle, die warten, bis die Seite bereit ist
    queue: Vec<Value>,
    /// wird nach jedem Neuladen der Seite wieder geschickt (Beispiel-Logo, Beispiel-Bauchbinde)
    on_ready: Vec<Value>,
    texture: Option<TextureHandle>,
    last_seq: u64,
    boxr: Option<BoxRect>,
    pub failed: Option<String>,
    /// Editor: zuletzt in der Vorschau angeklicktes Objekt (Antwort auf „pick“; leer = keins)
    pub picked: Option<String>,
    /// wo das Bild zuletzt gezeichnet wurde (für Klicks in die Vorschau)
    img_rect: Option<Rect>,
}

impl Preview {
    pub fn new(url: String, size: (u32, u32)) -> Self {
        Preview {
            url,
            size,
            renderer: None,
            started: None,
            last_inject: None,
            ready: false,
            queue: Vec::new(),
            on_ready: Vec::new(),
            texture: None,
            last_seq: 0,
            boxr: None,
            failed: None,
            picked: None,
            img_rect: None,
        }
    }

    /// Seitenverhältnis (z. B. 16:9, 9:16): bei Änderung startet die Seite in der neuen Größe
    /// (etwa so viele Bildpunkte wie 1280×720, gerade Zahlen)
    pub fn set_aspect(&mut self, (aw, ah): (u32, u32)) {
        let r = aw.max(1) as f64 / ah.max(1) as f64;
        let h = (921_600.0 / r).sqrt();
        let even = |v: f64| ((v / 2.0).round() as u32 * 2).max(2);
        let size = (even(h * r), even(h));
        if size == self.size {
            return;
        }
        self.size = size;
        self.boxr = None;
        if let Some(r) = &self.renderer {
            r.send(Command::Resize(size.0, size.1));
        }
    }

    fn ensure(&mut self) {
        if self.renderer.is_some() || self.failed.is_some() {
            return;
        }
        let Some(bin) = renderer::cef_binary() else {
            self.failed = Some("Renderer nicht gefunden".into());
            return;
        };
        match Renderer::start(
            &bin,
            kuh_output::PageSource::Url(self.url.clone()),
            self.size.0,
            self.size.1,
        ) {
            Ok(r) => {
                self.renderer = Some(r);
                self.started = Some(Instant::now());
            }
            Err(e) => self.failed = Some(e.to_string()),
        }
    }

    /// Befehl an die Vorschau-Seite (wie postMessage der früheren Oberfläche)
    pub fn post(&mut self, msg: Value) {
        if self.ready {
            self.eval_post(&msg);
        } else {
            self.queue.push(msg);
        }
    }

    /// Befehl, der auch nach jedem Neuladen gilt (ersetzt einen früheren mit derselben Art)
    pub fn post_sticky(&mut self, msg: Value) {
        let kind = msg.get("bbPreview").cloned();
        self.on_ready
            .retain(|m| m.get("bbPreview") != kind.as_ref());
        self.on_ready.push(msg.clone());
        self.post(msg);
    }

    fn eval_post(&self, msg: &Value) {
        if let Some(r) = &self.renderer {
            r.send(Command::Eval(format!("window.postMessage({msg}, '*');")));
        }
    }

    /// Meldungen und neue Bilder abholen; einmal pro Bild der Oberfläche
    pub fn update(&mut self, ctx: &egui::Context) {
        self.ensure();
        let Some(r) = &self.renderer else { return };
        // Rückkanal einrichten, bis die Seite sich meldet (das Laden dauert unterschiedlich lange)
        if !self.ready
            && self
                .last_inject
                .is_none_or(|t| t.elapsed() > Duration::from_millis(400))
            && self
                .started
                .is_some_and(|t| t.elapsed() > Duration::from_millis(300))
        {
            r.send(Command::Eval(ready_js()));
            self.last_inject = Some(Instant::now());
        }
        while let Some(m) = r.next_message() {
            if m == "ready" {
                if !self.ready {
                    self.ready = true;
                    for msg in self
                        .on_ready
                        .clone()
                        .into_iter()
                        .chain(std::mem::take(&mut self.queue))
                    {
                        self.eval_post(&msg);
                    }
                }
            } else if let Some(b) = parse_box(&m) {
                self.boxr = Some(b);
            } else if let Some(p) = m.strip_prefix("pick") {
                let v: Value = serde_json::from_str(p).unwrap_or_default();
                self.picked = Some(v["id"].as_str().unwrap_or("").to_string());
            }
        }
        if let Some(f) = r.latest() {
            if f.seq != self.last_seq {
                self.last_seq = f.seq;
                let img = ColorImage::from_rgba_unmultiplied(
                    [f.width as usize, f.height as usize],
                    &f.rgba,
                );
                match &mut self.texture {
                    Some(t) => t.set(img, TextureOptions::LINEAR),
                    None => {
                        self.texture = Some(ctx.load_texture(
                            format!("preview-{}", self.url),
                            img,
                            TextureOptions::LINEAR,
                        ))
                    }
                }
            }
        }
        // solange die Vorschau zu sehen ist, neue Bilder zeitnah zeigen
        ctx.request_repaint_after(Duration::from_millis(20));
    }

    /// Vorschau zeichnen: im eingestellten Seitenverhältnis in der verfügbaren Breite, höchstens `max_h` hoch
    /// (dann schmaler, mittig)
    pub fn show_max(
        &mut self,
        ui: &mut egui::Ui,
        view: View,
        view_image: Option<&str>,
        max_h: f32,
    ) -> egui::Response {
        self.update(ui.ctx());
        let ratio = self.size.0 as f32 / self.size.1 as f32;
        let avail = ui.available_width();
        let w = avail.min((max_h.max(90.0) * ratio).floor());
        let (outer, resp) =
            ui.allocate_exact_size(egui::vec2(avail, (w / ratio).round()), egui::Sense::click());
        let rect = Rect::from_center_size(outer.center(), egui::vec2(w, outer.height()));
        let painter = ui.painter_at(rect);
        paint_bg(ui, &painter, rect, view.bg, view_image);
        let (fw, fh) = (self.size.0 as f32, self.size.1 as f32);
        let full = w / fw;
        let (scale, tx, ty) = match (view.zoom, self.boxr) {
            (true, Some(t)) => {
                let wide = t.w > fw * 0.7 && t.text_w > 0.0;
                let (fx, fwid) = if wide {
                    (t.text_x, t.text_w)
                } else {
                    (t.x, t.w)
                };
                let h = rect.height();
                // wie bisher: so groß wie möglich, höchstens 1,6-fach (bezogen auf 1920 px), nie kleiner als das ganze Bild
                let s = full.max(
                    ((w * 0.88) / fwid)
                        .min((h * if wide { 0.5 } else { 0.7 }) / t.h)
                        .min(1.6 * 1920.0 / fw),
                );
                (
                    s,
                    w / 2.0 - (fx + fwid / 2.0) * s,
                    h / 2.0 - (t.y + t.h / 2.0) * s,
                )
            }
            _ => (full, 0.0, 0.0),
        };
        if let Some(t) = &self.texture {
            let img_rect = Rect::from_min_size(
                rect.min + egui::vec2(tx, ty),
                egui::vec2(fw * scale, fh * scale),
            );
            self.img_rect = Some(img_rect);
            painter.image(
                t.id(),
                img_rect,
                Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        } else if let Some(e) = &self.failed {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                e,
                egui::FontId::proportional(13.0),
                Color32::from_gray(200),
            );
        }
        painter.rect_stroke(rect, 8.0, egui::Stroke::new(1.0, super::theme::LINE));
        // Fläche des Bildes (bei schmalen Formaten mittig in der vollen Breite)
        resp.with_new_rect(rect)
    }

    /// Editor: fragen, welches Objekt an dieser Stelle der Vorschau liegt (Antwort kommt in `picked`)
    pub fn pick_at(&mut self, pos: egui::Pos2) {
        let Some(r) = self.img_rect else { return };
        let (x, y) = (
            (pos.x - r.left()) / r.width(),
            (pos.y - r.top()) / r.height(),
        );
        if (0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y) {
            self.post(serde_json::json!({ "bbPreview": "pick", "x": x, "y": y }));
        }
    }
}

/// Hintergrund wie in der früheren Oberfläche (Karo, Schwarz, Hell, Bild)
pub fn paint_bg(
    ui: &egui::Ui,
    painter: &egui::Painter,
    rect: Rect,
    bg: Bg,
    view_image: Option<&str>,
) {
    match bg {
        Bg::Dark => {
            painter.rect_filled(rect, 8.0, Color32::BLACK);
        }
        Bg::Light => {
            painter.rect_filled(rect, 8.0, Color32::from_rgb(0xD9, 0xDC, 0xE0));
        }
        Bg::Checker => {
            painter.rect_filled(rect, 8.0, Color32::from_rgb(0x2A, 0x2D, 0x31));
            let s = 24.0 * 0.5;
            let (cols, rows) = (
                (rect.width() / s).ceil() as i32,
                (rect.height() / s).ceil() as i32,
            );
            for y in 0..rows {
                for x in 0..cols {
                    if (x + y) % 2 == 0 {
                        let r = Rect::from_min_size(
                            rect.min + egui::vec2(x as f32 * s, y as f32 * s),
                            egui::vec2(s, s),
                        )
                        .intersect(rect);
                        painter.rect_filled(r, 0.0, Color32::from_rgb(0x3A, 0x3E, 0x44));
                    }
                }
            }
        }
        Bg::Video => {
            // eigenes Bild (Szenenbild) oder ein ruhiger Verlauf
            let shown = view_image
                .and_then(super::assets::data_url_image)
                .map(|img| {
                    let src = img
                        .load_for_size(ui.ctx(), rect.size())
                        .ok()
                        .and_then(|p| p.size());
                    if let Some(sz) = src {
                        // wie background-size: cover
                        let s = (rect.width() / sz.x).max(rect.height() / sz.y);
                        let r = Rect::from_center_size(rect.center(), sz * s);
                        img.paint_at(ui, r);
                        true
                    } else {
                        false
                    }
                });
            if shown != Some(true) {
                let mut mesh = egui::Mesh::default();
                let (a, b, c) = (
                    Color32::from_rgb(0x5B, 0x67, 0x75),
                    Color32::from_rgb(0x34, 0x3D, 0x48),
                    Color32::from_rgb(0x1E, 0x24, 0x2B),
                );
                mesh.colored_vertex(rect.left_top(), a);
                mesh.colored_vertex(rect.right_top(), b);
                mesh.colored_vertex(rect.right_bottom(), c);
                mesh.colored_vertex(rect.left_bottom(), b);
                mesh.add_triangle(0, 1, 2);
                mesh.add_triangle(0, 2, 3);
                painter.add(mesh);
            }
        }
    }
}

// ------------------------------------------------------------------ Vorschaubilder

/// Vorschaubilder der Hausvorlagen: mehrere Renderer arbeiten parallel, fertige Bilder liegen auf der Platte
/// (beim nächsten Start sofort da). Angefordert wird nur, was gerade zu sehen ist; das zuerst Angeforderte zuerst.
pub struct Thumbs {
    workers: Vec<Worker>,
    url: String,
    dir: PathBuf,
    jobs: std::collections::VecDeque<(String, Value, Value)>,
    pub images: HashMap<String, TextureHandle>,
    missing: HashMap<String, (Value, Value)>,
}

struct Worker {
    preview: Preview,
    current: Option<Job>,
}

struct Job {
    key: String,
    file: PathBuf,
    sent: Instant,
    seq_before: u64,
    boxr: Option<(BoxRect, Instant)>,
}

const THUMB_SIZE: (u32, u32) = (960, 540);
/// so viele Renderer gleichzeitig
const THUMB_WORKERS: usize = 3;

impl Thumbs {
    pub fn new(url: String, dir: PathBuf) -> Self {
        Thumbs {
            workers: Vec::new(),
            url,
            dir,
            jobs: Default::default(),
            images: HashMap::new(),
            missing: HashMap::new(),
        }
    }

    /// Vorschaubild anfordern; `id` ist der Name in der Galerie
    pub fn want(
        &mut self,
        ctx: &egui::Context,
        id: &str,
        design: &Value,
        item: &Value,
    ) -> Option<&TextureHandle> {
        let key = thumb_key(id, design, item);
        if !self.images.contains_key(&key) && !self.missing.contains_key(&key) {
            let file = self.dir.join(format!("{key}.png"));
            // mitgelieferte Bilder (Hausvorlagen mit Beispieltext), sonst auf der Platte zwischengespeicherte
            let bundled = bundled::THUMBS
                .iter()
                .find(|(k, _)| *k == key)
                .map(|(_, b)| image::load_from_memory(b));
            match bundled.unwrap_or_else(|| image::open(&file)) {
                Ok(img) => {
                    let rgba = img.to_rgba8();
                    let ci = ColorImage::from_rgba_unmultiplied(
                        [rgba.width() as usize, rgba.height() as usize],
                        rgba.as_raw(),
                    );
                    self.images.insert(
                        key.clone(),
                        ctx.load_texture(&key, ci, TextureOptions::LINEAR),
                    );
                }
                Err(_) => {
                    self.missing
                        .insert(key.clone(), (design.clone(), item.clone()));
                    self.jobs
                        .push_back((key.clone(), design.clone(), item.clone()));
                }
            }
        }
        self.images.get(&key)
    }

    pub fn update(&mut self, ctx: &egui::Context) {
        let busy = self.workers.iter().any(|w| w.current.is_some());
        if self.jobs.is_empty() && !busy {
            return;
        }
        // Renderer erst starten, wenn es Arbeit gibt
        while self.workers.len() < THUMB_WORKERS.min(self.jobs.len() + self.workers.len()) {
            self.workers.push(Worker {
                preview: Preview::new(self.url.clone(), THUMB_SIZE),
                current: None,
            });
        }
        for w in &mut self.workers {
            let p = &mut w.preview;
            p.update(ctx);
            if !p.ready {
                continue;
            }
            if w.current.is_none() {
                let Some((key, design, item)) = self.jobs.pop_front() else {
                    continue;
                };
                p.boxr = None;
                p.post(json!({ "bbPreview": "cancel" }));
                p.post(json!({ "bbPreview": "design", "design": design }));
                p.post(json!({ "bbPreview": "set", "item": item }));
                let file = self.dir.join(format!("{key}.png"));
                w.current = Some(Job {
                    key,
                    file,
                    sent: Instant::now(),
                    seq_before: p.last_seq,
                    boxr: None,
                });
                continue;
            }
            let job = w.current.as_mut().expect("Auftrag");
            if let Some(b) = p.boxr.take() {
                job.boxr = Some((b, Instant::now()));
            }
            let timed_out = job.sent.elapsed() > Duration::from_millis(2000);
            // kurz warten, bis Schriften und Bilder stehen und ein neues Bild gerendert ist
            let ready = job
                .boxr
                .is_some_and(|(_, t)| t.elapsed() > Duration::from_millis(120))
                && p.last_seq > job.seq_before;
            if !(ready || timed_out) {
                continue;
            }
            let job = w.current.take().expect("Auftrag");
            self.missing.remove(&job.key);
            let frame = p.renderer.as_ref().and_then(|r| r.latest());
            let (Some(f), Some((b, _))) = (frame, job.boxr) else {
                continue;
            };
            if let Some(img) = crop_thumb(&f.rgba, f.width, f.height, b) {
                let ci = ColorImage::from_rgba_unmultiplied(
                    [img.width() as usize, img.height() as usize],
                    img.as_raw(),
                );
                self.images.insert(
                    job.key.clone(),
                    ctx.load_texture(&job.key, ci, TextureOptions::LINEAR),
                );
                // auf die Platte im Hintergrund (PNG kodieren dauert)
                let dir = self.dir.clone();
                std::thread::spawn(move || {
                    let _ = std::fs::create_dir_all(&dir);
                    let _ = img.save(&job.file);
                });
            }
            ctx.request_repaint();
        }
        // fertig: Renderer wieder beenden (Speicher)
        if self.jobs.is_empty() && self.workers.iter().all(|w| w.current.is_none()) {
            self.workers.clear();
        }
    }

    /// Aufträge für Bilder, die nicht mehr zu sehen sind, verwerfen (z. B. andere Gruppe gewählt)
    pub fn clear_queue(&mut self) {
        for (k, _, _) in self.jobs.drain(..) {
            self.missing.remove(&k);
        }
    }
}

mod bundled {
    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/thumbs/index.rs"
    ));
}

/// Stand der Vorschaubilder: erhöhen, wenn sich die Ausgabeseite so ändert, dass alle Bilder neu müssen
const THUMB_REV: u32 = 1;

/// Schlüssel eines Vorschaubilds: Name und eine stabile Prüfsumme über Gestaltung und Beispiel
pub fn thumb_key(id: &str, design: &Value, item: &Value) -> String {
    format!("{id}-{:016x}", hash_of(&json!([design, item, THUMB_REV])))
}

/// FNV-1a: über Programmversionen hinweg gleich (die mitgelieferten Bilder hängen daran)
fn hash_of(v: &Value) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in v.to_string().bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// Ausschnitt um die Box, mit etwas Rand, im Seitenverhältnis 16:7
fn crop_thumb(rgba: &[u8], w: u32, h: u32, b: BoxRect) -> Option<image::RgbaImage> {
    let img = image::RgbaImage::from_raw(w, h, rgba.to_vec())?;
    let pad = (b.h * 0.35).max(12.0);
    let (mut x0, mut y0, mut x1, mut y1) = (b.x - pad, b.y - pad, b.x + b.w + pad, b.y + b.h + pad);
    // auf 16:7 erweitern
    let target = 16.0 / 7.0;
    let (cw, ch) = (x1 - x0, y1 - y0);
    if cw / ch < target {
        let add = (ch * target - cw) / 2.0;
        x0 -= add;
        x1 += add;
    } else {
        let add = (cw / target - ch) / 2.0;
        y0 -= add;
        y1 += add;
    }
    let clamp = |v: f32, max: u32| v.max(0.0).min(max as f32) as u32;
    let (x0, y0, x1, y1) = (clamp(x0, w), clamp(y0, h), clamp(x1, w), clamp(y1, h));
    if x1 <= x0 + 4 || y1 <= y0 + 4 {
        return None;
    }
    let crop = image::imageops::crop_imm(&img, x0, y0, x1 - x0, y1 - y0).to_image();
    Some(image::imageops::resize(
        &crop,
        480,
        (480.0 * crop.height() as f32 / crop.width() as f32) as u32,
        image::imageops::FilterType::Triangle,
    ))
}
