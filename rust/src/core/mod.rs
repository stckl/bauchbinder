//! Kern von Bauchbinder: Bauchbinden, Gestaltung, Animation, Ablauf (Einblenden, Ausblenden, Standzeit) und der
//! automatisch gesicherte Stand. Entspricht dem Hauptprozess der früheren Electron-Version (main.js).
//!
//! Gestaltung, Animation und die einzelnen Bauchbinden bleiben JSON (dasselbe Format wie die Projektdateien),
//! damit nichts verloren geht, was der Kern selbst nicht auswertet.
//!
//! Alle Änderungen gehen als [`Event`] an die Zuhörer (Socket.IO für Ausgabeseiten und Browser-Quellen,
//! Oberfläche, eingebaute Ausgänge). Die Namen und Daten der Ereignisse sind dieselben wie in der Electron-Version.

pub mod brand;
pub mod store;

use serde_json::{json, Value};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::broadcast;

/// Anfangszustand (eine Beispiel-Bauchbinde, Grund-Gestaltung, Einblenden/Ausblenden mit Deckkraft).
const DEFAULTS: &str = include_str!("defaults.json");

/// Ein Ereignis an alle Zuhörer: Name und Daten wie bei Socket.IO.
#[derive(Clone, Debug)]
pub struct Event {
    pub name: &'static str,
    pub data: Value,
}

/// Einstellungen zum Ablauf.
#[derive(Clone, Debug, PartialEq)]
pub struct Playout {
    /// Sekunden bis zum automatischen Ausblenden, 0 = aus (gilt für Bauchbinden ohne eigene Standzeit)
    pub auto_hide: u32,
    /// zuletzt eingestellte Sekunden – stehen wieder da, wenn man das Ausblenden einschaltet
    pub auto_hide_last: u32,
}

impl Default for Playout {
    fn default() -> Self {
        Self {
            auto_hide: 0,
            auto_hide_last: 8,
        }
    }
}

/// Testbild auf den Ausgängen (wird nicht gespeichert).
#[derive(Clone, Debug, Default)]
pub struct TestPattern {
    pub pgm: bool,
}

/// Der gesamte Zustand.
pub struct State {
    pub lowerthirds: Vec<Value>,
    pub design: Value,
    pub animation: Value,
    pub groups: Vec<String>,
    pub playout: Playout,
    pub ui_lang: Option<String>,
    pub test_pattern: TestPattern,
    /// Nummer (ab 1) der Bauchbinde, die ON AIR ist
    pub active_id: Option<usize>,
    pub active_item: Option<Value>,
    /// Felder des gesicherten Stands, die dieser Kern nicht selbst auswertet (bleiben beim Sichern erhalten)
    pub extra: serde_json::Map<String, Value>,
    auto_hide_at: Option<Instant>,
    auto_hide_gen: u64,
    /// laufende Animationen: Nummer (ab 0) → (Art, Kennung des Zeitgebers)
    animating: Vec<(usize, &'static str, u64)>,
    anim_gen: u64,
    pub info: store::Info,
}

/// Geteilter Kern: Zustand, Ereignisse, Sichern.
#[derive(Clone)]
pub struct Core {
    state: Arc<Mutex<State>>,
    events: broadcast::Sender<Event>,
    store: Arc<store::Store>,
    revision: Arc<std::sync::atomic::AtomicU64>,
}

static OPEN_REQUESTS: Mutex<Vec<std::path::PathBuf>> = Mutex::new(Vec::new());

/// Dateien, die geöffnet werden sollen (siehe [`Core::request_open`])
pub fn take_open_requests() -> Vec<std::path::PathBuf> {
    std::mem::take(&mut *OPEN_REQUESTS.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Datei vom System (macOS: „Öffnen mit“), bevor der Kern bereitsteht
pub fn push_open_request(path: std::path::PathBuf) {
    OPEN_REQUESTS.lock().unwrap_or_else(|e| e.into_inner()).push(path);
}

pub fn now_millis() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn new_uid() -> String {
    let n = now_millis();
    let r = uuid::Uuid::new_v4().simple().to_string();
    format!("bb{}{}", radix36(n), &r[..6])
}

fn radix36(mut n: u64) -> String {
    const D: &[u8] = b"0123456789abcdefghijklmnopqrstuvwxyz";
    let mut s = Vec::new();
    loop {
        s.push(D[(n % 36) as usize]);
        n /= 36;
        if n == 0 {
            break;
        }
    }
    s.reverse();
    String::from_utf8(s).unwrap_or_default()
}

/// Jede Bauchbinde bekommt eine feste Kennung (uid); doppelte werden ersetzt.
pub fn ensure_uids(list: &mut [Value]) -> bool {
    let mut seen = std::collections::HashSet::new();
    let mut changed = false;
    for it in list.iter_mut() {
        let Some(obj) = it.as_object_mut() else {
            continue;
        };
        let uid = obj
            .get("uid")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if uid.is_empty() || seen.contains(&uid) {
            let u = new_uid();
            obj.insert("uid".into(), Value::String(u.clone()));
            seen.insert(u);
            changed = true;
        } else {
            seen.insert(uid);
        }
    }
    changed
}

pub fn clean_group_name(g: &str) -> String {
    g.trim().chars().take(80).collect()
}

fn group_of(it: &Value) -> String {
    it.get("group")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string()
}

fn uid_of(it: &Value) -> Option<&str> {
    it.get("uid")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
}

/// Dauer einer Animationsphase: längster Schritt (Dauer + Verzögerung), ohne Schritte 750 ms.
fn animation_duration(steps: Option<&Value>) -> u64 {
    let Some(arr) = steps.and_then(Value::as_array).filter(|a| !a.is_empty()) else {
        return 750;
    };
    arr.iter()
        .map(|s| {
            let d = s
                .get("duration")
                .and_then(Value::as_f64)
                .filter(|v| *v != 0.0)
                .unwrap_or(750.0);
            let delay = s.get("delay").and_then(Value::as_f64).unwrap_or(0.0);
            (d + delay).max(0.0) as u64
        })
        .max()
        .unwrap_or(750)
}

/// Gestaltung, mit der ein neues Projekt beginnt
pub fn default_design() -> Value {
    let d: Value = serde_json::from_str(DEFAULTS).expect("defaults.json");
    d["design"].clone()
}

impl State {
    fn initial() -> Self {
        let d: Value = serde_json::from_str(DEFAULTS).expect("defaults.json");
        let mut lowerthirds = d["lowerthirds"].as_array().cloned().unwrap_or_default();
        ensure_uids(&mut lowerthirds);
        State {
            lowerthirds,
            design: d["design"].clone(),
            animation: d["animation"].clone(),
            groups: Vec::new(),
            playout: Playout::default(),
            ui_lang: None,
            test_pattern: TestPattern::default(),
            active_id: None,
            active_item: None,
            extra: Default::default(),
            auto_hide_at: None,
            auto_hide_gen: 0,
            animating: Vec::new(),
            anim_gen: 0,
            info: store::Info::default(),
        }
    }

    /// Gruppen, die an Bauchbinden stehen, kommen in die Gruppenliste.
    fn sync_groups(&mut self) -> bool {
        let mut changed = false;
        for it in &self.lowerthirds {
            let g = group_of(it);
            if !g.is_empty() && !self.groups.contains(&g) {
                self.groups.push(g);
                changed = true;
            }
        }
        changed
    }

    fn auto_hide_for(&self, item: &Value) -> u32 {
        if item
            .get("useOwnAutoHide")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            let v = item.get("autoHide").and_then(Value::as_f64).unwrap_or(0.0);
            return v.clamp(0.0, 3600.0) as u32;
        }
        self.playout.auto_hide
    }

    /// Millisekunden-Zeitpunkt (wie Date.now()) des automatischen Ausblendens, für die Ausgabeseiten
    fn auto_hide_at_ms(&self) -> Option<u64> {
        self.auto_hide_at.map(|t| {
            let left = t.saturating_duration_since(Instant::now());
            now_millis() + left.as_millis() as u64
        })
    }

    pub fn status(&self) -> Value {
        json!({ "activeId": self.active_id, "activeItem": self.active_item, "autoHideAt": self.auto_hide_at_ms() })
    }

    pub fn current_lang(&self) -> String {
        self.ui_lang.clone().unwrap_or_else(store::system_lang)
    }

    pub fn playout_json(&self) -> Value {
        #[allow(unused_mut)]
        let mut v = json!({ "autoHide": self.playout.auto_hide, "autoHideLast": self.playout.auto_hide_last });
        v
    }

    pub fn test_pattern_json(&self) -> Value {
        #[allow(unused_mut)]
        let mut v = json!({ "pgm": self.test_pattern.pgm });
        v
    }

    /// Antwort für /v1/list (Companion)
    pub fn list_json(&self) -> Value {
        let list: Vec<Value> = self
            .lowerthirds
            .iter()
            .enumerate()
            .map(|(i, it)| {
                json!({ "id": i + 1, "uid": uid_of(it), "name": it.get("name"), "title": it.get("title"), "group": group_of(it) })
            })
            .collect();
        let active_uid = self
            .active_id
            .and_then(|id| self.lowerthirds.get(id - 1))
            .and_then(uid_of);
        let left = self.active_id.and(self.auto_hide_at).map(|t| {
            (t.saturating_duration_since(Instant::now()).as_millis() as u64).div_ceil(1000)
        });
        let animating: serde_json::Map<String, Value> = self
            .animating
            .iter()
            .map(|(i, t, _)| (i.to_string(), Value::String((*t).into())))
            .collect();
        #[allow(unused_mut)]
        let mut out = json!({
            "activeId": self.active_id,
            "activeUid": active_uid,
            "autoHideLeft": left,
            "groups": self.groups,
            "list": list,
            "animating": animating,
        });
        out
    }
}

impl Core {
    /// Kern starten: letzten Stand laden (auch den der Electron-Version, gleicher Ordner).
    pub fn new(store: store::Store) -> Self {
        let mut st = State::initial();
        store.load_into(&mut st);
        let (events, _) = broadcast::channel(256);
        Core {
            state: Arc::new(Mutex::new(st)),
            events,
            store: Arc::new(store),
            revision: Default::default(),
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<Event> {
        self.events.subscribe()
    }

    /// Zustand lesen
    pub fn with<R>(&self, f: impl FnOnce(&State) -> R) -> R {
        f(&self.state.lock().unwrap_or_else(|e| e.into_inner()))
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Meldung an alle Ausgabeseiten (z. B. "luma-bg"), ohne den Stand zu ändern
    pub fn announce(&self, name: &'static str, data: Value) {
        self.emit(name, data);
    }

    /// Projektdatei öffnen lassen (Doppelklick auf eine .bbr-Datei, zweiter Programmstart mit Datei);
    /// die Oberfläche holt sie mit [`take_open_requests`] ab
    pub fn request_open(&self, path: std::path::PathBuf) {
        OPEN_REQUESTS.lock().unwrap_or_else(|e| e.into_inner()).push(path.clone());
        self.emit("open-file", json!(path.display().to_string()));
    }

    fn emit(&self, name: &'static str, data: Value) {
        // Inhalt des Projekts geändert (für „geändert seit dem Speichern“)
        if matches!(name, "update-data" | "update-css" | "update-js" | "groups") {
            self.revision
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
        let _ = self.events.send(Event { name, data });
    }

    /// Zähler der Änderungen am Inhalt (Bauchbinden, Gruppen, Gestaltung, Animation)
    pub fn revision(&self) -> u64 {
        self.revision.load(std::sync::atomic::Ordering::SeqCst)
    }

    fn save_soon(&self) {
        self.store.schedule_save(self.clone());
    }

    /// Stand sofort sichern (beim Beenden)
    pub fn save_now(&self) {
        let snapshot = self.with(|s| self.store.snapshot(s));
        let info = self.store.write(&snapshot);
        self.lock().info = info.clone();
        self.emit(
            "state-info",
            serde_json::to_value(info).unwrap_or(Value::Null),
        );
    }

    pub(crate) fn save_snapshot(&self) {
        self.save_now();
    }

    // ---------------------------------------------------------------- Ablauf

    /// Bauchbinde einblenden. `item` ist eine Kopie der Bauchbinde mit "id" (Nummer ab 1).
    pub fn show(&self, item: Value) {
        let (status, data, anim) = {
            let mut st = self.lock();
            let id = item
                .get("id")
                .and_then(Value::as_u64)
                .map(|v| v as usize)
                .filter(|v| *v >= 1);
            st.active_item = Some(item.clone());
            st.active_id = id;
            self.schedule_auto_hide(&mut st, &item);
            let anim = id.map(|id| (id - 1, animation_duration(st.animation.get("show"))));
            (st.status(), item, anim)
        };
        if let Some((idx, dur)) = anim {
            self.start_animating(idx, dur, "show");
        }
        self.emit("show-lowerthird", data);
        self.emit("status-update", status);
    }

    /// Bauchbinde Nummer `id` (ab 1) einblenden
    pub fn show_by_id(&self, id: usize) -> bool {
        let item = self.with(|s| s.lowerthirds.get(id.wrapping_sub(1)).cloned());
        let Some(mut item) = item else { return false };
        if let Some(o) = item.as_object_mut() {
            o.insert("id".into(), json!(id));
        }
        self.show(item);
        true
    }

    /// Ausblenden (mit Animation)
    pub fn hide(&self) {
        let (old, anim) = {
            let mut st = self.lock();
            Self::clear_auto_hide(&mut st);
            let old = st.active_id;
            let anim = old.map(|id| (id - 1, animation_duration(st.animation.get("hide"))));
            st.active_id = None;
            st.active_item = None;
            (old, anim)
        };
        if let Some((idx, dur)) = anim {
            self.start_animating(idx, dur, "hide");
        }
        self.emit("hide-lowerthird", Value::Null);
        self.emit(
            "status-update",
            json!({ "activeId": null, "fadingId": old }),
        );
    }

    /// Sofort und ohne Animation aus dem Bild nehmen
    pub fn cancel(&self) {
        let removed: Vec<usize> = {
            let mut st = self.lock();
            Self::clear_auto_hide(&mut st);
            let r = st.animating.drain(..).map(|(i, _, _)| i).collect();
            st.active_id = None;
            st.active_item = None;
            r
        };
        for i in removed {
            self.emit("animating-remove", json!(i));
        }
        self.emit("cancel-lowerthird", Value::Null);
        self.emit(
            "status-update",
            json!({ "activeId": null, "activeItem": null }),
        );
    }

    /// Ausgabeseiten neu laden lassen, ON AIR vergessen
    pub fn kill_playout(&self) {
        {
            let mut st = self.lock();
            st.active_id = None;
            st.active_item = None;
        }
        self.emit("kill-playout", Value::Null);
    }

    fn clear_auto_hide(st: &mut State) {
        st.auto_hide_at = None;
        st.auto_hide_gen += 1;
    }

    fn schedule_auto_hide(&self, st: &mut State, item: &Value) {
        Self::clear_auto_hide(st);
        let sec = st.auto_hide_for(item);
        if sec == 0 {
            return;
        }
        st.auto_hide_at = Some(Instant::now() + Duration::from_secs(sec as u64));
        let gen = st.auto_hide_gen;
        let uid = uid_of(item).map(str::to_string);
        let core = self.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(sec as u64)).await;
            let still = {
                let mut st = core.lock();
                if st.auto_hide_gen != gen {
                    false
                } else {
                    st.auto_hide_at = None;
                    let same = match (&uid, st.active_item.as_ref().and_then(uid_of)) {
                        (None, _) => true,
                        (Some(u), Some(a)) => u == a,
                        _ => false,
                    };
                    st.active_item.is_some() && same
                }
            };
            if still {
                core.hide();
            }
        });
    }

    fn start_animating(&self, index: usize, duration: u64, kind: &'static str) {
        let gen = {
            let mut st = self.lock();
            st.anim_gen += 1;
            let g = st.anim_gen;
            st.animating.retain(|(i, _, _)| *i != index);
            st.animating.push((index, kind, g));
            g
        };
        self.emit("animating-add", json!({ "index": index, "type": kind }));
        let core = self.clone();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(duration + 50)).await;
            let done = {
                let mut st = core.lock();
                let before = st.animating.len();
                st.animating.retain(|(i, _, g)| !(*i == index && *g == gen));
                before != st.animating.len()
            };
            if done {
                core.emit("animating-remove", json!(index));
            }
        });
    }

    /// Nach einer Änderung der Liste: ON AIR folgt seiner Bauchbinde (uid); ist sie weg, blendet sie aus.
    fn remap_active(&self) {
        let action = {
            let mut st = self.lock();
            let Some(uid) = st.active_item.as_ref().and_then(uid_of).map(str::to_string) else {
                return;
            };
            match st
                .lowerthirds
                .iter()
                .position(|it| uid_of(it) == Some(uid.as_str()))
            {
                None => 1,
                Some(idx) if Some(idx + 1) == st.active_id => 0,
                Some(idx) => {
                    st.active_id = Some(idx + 1);
                    if let Some(o) = st.active_item.as_mut().and_then(Value::as_object_mut) {
                        o.insert("id".into(), json!(idx + 1));
                    }
                    2
                }
            }
        };
        match action {
            1 => self.hide(),
            2 => {
                let s = self.with(State::status);
                self.emit("status-update", s);
            }
            _ => {}
        }
    }

    // ---------------------------------------------------------------- Bearbeiten

    /// Ganze Liste ersetzen (Umsortieren, Gruppen verschieben …)
    pub fn set_lowerthirds(&self, mut list: Vec<Value>) {
        ensure_uids(&mut list);
        let groups = {
            let mut st = self.lock();
            st.lowerthirds = list.clone();
            st.sync_groups().then(|| st.groups.clone())
        };
        if let Some(g) = groups {
            self.emit("groups", json!(g));
        }
        self.emit("update-data", json!(list));
        self.remap_active();
        self.save_soon();
    }

    /// Bauchbinde speichern: `index` = vorhandene (ab 0) oder None = neu. Neue/umgruppierte kommen ans Ende ihrer Gruppe.
    /// Ist die bearbeitete Bauchbinde ON AIR, erscheint die Änderung sofort.
    pub fn save_entry(&self, index: Option<usize>, mut item: Value) -> usize {
        let (pos, was_live, groups, list) = {
            let mut st = self.lock();
            let mut was_live = false;
            let pos;
            match index.filter(|i| *i < st.lowerthirds.len()) {
                Some(i) => {
                    let prev = st.lowerthirds[i].clone();
                    if let (Some(u), Some(o)) = (uid_of(&prev), item.as_object_mut()) {
                        o.insert("uid".into(), json!(u));
                    }
                    was_live = st.active_id == Some(i + 1);
                    if group_of(&prev) != group_of(&item) {
                        st.lowerthirds.remove(i);
                        pos = insert_into_group(&mut st.lowerthirds, item.clone());
                    } else {
                        st.lowerthirds[i] = item.clone();
                        pos = i;
                    }
                }
                None => pos = insert_into_group(&mut st.lowerthirds, item.clone()),
            }
            ensure_uids(&mut st.lowerthirds);
            let g = st.sync_groups().then(|| st.groups.clone());
            (pos, was_live, g, st.lowerthirds.clone())
        };
        if let Some(g) = groups {
            self.emit("groups", json!(g));
        }
        self.remap_active();
        self.save_soon();
        self.emit("update-data", json!(list));
        if was_live {
            self.show_by_id(pos + 1);
        }
        pos
    }

    /// Bauchbinde löschen; war sie ON AIR, blendet sie aus.
    pub fn delete_entry(&self, index: usize) {
        let live = self.with(|st| {
            let it = st.lowerthirds.get(index)?;
            Some(uid_of(it).is_some() && uid_of(it) == st.active_item.as_ref().and_then(uid_of))
        });
        let Some(live) = live else { return };
        if live {
            self.hide();
        }
        let list = {
            let mut st = self.lock();
            if index < st.lowerthirds.len() {
                st.lowerthirds.remove(index);
            }
            st.lowerthirds.clone()
        };
        self.remap_active();
        self.save_soon();
        self.emit("update-data", json!(list));
    }

    pub fn set_groups(&self, list: Vec<String>) {
        let groups = {
            let mut st = self.lock();
            let mut seen = std::collections::HashSet::new();
            st.groups = list
                .iter()
                .map(|g| clean_group_name(g))
                .filter(|g| !g.is_empty() && seen.insert(g.clone()))
                .collect();
            st.sync_groups();
            st.groups.clone()
        };
        self.save_soon();
        self.emit("groups", json!(groups));
    }

    pub fn set_design(&self, design: Value) {
        #[allow(unused_mut)]
        let mut st = self.lock();
        st.design = design.clone();
        drop(st);
        self.save_soon();
        self.emit("update-css", design);
    }

    pub fn set_animation(&self, animation: Value) {
        #[allow(unused_mut)]
        let mut st = self.lock();
        st.animation = animation.clone();
        drop(st);
        self.save_soon();
        self.emit("update-js", animation);
    }

    pub fn set_playout(&self, auto_hide: u32) {
        let restart = {
            let mut st = self.lock();
            st.playout.auto_hide = auto_hide.min(3600);
            if st.playout.auto_hide > 0 {
                st.playout.auto_hide_last = st.playout.auto_hide;
            }
            // läuft gerade eine Bauchbinde ohne eigene Standzeit: neue Zeit gilt ab jetzt
            match st.active_item.clone() {
                Some(it)
                    if !it
                        .get("useOwnAutoHide")
                        .and_then(Value::as_bool)
                        .unwrap_or(false) =>
                {
                    self.schedule_auto_hide(&mut st, &it);
                    true
                }
                _ => false,
            }
        };
        if restart {
            let s = self.with(State::status);
            self.emit("status-update", s);
        }
        self.save_soon();
        let p = self.with(State::playout_json);
        self.emit("playout-settings", p);
    }

    pub fn set_test_pattern(&self, on: bool) {
        let tp = {
            let mut st = self.lock();
            st.test_pattern.pgm = on;
            st.test_pattern_json()
        };
        self.emit("test-pattern", tp);
    }

    pub fn set_lang(&self, lang: &str) {
        let l = if lang == "en" { "en" } else { "de" };
        self.lock().ui_lang = Some(l.into());
        self.save_soon();
        self.emit("ui-lang", json!(l));
    }

    /// Projekt übernehmen (Datei öffnen): Bauchbinden, Gestaltung, Animation, Gruppen.
    pub fn apply_project(&self, p: store::Project) {
        self.cancel();
        {
            let mut st = self.lock();
            st.lowerthirds = p.lowerthirds;
            ensure_uids(&mut st.lowerthirds);
            st.design = p.design;
            st.animation = p.animation;
            st.groups = p.groups;
            st.sync_groups();
            for (k, v) in p.extra {
                st.extra.insert(k, v);
            }
        }
        let (list, groups, design, anim) = self.with(|s| {
            (
                json!(s.lowerthirds),
                json!(s.groups),
                s.design.clone(),
                s.animation.clone(),
            )
        });
        self.emit("update-data", list);
        self.emit("groups", groups);
        self.emit("update-css", design);
        self.emit("update-js", anim);
        self.save_soon();
    }

    /// Geöffnete Projektdatei übernehmen: nur die Teile, die sie enthält. Mit Bauchbinden geht alles aus dem Bild.
    pub fn open_project_file(&self, pf: store::ProjectFile) {
        if let Some(list) = pf.lowerthirds {
            self.cancel();
            {
                let mut st = self.lock();
                st.lowerthirds = list;
                ensure_uids(&mut st.lowerthirds);
                st.groups = pf.groups.unwrap_or_default();
                st.sync_groups();
            }
            let (list, groups) = self.with(|s| (json!(s.lowerthirds), json!(s.groups)));
            self.emit("update-data", list);
            self.emit("groups", groups);
        }
        if let Some(d) = pf.design {
            self.lock().design = d.clone();
            self.emit("update-css", d);
        }
        if let Some(a) = pf.animation {
            self.lock().animation = a.clone();
            self.emit("update-js", a);
        }
        self.save_soon();
    }

    /// Bauchbinde von Platz `from` nach `to` verschieben (ON AIR bleibt bei seiner Bauchbinde)
    pub fn move_entry(&self, from: usize, to: usize) {
        let mut list = self.with(|s| s.lowerthirds.clone());
        if from >= list.len() || to >= list.len() || from == to {
            return;
        }
        let it = list.remove(from);
        list.insert(to, it);
        self.set_lowerthirds(list);
    }

    /// Einstellung, die der Kern nicht selbst auswertet (z. B. Monitor-Ausgänge); wird mit dem Stand gesichert.
    pub fn setting(&self, key: &str) -> Option<Value> {
        self.with(|s| s.extra.get(key).cloned())
    }

    pub fn set_setting(&self, key: &str, v: Value) {
        self.lock().extra.insert(key.to_string(), v);
        self.save_soon();
    }

    /// Neues Projekt: Anfangszustand
    pub fn new_project(&self) {
        let fresh = State::initial();
        self.apply_project(store::Project {
            lowerthirds: fresh.lowerthirds,
            design: fresh.design,
            animation: fresh.animation,
            groups: Vec::new(),
            extra: Default::default(),
        });
    }
}

fn insert_into_group(list: &mut Vec<Value>, item: Value) -> usize {
    let g = group_of(&item);
    match list.iter().rposition(|it| group_of(it) == g) {
        Some(last) => {
            list.insert(last + 1, item);
            last + 1
        }
        None => {
            list.push(item);
            list.len() - 1
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn core() -> Core {
        let dir = std::env::temp_dir().join(format!("bb-test-{}", uuid::Uuid::new_v4()));
        Core::new(store::Store::new(dir))
    }

    #[tokio::test]
    async fn show_hide_and_list() {
        let c = core();
        let mut rx = c.subscribe();
        assert!(c.show_by_id(1));
        assert_eq!(rx.recv().await.unwrap().name, "animating-add");
        assert_eq!(rx.recv().await.unwrap().name, "show-lowerthird");
        assert_eq!(c.with(|s| s.active_id), Some(1));
        assert_eq!(c.with(|s| s.list_json())["activeId"], json!(1));
        assert!(!c.show_by_id(5));
        c.hide();
        assert_eq!(c.with(|s| s.active_id), None);
    }

    #[tokio::test]
    async fn on_air_follows_uid_when_list_changes() {
        let c = core();
        c.save_entry(None, json!({"name": "B", "title": ""}));
        c.show_by_id(2);
        let mut list = c.with(|s| s.lowerthirds.clone());
        list.reverse();
        c.set_lowerthirds(list);
        assert_eq!(c.with(|s| s.active_id), Some(1));
        c.delete_entry(0);
        assert_eq!(c.with(|s| s.active_id), None);
    }

    #[tokio::test]
    async fn new_entries_join_their_group() {
        let c = core();
        c.set_lowerthirds(vec![json!({"name":"a","group":"G"}), json!({"name":"b"})]);
        let pos = c.save_entry(None, json!({"name":"c","group":"G"}));
        assert_eq!(pos, 1);
        assert_eq!(c.with(|s| s.groups.clone()), vec!["G".to_string()]);
    }

    #[tokio::test(start_paused = true)]
    async fn auto_hide() {
        let c = core();
        c.set_playout(2);
        c.show_by_id(1);
        tokio::time::sleep(Duration::from_millis(2100)).await;
        tokio::task::yield_now().await;
        assert_eq!(c.with(|s| s.active_id), None);
    }

    #[test]
    fn durations() {
        assert_eq!(animation_duration(None), 750);
        assert_eq!(
            animation_duration(Some(
                &json!([{"duration":1000,"delay":200},{"duration":300}])
            )),
            1200
        );
    }
}
