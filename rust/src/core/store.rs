//! Automatisch gesicherter Stand und Projektdateien (.bbr).
//!
//! Der Stand liegt im selben Ordner und im selben Format wie bei der Electron-Version
//! (`letzter-stand.json` im Benutzerordner der App), deshalb übernimmt die Rust-Version den letzten Stand von selbst.

use super::{clean_group_name, ensure_uids, Core, State};
use serde::Serialize;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// Dateiendung der Projektdateien
pub const PROJECT_EXT: &str = "bbr";
const STATE_FILE: &str = "letzter-stand.json";
/// Felder des Stands, die der Kern selbst führt; alle anderen bleiben unverändert erhalten.
/// ("playout" bleibt zusätzlich erhalten: dort stehen auch Einstellungen, die der Kern nicht kennt.)
const OWN_FIELDS: &[&str] = &[
    "format",
    "savedAt",
    "lowerthirds",
    "design",
    "animation",
    "uiLang",
    "groups",
];

/// Ergebnis des letzten Sicherns (für die Anzeige in der Oberfläche)
#[derive(Clone, Debug, Default, Serialize)]
pub struct Info {
    #[serde(rename = "savedAt")]
    pub saved_at: Option<String>,
    pub error: Option<String>,
}

pub struct Store {
    dir: PathBuf,
    gen: AtomicU64,
}

/// Benutzerordner der App – derselbe wie bei Electron (app.getPath('userData')).
/// `BB_DATA_DIR` setzt einen anderen Ordner (Tests, zweite Instanz).
pub fn default_dir() -> PathBuf {
    if let Ok(d) = std::env::var("BB_DATA_DIR") {
        return PathBuf::from(d);
    }
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join(if false {
        "bauchbinder"
    } else {
        "bauchbinder-free"
    })
}

/// Sprache des Systems: Deutsch oder sonst Englisch
pub fn system_lang() -> String {
    let lang = std::env::var("LANG")
        .or_else(|_| std::env::var("LC_ALL"))
        .unwrap_or_default();
    if lang.to_lowercase().starts_with("de") || sys_locale_is_de() {
        "de".into()
    } else {
        "en".into()
    }
}

#[cfg(target_os = "macos")]
fn sys_locale_is_de() -> bool {
    std::process::Command::new("defaults")
        .args(["read", "-g", "AppleLanguages"])
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .split('"')
                .nth(1)
                .is_some_and(|l| l.starts_with("de"))
        })
        .unwrap_or(false)
}
#[cfg(not(target_os = "macos"))]
fn sys_locale_is_de() -> bool {
    false
}

pub fn iso_now() -> String {
    let ms = super::now_millis();
    let secs = (ms / 1000) as i64;
    let (days, rem) = (secs.div_euclid(86400), secs.rem_euclid(86400));
    // Tage seit 1970 → Datum (Howard Hinnant, civil_from_days)
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60,
        ms % 1000
    )
}

/// ISO-Zeitpunkt (wie von [`iso_now`] oder JavaScript) in Millisekunden seit 1970
pub fn parse_iso_ms(s: &str) -> Option<u64> {
    let num = |a: usize, b: usize| s.get(a..b)?.parse::<i64>().ok();
    let (y, m, d) = (num(0, 4)?, num(5, 7)?, num(8, 10)?);
    let (hh, mm, ss) = (num(11, 13)?, num(14, 16)?, num(17, 19)?);
    let ms = if s.as_bytes().get(19) == Some(&b'.') {
        num(20, 23).unwrap_or(0)
    } else {
        0
    };
    // Tage seit 1970 (Howard Hinnant, days_from_civil)
    let y2 = if m <= 2 { y - 1 } else { y };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    u64::try_from(((days * 86400 + hh * 3600 + mm * 60 + ss) * 1000) + ms).ok()
}

impl Store {
    pub fn new(dir: PathBuf) -> Self {
        Store {
            dir,
            gen: AtomicU64::new(0),
        }
    }

    pub fn file(&self) -> PathBuf {
        self.dir.join(STATE_FILE)
    }

    /// Gesicherten Stand laden. Eine beschädigte Datei wird nicht überschrieben, sondern umbenannt aufgehoben.
    pub fn load_into(&self, st: &mut State) {
        let file = self.file();
        let Ok(text) = std::fs::read_to_string(&file) else {
            return;
        };
        match parse_state(&text) {
            Ok(saved) => apply_state(st, saved),
            Err(err) => {
                let keep = self
                    .dir
                    .join(format!("letzter-stand.defekt-{}.json", super::now_millis()));
                let kept = std::fs::rename(&file, &keep).is_ok();
                st.info.error = Some(format!(
                    "Der letzte Stand konnte nicht geladen werden ({err}). {}",
                    if kept {
                        format!("Die Datei wurde aufgehoben: {}", keep.display())
                    } else {
                        format!("Die Datei liegt noch hier und wird beim nächsten Sichern überschrieben: {}", file.display())
                    }
                ));
                eprintln!("[Stand] {}", st.info.error.as_deref().unwrap_or(""));
            }
        }
    }

    /// Stand als JSON, wie er gesichert wird
    pub fn snapshot(&self, st: &State) -> Value {
        let mut out = st.extra.clone();
        out.insert("format".into(), json!("bauchbinder-stand"));
        out.insert("savedAt".into(), json!(iso_now()));
        out.insert("lowerthirds".into(), json!(st.lowerthirds));
        out.insert("design".into(), st.design.clone());
        out.insert("animation".into(), st.animation.clone());
        if let Some(l) = &st.ui_lang {
            out.insert("uiLang".into(), json!(l));
        }
        let mut playout = st
            .extra
            .get("playout")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        playout.insert("autoHide".into(), json!(st.playout.auto_hide));
        playout.insert("autoHideLast".into(), json!(st.playout.auto_hide_last));
        out.insert("playout".into(), Value::Object(playout));
        out.insert("groups".into(), json!(st.groups));
        Value::Object(out)
    }

    /// Erst in eine Nebendatei schreiben, dann umbenennen: so bleibt nie eine halbe Datei zurück.
    pub fn write(&self, snapshot: &Value) -> Info {
        let file = self.file();
        let tmp = self.dir.join(format!("{STATE_FILE}.tmp"));
        let res = std::fs::create_dir_all(&self.dir)
            .and_then(|_| std::fs::write(&tmp, serde_json::to_vec(snapshot).unwrap_or_default()))
            .and_then(|_| std::fs::rename(&tmp, &file));
        match res {
            Ok(()) => Info {
                saved_at: snapshot
                    .get("savedAt")
                    .and_then(Value::as_str)
                    .map(str::to_string),
                error: None,
            },
            Err(e) => {
                let msg = format!("Automatisches Sichern fehlgeschlagen: {e}");
                eprintln!("[Stand] {msg}");
                Info {
                    saved_at: None,
                    error: Some(msg),
                }
            }
        }
    }

    /// 1,5 s nach der letzten Änderung sichern
    pub fn schedule_save(&self, core: Core) {
        let gen = self.gen.fetch_add(1, Ordering::SeqCst) + 1;
        let Ok(rt) = tokio::runtime::Handle::try_current() else {
            core.save_snapshot();
            return;
        };
        rt.spawn(async move {
            tokio::time::sleep(Duration::from_millis(1500)).await;
            if core.store.gen.load(Ordering::SeqCst) == gen {
                core.save_snapshot();
            }
        });
    }
}

struct Saved {
    root: Map<String, Value>,
}

fn parse_state(text: &str) -> Result<Saved, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
    let root = v
        .as_object()
        .cloned()
        .ok_or("Die Datei hat nicht den erwarteten Aufbau.")?;
    let ok = root.get("lowerthirds").is_some_and(Value::is_array)
        && root.get("design").is_some_and(Value::is_object)
        && root.get("animation").is_some_and(|a| !a.is_null());
    if !ok {
        return Err("Die Datei hat nicht den erwarteten Aufbau.".into());
    }
    Ok(Saved { root })
}

fn apply_state(st: &mut State, saved: Saved) {
    let r = saved.root;
    st.lowerthirds = r["lowerthirds"].as_array().cloned().unwrap_or_default();
    st.design = r["design"].clone();
    st.animation = r["animation"].clone();
    if let Some(l) = r
        .get("uiLang")
        .and_then(Value::as_str)
        .filter(|l| *l == "de" || *l == "en")
    {
        st.ui_lang = Some(l.into());
    }
    if let Some(p) = r.get("playout") {
        let num = |k: &str| p.get(k).and_then(Value::as_f64).unwrap_or(0.0);
        st.playout.auto_hide = num("autoHide").round().clamp(0.0, 3600.0) as u32;
        let last = num("autoHideLast").round();
        st.playout.auto_hide_last = if last >= 1.0 {
            last.min(3600.0) as u32
        } else if st.playout.auto_hide > 0 {
            st.playout.auto_hide
        } else {
            8
        };
    }
    st.groups = r
        .get("groups")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(Value::as_str)
                .map(clean_group_name)
                .filter(|g| !g.is_empty())
                .collect()
        })
        .unwrap_or_default();
    st.info.saved_at = r.get("savedAt").and_then(Value::as_str).map(str::to_string);
    st.extra = r
        .into_iter()
        .filter(|(k, _)| !OWN_FIELDS.contains(&k.as_str()))
        .collect();
    ensure_uids(&mut st.lowerthirds);
    st.sync_groups();
}

// ------------------------------------------------------------------ Projektdateien

/// Inhalt einer Projektdatei (ganzes Projekt)
pub struct Project {
    pub lowerthirds: Vec<Value>,
    pub design: Value,
    pub animation: Value,
    pub groups: Vec<String>,
    /// weitere Teile der Datei, werden unverändert in den Stand übernommen
    pub extra: Map<String, Value>,
}

/// Teile einer Projektdatei, die geöffnet wurden. Fehlende Teile bleiben beim Übernehmen, wie sie sind.
pub struct ProjectFile {
    pub parts: Vec<String>,
    pub lowerthirds: Option<Vec<Value>>,
    pub groups: Option<Vec<String>>,
    pub design: Option<Value>,
    pub animation: Option<Value>,
    pub requires: Option<String>,
    pub raw: Map<String, Value>,
}

/// Projektdatei lesen (.bbr oder ältere .json). Ältere Dateien ohne Kennzeichnung enthalten alle drei Teile.
pub fn read_project(path: &Path) -> Result<ProjectFile, String> {
    let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let v: Value = serde_json::from_str(&text).map_err(|_| invalid())?;
    let raw = v.as_object().cloned().ok_or_else(invalid)?;
    let parts: Vec<String> = if raw.get("format").and_then(Value::as_str) == Some("bauchbinder") {
        raw.get("parts")
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    } else {
        ["lowerthirds", "design", "animation"]
            .iter()
            .filter(|k| raw.contains_key(**k))
            .map(|s| s.to_string())
            .collect()
    };
    let lowerthirds = if parts.iter().any(|p| p == "lowerthirds") {
        Some(
            raw.get("lowerthirds")
                .and_then(Value::as_array)
                .cloned()
                .ok_or_else(invalid)?,
        )
    } else {
        None
    };
    let design = parts
        .iter()
        .any(|p| p == "design")
        .then(|| raw.get("design").cloned())
        .flatten();
    let animation = parts
        .iter()
        .any(|p| p == "animation")
        .then(|| raw.get("animation").cloned())
        .flatten();
    if lowerthirds.is_none()
        && design.is_none()
        && animation.is_none()
        && !parts.iter().any(|p| p == "settings")
    {
        return Err(invalid());
    }
    let groups = raw.get("groups").and_then(Value::as_array).map(|a| {
        a.iter()
            .filter_map(Value::as_str)
            .map(clean_group_name)
            .filter(|g| !g.is_empty())
            .collect()
    });
    let requires = raw
        .get("requires")
        .and_then(Value::as_str)
        .map(str::to_string);
    Ok(ProjectFile {
        parts,
        lowerthirds,
        groups,
        design,
        animation,
        requires,
        raw,
    })
}

fn invalid() -> String {
    "Das ist keine gültige Bauchbinder-Datei (.bbr oder .json).".into()
}

/// Einstellungen, die mit dem Projekt gespeichert werden (Teil "settings"): Autosave, Ausgänge
/// (Monitor-Ausgang: Monitor, Fenster/Vollbild, Luma-Farbe)
pub fn project_setting_keys() -> Vec<&'static str> {
    #[allow(unused_mut)]
    let mut k = vec!["autosave", "monitorOutputLuma", "lumaCustomColor", "aspect"];
    k
}

/// Projektdatei schreiben (Format bauchbinder, Version 2) mit den gewählten Teilen.
pub fn write_project(path: &Path, st: &State, parts: &[&str]) -> Result<(), String> {
    let mut f = Map::new();
    f.insert("format".into(), json!("bauchbinder"));
    f.insert("version".into(), json!(2));
    f.insert("savedAt".into(), json!(iso_now()));
    let order = ["lowerthirds", "design", "animation", "settings"];
    f.insert(
        "parts".into(),
        json!(order
            .iter()
            .filter(|p| parts.contains(p))
            .collect::<Vec<_>>()),
    );
    if parts.contains(&"lowerthirds") {
        f.insert("lowerthirds".into(), json!(st.lowerthirds));
        f.insert("groups".into(), json!(st.groups));
    }
    if parts.contains(&"design") {
        f.insert("design".into(), st.design.clone());
    }
    if parts.contains(&"animation") {
        f.insert("animation".into(), st.animation.clone());
    }
    if parts.contains(&"settings") {
        let set: Map<String, Value> = project_setting_keys()
            .iter()
            .filter_map(|k| st.extra.get(*k).map(|v| (k.to_string(), v.clone())))
            .collect();
        f.insert("settings".into(), Value::Object(set));
    }
    let text = serde_json::to_string_pretty(&Value::Object(f)).map_err(|e| e.to_string())?;
    let tmp = path.with_extension("bbr.tmp");
    std::fs::write(&tmp, text)
        .and_then(|_| std::fs::rename(&tmp, path))
        .map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn iso_date() {
        let s = iso_now();
        assert_eq!(s.len(), 24);
        assert!(s.starts_with("20") && s.ends_with('Z'));
        let back = parse_iso_ms(&s).unwrap();
        assert!(super::super::now_millis().abs_diff(back) < 2000);
        assert_eq!(parse_iso_ms("1970-01-02T00:00:01.500Z"), Some(86_401_500));
    }

    #[test]
    fn electron_state_roundtrip_keeps_unknown_fields() {
        let text = r#"{"format":"bauchbinder-stand","savedAt":"x","lowerthirds":[{"name":"A","uid":"u1"}],
            "design":{"unifiedCss":".a{}"},"animation":{"type":"structured"},"presets":{"design":[1]},
            "playout":{"autoHide":5,"autoHideLast":5,"later":true},"groups":["G"],"uiLang":"en"}"#;
        let mut st = State::initial();
        apply_state(&mut st, parse_state(text).unwrap());
        assert_eq!(st.playout.auto_hide, 5);
        assert_eq!(st.ui_lang.as_deref(), Some("en"));
        let store = Store::new(std::env::temp_dir());
        let snap = store.snapshot(&st);
        assert_eq!(snap["presets"], json!({"design":[1]}));
        assert_eq!(snap["playout"]["later"], json!(true));
        assert_eq!(snap["lowerthirds"][0]["uid"], json!("u1"));
    }

    #[test]
    fn project_file_roundtrip() {
        let mut st = State::initial();
        st.groups = vec!["G".into()];
        let path = std::env::temp_dir().join(format!("bb-{}.bbr", uuid::Uuid::new_v4()));
        write_project(&path, &st, &["lowerthirds", "design", "animation"]).unwrap();
        let pf = read_project(&path).unwrap();
        assert_eq!(pf.parts, vec!["lowerthirds", "design", "animation"]);
        assert_eq!(pf.lowerthirds.unwrap(), st.lowerthirds);
        assert_eq!(pf.groups.unwrap(), vec!["G".to_string()]);
        assert_eq!(pf.design.unwrap(), st.design);
        // nur der „Look“
        write_project(&path, &st, &["design", "animation"]).unwrap();
        let pf = read_project(&path).unwrap();
        assert!(pf.lowerthirds.is_none() && pf.design.is_some());
        // Einstellungen (Ausgänge, Autosave) mit im Projekt
        st.extra.insert(
            "monitorOutputLuma".into(),
            json!({"enabled": true, "monitor": "M", "fullscreen": true, "bg": "#0047BB"}),
        );
        st.extra.insert("fremd".into(), json!(1));
        write_project(
            &path,
            &st,
            &["lowerthirds", "design", "animation", "settings"],
        )
        .unwrap();
        let pf = read_project(&path).unwrap();
        assert!(pf.parts.contains(&"settings".to_string()));
        assert_eq!(
            pf.raw["settings"]["monitorOutputLuma"]["bg"],
            json!("#0047BB")
        );
        assert!(pf.raw["settings"].get("fremd").is_none());
        std::fs::write(&path, "kein json").unwrap();
        assert!(read_project(&path).is_err());
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn broken_state_is_rejected() {
        assert!(parse_state(r#"{"lowerthirds":[]}"#).is_err());
    }
}
