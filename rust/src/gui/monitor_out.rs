//! Monitor-Ausgang (Luma-Key: Grafik auf Wunsch-Hintergrundfarbe) – Einstellungen und Ausgabe-Prozess.
//!
//! Die Ausgabe läuft als eigener Prozess (dasselbe Programm mit `--managed --url … --luma`). Ändert sich eine
//! Einstellung, startet er mit den neuen Werten neu. Endet das Hauptprogramm, endet er auch (stdin geht zu).
//! Den Monitor merkt sich die Einstellung am Namen; ist er nicht angeschlossen, zeigt die Ausgabe ein Fenster.

use serde::{Deserialize, Serialize};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Schlüssel im gesicherten Stand
pub const SETTING: &str = "monitorOutputLuma";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LumaSettings {
    pub enabled: bool,
    /// Name des Monitors; leer = keiner gewählt
    pub monitor: String,
    /// Vollbild auf dem Monitor, sonst Fenster
    pub fullscreen: bool,
    /// Hintergrundfarbe #RRGGBB
    pub bg: String,
}

impl Default for LumaSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            monitor: String::new(),
            fullscreen: true,
            bg: "#000000".into(),
        }
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct MonitorInfo {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub hz: f64,
}

impl MonitorInfo {
    pub fn label(&self) -> String {
        format!(
            "{} – {}×{}, {:.0} Hz",
            if self.name.is_empty() {
                "Monitor"
            } else {
                &self.name
            },
            self.width,
            self.height,
            self.hz
        )
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Status {
    Off,
    Running,
    /// Ausgabe hat sich selbst beendet (Fehler, Renderer fehlt …)
    Stopped(String),
}

/// Ein Ausgabe-Prozess (`bauchbinder --managed --url … --luma …`). Startet neu, wenn sich die
/// Argumente ändern; endet mit dem Hauptprogramm.
#[derive(Default)]
pub struct OutputProc {
    child: Option<Child>,
    running: Option<Vec<String>>,
    pub status: Status,
    /// letzte Meldungen des Prozesses (stderr): letzte Fehlerzeile und letzte Statistik
    pub log: Arc<Mutex<ProcLog>>,
}

#[derive(Default, Clone)]
pub struct ProcLog {
    pub last: Option<String>,
    pub stats: Option<serde_json::Value>,
}

impl Default for Status {
    fn default() -> Self {
        Status::Off
    }
}

impl OutputProc {
    /// Prozess an die Argumente anpassen: None = aus
    pub fn apply(&mut self, args: Option<Vec<String>>) {
        if self.running == args && (self.child.is_some() || args.is_none()) {
            return;
        }
        self.stop();
        self.running = args.clone();
        if let Some(a) = args {
            self.start(&a);
        }
    }

    /// Nachsehen, ob der Prozess noch läuft
    pub fn poll(&mut self) {
        if let Some(c) = self.child.as_mut() {
            if let Ok(Some(code)) = c.try_wait() {
                self.child = None;
                let last = self
                    .log
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .last
                    .clone();
                self.status = Status::Stopped(match last {
                    Some(l) => format!("Die Ausgabe wurde beendet: {l}"),
                    None => format!("Die Ausgabe wurde beendet ({code})."),
                });
            }
        }
    }

    /// Erneut starten (nach einem Abbruch, oder weil ein Monitor dazukam/wegging)
    pub fn restart(&mut self) {
        if let Some(a) = self.running.clone() {
            self.stop();
            self.running = Some(a.clone());
            self.start(&a);
        }
    }

    fn start(&mut self, args: &[String]) {
        let Ok(exe) = std::env::current_exe() else {
            return;
        };
        let mut cmd = Command::new(exe);
        cmd.arg("--managed")
            .args(args)
            .stdin(Stdio::piped())
            .stderr(Stdio::piped());
        *self.log.lock().unwrap_or_else(|e| e.into_inner()) = ProcLog::default();
        match cmd.spawn() {
            Ok(mut c) => {
                if let Some(err) = c.stderr.take() {
                    let log = self.log.clone();
                    std::thread::spawn(move || {
                        use std::io::BufRead;
                        for line in std::io::BufReader::new(err).lines().map_while(Result::ok) {
                            eprintln!("{line}");
                            let mut l = log.lock().unwrap_or_else(|e| e.into_inner());
                            if let Some(js) = line.split_once(" stats ").map(|x| x.1) {
                                l.stats = serde_json::from_str(js).ok();
                            } else if line.starts_with('[') {
                                l.last = Some(
                                    line.split_once("] ")
                                        .map(|x| x.1.to_string())
                                        .unwrap_or(line.clone()),
                                );
                            }
                        }
                    });
                }
                self.child = Some(c);
                self.status = Status::Running;
            }
            Err(e) => {
                self.status = Status::Stopped(format!("Die Ausgabe konnte nicht starten: {e}"))
            }
        }
    }

    pub fn stop(&mut self) {
        if let Some(mut c) = self.child.take() {
            drop(c.stdin.take());
            let _ = c.kill();
            let _ = c.wait();
        }
        self.status = Status::Off;
    }
}

impl Drop for OutputProc {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Argument für einen Ausgang: `--luma=Monitor` (Vollbild) oder `--luma` (Fenster)
pub fn output_arg(kind: &str, monitor: &str, fullscreen: bool) -> String {
    if fullscreen && !monitor.is_empty() {
        format!("--{kind}={monitor}")
    } else {
        format!("--{kind}")
    }
}

pub struct MonitorOut {
    port: u16,
    /// Luma-Key-Ausgang
    pub luma: OutputProc,
    pub monitors: Vec<MonitorInfo>,
    monitors_at: Option<Instant>,
    /// Ergebnis des Einlesens im Hintergrund
    incoming: Arc<Mutex<Option<Vec<MonitorInfo>>>>,
    reading: Arc<std::sync::atomic::AtomicBool>,
}

impl MonitorOut {
    pub fn new(port: u16) -> Self {
        Self {
            port,
            luma: OutputProc::default(),
            monitors: Vec::new(),
            monitors_at: None,
            incoming: Default::default(),
            reading: Default::default(),
        }
    }

    pub fn url(&self, path: &str) -> String {
        format!("http://127.0.0.1:{}{path}", self.port)
    }

    /// Angeschlossene Monitore neu einlesen – im Hintergrund (eigener Prozess, das Fenster-System gehört der Oberfläche)
    pub fn refresh_monitors(&mut self) {
        use std::sync::atomic::Ordering;
        self.monitors_at = Some(Instant::now());
        if self.reading.swap(true, Ordering::SeqCst) {
            return;
        }
        let (incoming, reading) = (self.incoming.clone(), self.reading.clone());
        std::thread::spawn(move || {
            let list = std::env::current_exe()
                .ok()
                .and_then(|exe| {
                    Command::new(exe)
                        .arg("--list-monitors")
                        .stderr(Stdio::null())
                        .output()
                        .ok()
                })
                .and_then(|out| {
                    let text = String::from_utf8_lossy(&out.stdout).to_string();
                    text.lines()
                        .rev()
                        .find(|l| l.starts_with('['))
                        .and_then(|l| serde_json::from_str::<Vec<MonitorInfo>>(l).ok())
                });
            if let Some(l) = list {
                *incoming.lock().unwrap_or_else(|e| e.into_inner()) = Some(l);
            }
            reading.store(false, Ordering::SeqCst);
        });
    }

    /// Ergebnis des Einlesens übernehmen; true, wenn sich die Liste geändert hat
    pub fn take_monitors(&mut self) -> bool {
        let new = self
            .incoming
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .take();
        match new {
            Some(l) => {
                let changed = l
                    .iter()
                    .map(|m| &m.name)
                    .ne(self.monitors.iter().map(|m| &m.name));
                self.monitors = l;
                changed
            }
            None => false,
        }
    }

    /// Monitorliste ab und zu auffrischen (Monitor angesteckt/abgezogen)
    pub fn refresh_monitors_if_old(&mut self, every: Duration) {
        if self.monitors_at.is_none_or(|t| t.elapsed() > every) {
            self.refresh_monitors();
        }
    }

    pub fn monitor_present(&self, name: &str) -> bool {
        self.monitors.iter().any(|m| m.name == name)
    }

    /// Luma-Ausgang an die Einstellungen anpassen (startet, beendet oder startet neu).
    pub fn apply(&mut self, s: &LumaSettings) {
        let args = s.enabled.then(|| {
            vec![
                "--url".into(),
                self.url("/"),
                output_arg("luma", &s.monitor, s.fullscreen),
                "--bg".into(),
                s.bg.trim_start_matches('#').to_string(),
            ]
        });
        self.luma.apply(args);
    }

    pub fn poll(&mut self) {
        self.luma.poll();
    }

    pub fn restart(&mut self) {
        self.luma.restart();
    }

    pub fn stop(&mut self) {
        self.luma.stop();
    }
}
