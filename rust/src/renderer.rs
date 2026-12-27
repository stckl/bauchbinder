//! HTML-Renderer: CEF-Subprocess aus der gemeinsamen Crate kuh-output (offscreen, transparenter Grund, RGBA mit straight alpha).
//!
//! Ein Renderer je Signal. Der neueste Frame liegt mit laufender Nummer bereit; die Ausgabe holt ihn
//! einmal je Takt ab – alle Ausgänge bekommen dasselbe Bild.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use kuh_output::webview_backend::{WebviewEvent, WebviewInstance};
use kuh_output::PageSource;

/// Ein gerendertes Bild (RGBA, straight alpha, Zeile für Zeile).
pub struct Frame {
    pub seq: u64,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Befehle an die Seite.
pub enum Command {
    Eval(String),
    #[allow(dead_code)]
    PushJson(serde_json::Value),
    /// neue Bildgröße (z. B. anderes Seitenverhältnis), ohne die Seite neu zu laden
    Resize(u32, u32),
}

pub struct Renderer {
    latest: Arc<Mutex<Option<Arc<Frame>>>>,
    commands: std::sync::mpsc::Sender<Command>,
    pub frames_in: Arc<AtomicU64>,
    pub loaded: Arc<AtomicBool>,
    /// Meldungen der Seite (über den Seitentitel, siehe [`MESSAGE_JS`])
    messages: Arc<Mutex<std::collections::VecDeque<String>>>,
    /// alle Bilder der Reihe nach (nur nach [`Renderer::keep_all`]), für eine Ausgabe im festen Takt
    queue: Arc<Mutex<Option<std::collections::VecDeque<Arc<Frame>>>>>,
}

/// so viele Bilder hält die Warteschlange höchstens (holt niemand ab, fallen die ältesten weg)
const QUEUE_MAX: usize = 8;

impl Renderer {
    /// Startet den Renderer mit der Seite `source` in der Größe `width` × `height`.
    pub fn start(
        binary: &Path,
        source: PageSource,
        width: u32,
        height: u32,
    ) -> std::io::Result<Self> {
        let mut inst = WebviewInstance::spawn(binary, uuid::Uuid::new_v4(), source)?;
        // Zielgröße setzen: ab jetzt liefert der Renderer jedes Bild in dieser Größe über Shared Memory.
        inst.request_snapshot(width, height)?;
        let latest: Arc<Mutex<Option<Arc<Frame>>>> = Arc::new(Mutex::new(None));
        let frames_in = Arc::new(AtomicU64::new(0));
        let loaded = Arc::new(AtomicBool::new(false));
        let messages: Arc<Mutex<std::collections::VecDeque<String>>> = Default::default();
        let queue: Arc<Mutex<Option<std::collections::VecDeque<Arc<Frame>>>>> = Default::default();
        let (tx, rx) = std::sync::mpsc::channel::<Command>();
        {
            let latest = latest.clone();
            let frames_in = frames_in.clone();
            let loaded = loaded.clone();
            let messages = messages.clone();
            let queue = queue.clone();
            std::thread::Builder::new()
                .name("bb-renderer".into())
                .spawn(move || {
                    let mut seq = 0u64;
                    loop {
                        loop {
                            let cmd = match rx.try_recv() {
                                Ok(c) => c,
                                Err(std::sync::mpsc::TryRecvError::Empty) => break,
                                // niemand hört mehr zu: Renderer beenden (der Prozess endet mit `inst`)
                                Err(std::sync::mpsc::TryRecvError::Disconnected) => return,
                            };
                            let r = match cmd {
                                Command::Eval(js) => inst.eval_js(&js),
                                Command::PushJson(v) => inst.push_json(&v),
                                Command::Resize(w, h) => inst.request_snapshot(w, h),
                            };
                            if let Err(e) = r {
                                eprintln!("[renderer] Befehl: {e}");
                            }
                        }
                        let mut any = false;
                        while let Some(ev) = inst.poll_event() {
                            any = true;
                            match ev {
                                WebviewEvent::Frame {
                                    width,
                                    height,
                                    rgba,
                                } => {
                                    seq += 1;
                                    frames_in.store(seq, Ordering::Relaxed);
                                    let frame = Arc::new(Frame {
                                        seq,
                                        width,
                                        height,
                                        rgba,
                                    });
                                    if let Some(q) = queue.lock().unwrap().as_mut() {
                                        q.push_back(frame.clone());
                                        while q.len() > QUEUE_MAX {
                                            q.pop_front();
                                        }
                                    }
                                    *latest.lock().unwrap() = Some(frame);
                                }
                                WebviewEvent::Loaded => loaded.store(true, Ordering::Relaxed),
                                WebviewEvent::TriggerDone(name) => {
                                    let mut m = messages.lock().unwrap();
                                    m.push_back(name);
                                    while m.len() > 64 {
                                        m.pop_front();
                                    }
                                }
                                WebviewEvent::Error(e) => {
                                    eprintln!("[renderer] Fehler: {e}");
                                    if e.contains("beendet") || e.contains("exited") {
                                        return;
                                    }
                                }
                                _ => {}
                            }
                        }
                        if !any {
                            std::thread::sleep(Duration::from_millis(1));
                        }
                    }
                })?;
        }
        Ok(Self {
            latest,
            commands: tx,
            frames_in,
            loaded,
            messages,
            queue,
        })
    }

    /// Ab jetzt jedes Bild aufheben (nicht nur das neueste); abholen mit [`Renderer::take_frames`].
    pub fn keep_all(&self) {
        let mut q = self.queue.lock().unwrap();
        if q.is_none() {
            *q = Some(Default::default());
        }
    }

    /// Alle seit dem letzten Aufruf fertig gewordenen Bilder, ältestes zuerst
    pub fn take_frames(&self) -> Vec<Arc<Frame>> {
        self.queue.lock().unwrap().as_mut().map(|q| q.drain(..).collect()).unwrap_or_default()
    }

    /// Neuestes Bild (oder keins, solange die Seite noch nicht gezeichnet hat).
    pub fn latest(&self) -> Option<Arc<Frame>> {
        self.latest.lock().unwrap().clone()
    }

    /// Nächste Meldung der Seite
    pub fn next_message(&self) -> Option<String> {
        self.messages.lock().unwrap().pop_front()
    }

    pub fn sender(&self) -> std::sync::mpsc::Sender<Command> {
        self.commands.clone()
    }

    pub fn send(&self, cmd: Command) {
        let _ = self.commands.send(cmd);
    }
}

/// Seite → Programm: `window.bbHost(text)` schickt `text` als Meldung (über den Seitentitel, den der Renderer meldet).
pub const MESSAGE_JS: &str = "window.bbHost = window.bbHost || function (t) { document.title = '__kuhplay_trigger__:' + t + ':' + Date.now(); };";

/// Pfad zu kuhplays CEF-Renderer: `BB_CEF_BIN`, sonst kuhplays eigene Suche, sonst der Build-Ordner von kuhplay daneben.
pub fn cef_binary() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("BB_CEF_BIN") {
        if !p.is_empty() {
            return Some(PathBuf::from(p));
        }
    }
    if let Some(p) = kuh_output::webview_backend::cef_binary() {
        return Some(p);
    }
    // Entwicklung: kuhplay liegt neben dem Projektordner (rust/ liegt im Bauchbinder-Ordner)
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let candidates = [
        "cef/kuhplay-cef.app/Contents/MacOS/kuhplay-cef",
        "cef/kuhplay-cef.exe",
        "cef/kuhplay-cef",
    ];
    [
        manifest.join("../../kuhplay/target/release"),
        manifest.join("../kuhplay/target/release"),
    ]
    .iter()
    .flat_map(|base| candidates.iter().map(move |c| base.join(c)))
    .find(|p| p.is_file())
}
