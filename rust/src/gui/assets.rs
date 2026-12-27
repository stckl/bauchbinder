//! Schriften, Symbole, Übersetzung und Bilder der Oberfläche – dieselben wie in der früheren Oberfläche.

use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId};
use std::collections::HashMap;
use std::sync::{Arc, LazyLock};

// ------------------------------------------------------------------ Schriften

pub const MEDIUM: &str = "inter-medium";
pub const SEMIBOLD: &str = "inter-semibold";
pub const BOLD: &str = "inter-bold";

/// Inter (Text) und IBM Plex Mono (Adressen, Zahlen) wie bisher
pub fn install_fonts(ctx: &egui::Context) {
    let mut f = FontDefinitions::default();
    let add = |f: &mut FontDefinitions, name: &str, bytes: &'static [u8]| {
        f.font_data
            .insert(name.to_string(), Arc::new(FontData::from_static(bytes)));
    };
    add(
        &mut f,
        "inter",
        include_bytes!("../../assets/fonts/Inter-Regular.ttf"),
    );
    add(
        &mut f,
        MEDIUM,
        include_bytes!("../../assets/fonts/Inter-Medium.ttf"),
    );
    add(
        &mut f,
        SEMIBOLD,
        include_bytes!("../../assets/fonts/Inter-SemiBold.ttf"),
    );
    add(
        &mut f,
        BOLD,
        include_bytes!("../../assets/fonts/Inter-Bold.ttf"),
    );
    add(
        &mut f,
        "plex",
        include_bytes!("../../assets/fonts/IBMPlexMono-400.ttf"),
    );
    // Ersatz für Zeichen, die Inter nicht hat (egui-Standardschriften mit Symbolen)
    let fallback: Vec<String> = f
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    f.families.insert(
        FontFamily::Proportional,
        [vec!["inter".to_string()], fallback.clone()].concat(),
    );
    for name in [MEDIUM, SEMIBOLD, BOLD] {
        f.families.insert(
            FontFamily::Name(name.into()),
            [vec![name.to_string()], fallback.clone()].concat(),
        );
    }
    let mono_fb: Vec<String> = f
        .families
        .get(&FontFamily::Monospace)
        .cloned()
        .unwrap_or_default();
    f.families.insert(
        FontFamily::Monospace,
        [vec!["plex".to_string()], mono_fb].concat(),
    );
    ctx.set_fonts(f);
}

pub fn font(weight: &str, size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(weight.into()))
}

// ------------------------------------------------------------------ Symbole

/// Linien-Symbole (24×24) aus der früheren Oberfläche
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Icon {
    Items,
    Design,
    Animation,
    Output,
    Info,
    Project,
    Settings,
    Bolt,
    EyeOff,
    Eye,
    Plus,
    Search,
    Pencil,
    Sort,
    Trash,
    Close,
    ChevronDown,
    ChevronRight,
    ChevronUp,
    Image,
    Copy,
    Play,
    Grip,
    Timer,
    Upload,
    Check,
}

impl Icon {
    fn svg(self) -> (&'static str, &'static str) {
        // (Inhalt, Strichstärke)
        match self {
            Icon::Items => (r#"<path d="M4 6h16M4 12h16M4 18h10"/>"#, "1.8"),
            Icon::Design => (
                r#"<path d="M4 7h10M18 7h2M4 17h4M12 17h8"/><circle cx="16" cy="7" r="2"/><circle cx="10" cy="17" r="2"/>"#,
                "1.8",
            ),
            Icon::Animation => (r#"<path d="M3 12h4l3-7 4 14 3-7h4"/>"#, "1.8"),
            Icon::Output => (
                r#"<rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8M12 16v4"/>"#,
                "1.8",
            ),
            Icon::Info => (
                r#"<circle cx="12" cy="12" r="9"/><path d="M12 11v5M12 8h.01"/>"#,
                "1.8",
            ),
            Icon::Project => (
                r#"<path d="M4 7a2 2 0 012-2h4l2 2h6a2 2 0 012 2v8a2 2 0 01-2 2H6a2 2 0 01-2-2z"/>"#,
                "1.8",
            ),
            Icon::Settings => (
                r#"<circle cx="12" cy="12" r="3"/><path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M5.3 18.7l2.1-2.1M16.6 7.4l2.1-2.1"/>"#,
                "1.8",
            ),
            Icon::Bolt => (r#"<path d="M13 2 4 14h7l-1 8 9-12h-7l1-8z"/>"#, "2.2"),
            Icon::EyeOff => (
                r#"<path d="M3 3l18 18M10.6 6.2A9.7 9.7 0 0112 6c5 0 9 6 9 6a15 15 0 01-3 3.4M6.5 7.6A15 15 0 003 12s4 6 9 6a9 9 0 003.5-.7"/>"#,
                "2",
            ),
            Icon::Eye => (
                r#"<path d="M2.5 12S6 5.5 12 5.5 21.5 12 21.5 12 18 18.5 12 18.5 2.5 12 2.5 12z"/><circle cx="12" cy="12" r="2.8"/>"#,
                "1.8",
            ),
            Icon::Plus => (r#"<path d="M12 5v14M5 12h14"/>"#, "2"),
            Icon::Search => (
                r#"<circle cx="11" cy="11" r="6.5"/><path d="m16 16 4.5 4.5"/>"#,
                "2",
            ),
            Icon::Pencil => (r#"<path d="M4 20h4L19 9l-4-4L4 16v4z"/>"#, "1.8"),
            Icon::Sort => (
                r#"<path d="M7 4v16M3.5 16.5 7 20l3.5-3.5"/><path d="M13 6h8M13 11h6M13 16h4"/>"#,
                "1.8",
            ),
            Icon::Trash => (r#"<path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13"/>"#, "1.8"),
            Icon::Close => (r#"<path d="M6 6l12 12M18 6L6 18"/>"#, "1.8"),
            Icon::ChevronDown => (r#"<path d="m6 9 6 6 6-6"/>"#, "2.2"),
            Icon::ChevronRight => (r#"<path d="m9 6 6 6-6 6"/>"#, "2.2"),
            Icon::ChevronUp => (r#"<path d="m6 15 6-6 6 6"/>"#, "2.2"),
            Icon::Image => (
                r#"<rect x="3" y="5" width="18" height="14" rx="2"/><circle cx="9" cy="10" r="1.6"/><path d="m21 16-5-5L5 19"/>"#,
                "1.8",
            ),
            Icon::Copy => (
                r#"<rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15V6a2 2 0 012-2h9"/>"#,
                "1.8",
            ),
            Icon::Play => (r#"<path d="M7 4.5v15L19.5 12z" fill="white"/>"#, "1.5"),
            Icon::Timer => (
                r#"<circle cx="12" cy="13" r="8"/><path d="M12 9v4l2.5 2.5M9 2h6"/>"#,
                "2.2",
            ),
            Icon::Upload => (
                r#"<path d="M12 4v11M7.5 10.5 12 15l4.5-4.5M5 19h14"/>"#,
                "2",
            ),
            Icon::Check => (r#"<path d="m5 12.5 4.5 4.5L19 7.5"/>"#, "2.6"),
            Icon::Grip => (
                r#"<circle cx="9" cy="6" r="1.2"/><circle cx="15" cy="6" r="1.2"/><circle cx="9" cy="12" r="1.2"/><circle cx="15" cy="12" r="1.2"/><circle cx="9" cy="18" r="1.2"/><circle cx="15" cy="18" r="1.2"/>"#,
                "1.6",
            ),
        }
    }

    /// SVG in Weiß (wird beim Zeichnen eingefärbt), doppelt so groß gerastert für scharfe Kanten
    fn bytes(self) -> &'static [u8] {
        static CACHE: LazyLock<std::sync::Mutex<HashMap<Icon, &'static [u8]>>> =
            LazyLock::new(Default::default);
        let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
        c.entry(self)
            .or_insert_with(|| {
                let (inner, w) = self.svg();
                let s = format!(
                    r#"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 24 24" fill="none" stroke="white" stroke-width="{w}" stroke-linecap="round" stroke-linejoin="round">{inner}</svg>"#
                );
                Box::leak(s.into_bytes().into_boxed_slice())
            })
    }

    pub fn image(self, size: f32, color: Color32) -> egui::Image<'static> {
        egui::Image::from_bytes(format!("bytes://icon-{self:?}.svg"), self.bytes())
            .fit_to_exact_size(egui::vec2(size, size))
            .tint(color)
    }
}

// ------------------------------------------------------------------ Übersetzung

/// Englische Texte: Schlüssel = deutscher Text (dasselbe Wörterbuch wie die frühere Oberfläche, assets/data/i18n-en.json)
static EN: LazyLock<HashMap<String, String>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../assets/data/i18n-en.json")).unwrap_or_default()
});

/// Text in der Sprache der Oberfläche; fehlt die Übersetzung, bleibt er deutsch
pub fn tr(en: bool, de: &str) -> String {
    if en {
        if let Some(t) = EN.get(de) {
            return t.clone();
        }
    }
    de.to_string()
}

// ------------------------------------------------------------------ Bilder

/// Bytes eines Bildes aus einer data-URL (base64 oder URL-kodiert)
pub fn data_url_bytes(url: &str) -> Option<Vec<u8>> {
    use base64::Engine;
    let rest = url.strip_prefix("data:")?;
    let (meta, data) = rest.split_once(',')?;
    if meta.ends_with(";base64") {
        base64::engine::general_purpose::STANDARD
            .decode(data.trim())
            .ok()
    } else {
        Some(percent_decode(data))
    }
}

fn percent_decode(s: &str) -> Vec<u8> {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(b[i]);
        i += 1;
    }
    out
}

/// Bilddatei als data-URL (so stehen Logo und Bilder in Projekt und Stand)
pub fn file_to_data_url(path: &std::path::Path) -> Result<String, String> {
    use base64::Engine;
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    let mime = match ext.as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "bmp" => "image/bmp",
        _ => {
            return Err("Das Bildformat wird nicht unterstützt (PNG, JPG, GIF, WebP, SVG).".into())
        }
    };
    Ok(format!(
        "data:{mime};base64,{}",
        base64::engine::general_purpose::STANDARD.encode(bytes)
    ))
}

/// Bild aus einer data-URL für egui (wird nach Inhalt zwischengespeichert)
pub fn data_url_image(url: &str) -> Option<egui::Image<'static>> {
    let bytes = data_url_bytes(url)?;
    let ext = if url.starts_with("data:image/svg") {
        "svg"
    } else {
        "img"
    };
    let mut h = std::collections::hash_map::DefaultHasher::new();
    std::hash::Hash::hash(&bytes, &mut h);
    let key = std::hash::Hasher::finish(&h);
    Some(egui::Image::from_bytes(
        format!("bytes://data-{key:x}.{ext}"),
        bytes,
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn data_urls() {
        assert_eq!(
            super::data_url_bytes("data:image/svg+xml,%3Csvg%3E").unwrap(),
            b"<svg>"
        );
        assert_eq!(
            super::data_url_bytes("data:image/png;base64,QUJD").unwrap(),
            b"ABC"
        );
        assert!(super::tr(true, "Ausblenden") == "Hide");
        assert!(super::tr(false, "Ausblenden") == "Ausblenden");
    }
}

// ------------------------------------------------------------------ Programmsymbol

/// Programmsymbol (Dock, Taskleiste, Fenster) – sonst zeigt eframe sein eigenes
pub fn app_icon() -> std::sync::Arc<egui::IconData> {
    static ICON: std::sync::OnceLock<std::sync::Arc<egui::IconData>> = std::sync::OnceLock::new();
    ICON.get_or_init(|| {
        let img = image::load_from_memory(crate::APP_ICON_PNG)
            .map(|i| i.to_rgba8());
        std::sync::Arc::new(match img {
            Ok(i) => egui::IconData { width: i.width(), height: i.height(), rgba: i.into_raw() },
            Err(_) => egui::IconData::default(),
        })
    })
    .clone()
}
