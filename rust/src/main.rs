//! Bauchbinder (Rust) – ersetzt die Electron-Version (im Aufbau, siehe docs/KONZEPT-Rust.md).
//!
//! Betriebsarten:
//!   bauchbinder [datei.bbr]                         # Oberfläche + Kern + Webserver (Port 5001)
//!   bauchbinder --headless                          # nur Kern + Webserver
//!   bauchbinder --url <adresse> --luma[=MONITOR]    # Ausgabe-Prozess: Seite im Renderer → Monitor-Ausgänge
//!   bauchbinder --list-monitors                     # angeschlossene Monitore als JSON
//!
//! Monitor-Ausgänge laufen als eigener Prozess (vom Hauptprogramm gestartet, siehe gui/monitor_out.rs):
//! eigenes Fenster-System, eigener Renderer – die Oberfläche stört die Ausgabe nicht und umgekehrt.


/// Programmsymbol (Fenster, Dock, Taskleiste)
pub const APP_ICON_PNG: &[u8] = include_bytes!("../assets/icon.png");
#[cfg(target_os = "macos")]
mod macos;
mod core;
mod gui;
mod output;
mod renderer;
mod server;

use kuh_output::PageSource as HtmlSource;
use output::{Config, Kind, OutputSpec};


/// Farbe „#RRGGBB“ oder „RRGGBB“ → RGB; für alle Stellen im Programm
pub fn parse_hex_rgb(s: &str) -> Option<[u8; 3]> {
    let s = s.trim_start_matches('#');
    if s.len() != 6 {
        return None;
    }
    let v = u32::from_str_radix(s, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

/// wie [`parse_hex_rgb`], als Anteile 0..1 (für die Ausgabe auf der Grafikkarte)
fn parse_hex(s: &str) -> Option<[f32; 3]> {
    parse_hex_rgb(s).map(|c| c.map(|x| x as f32 / 255.0))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let has = |f: &str| {
        args.iter()
            .any(|a| a == f || a.starts_with(&format!("{f}=")))
    };
    if has("--list-monitors") {
        output::list_monitors();
        return;
    }
    if has("--url") {
        run_output(&args);
        return;
    }
    let mut port = server::DEFAULT_PORT;
    let mut file = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--port" => {
                port = args.get(i + 1).and_then(|v| v.parse().ok()).unwrap_or(port);
                i += 1;
            }
            "--headless" => {}
            a if !a.starts_with("--") => file = Some(std::path::PathBuf::from(a)),
            _ => {}
        }
        i += 1;
    }

    // Port zuerst belegen: läuft schon eine Instanz, gibt es eine klare Meldung statt eines halben Starts
    let listener = match server::bind(port) {
        Ok(l) => l,
        // läuft Bauchbinder schon: die Datei dort öffnen
        Err(_) if file.as_ref().is_some_and(|f| hand_over(port, f)) => return,
        Err(msg) => {
            eprintln!("[Server] {msg}");
            if !has("--headless") {
                rfd::MessageDialog::new()
                    .set_title("Bauchbinder")
                    .set_description(&msg)
                    .set_level(rfd::MessageLevel::Error)
                    .show();
            }
            std::process::exit(1);
        }
    };
    let core = core::Core::new(core::store::Store::new(core::store::default_dir()));
    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .expect("Laufzeit");
    {
        let core = core.clone();
        let quit_core = core.clone();
        rt.spawn(async move {
            if tokio::signal::ctrl_c().await.is_ok() {
                quit_core.save_now();
                std::process::exit(0);
            }
        });
        rt.spawn(async move {
            if let Err(e) = server::serve(core, listener).await {
                eprintln!("[Server] {e}");
            }
        });
    }
    if has("--headless") {
        rt.block_on(std::future::pending::<()>());
        return;
    }
    let _guard = rt.enter();
    gui::run(core.clone(), port, file);
    core.save_now();
}

/// Projektdatei an eine laufende Instanz geben (POST /app/open). true = sie hat sie angenommen.
fn hand_over(port: u16, file: &std::path::Path) -> bool {
    use std::io::{Read, Write};
    let path = std::fs::canonicalize(file).unwrap_or_else(|_| file.to_path_buf());
    let body = path.display().to_string();
    let Ok(mut s) = std::net::TcpStream::connect(("127.0.0.1", port)) else {
        return false;
    };
    let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(5)));
    let req = format!(
        "POST /app/open HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    if s.write_all(req.as_bytes()).is_err() {
        return false;
    }
    let mut answer = String::new();
    let _ = s.read_to_string(&mut answer);
    answer.starts_with("HTTP/1.1 204")
}

/// Ausgabe-Prozess: Seite im eingebauten Renderer, Bild auf Monitor-Ausgänge.
fn run_output(args: &[String]) {
    let mut source = HtmlSource::Inline(String::new());
    let mut outputs = Vec::new();
    let mut bg = [0.0, 0.0, 0.0];
    let mut title = None;
    let mut managed = false;
    let (width, height) = (1920u32, 1080u32);
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        let (name, val) = match arg.split_once('=') {
            Some((a, b)) => (a.to_string(), Some(b.to_string())),
            None => (arg.clone(), None),
        };
        // Monitor als Nummer oder Name (--luma=1, --luma="DELL U2720Q")
        let monitor = val.as_deref().and_then(|v| v.parse::<usize>().ok());
        let monitor_name = val
            .clone()
            .filter(|v| v.parse::<usize>().is_err() && !v.is_empty());
        let mut value = || -> Option<String> {
            val.clone().or_else(|| {
                i += 1;
                args.get(i).cloned()
            })
        };
        let spec = |kind| OutputSpec {
            kind,
            monitor,
            monitor_name: monitor_name.clone(),
        };
        match name.as_str() {
            "--managed" => managed = true,
            "--url" => match value() {
                Some(u) => source = HtmlSource::Url(u),
                None => fail("--url braucht eine Adresse"),
            },
            "--bg" => match value().as_deref().and_then(parse_hex) {
                Some(c) => bg = c,
                None => fail("--bg braucht eine Farbe wie 00ff00"),
            },
            "--title" => title = value(),
            "--luma" => outputs.push(spec(Kind::Luma)),
            other => fail(&format!("unbekannte Option: {other}")),
        }
        i += 1;
    }
    if outputs.is_empty() {
        let kinds = [Kind::Luma];
        outputs = kinds.map(|kind| OutputSpec { kind, monitor: None, monitor_name: None }).to_vec();
    }
    let Some(cef) = renderer::cef_binary() else {
        fail("CEF-Renderer nicht gefunden. In kuhplay: cargo build --release --features cef && target/release/kuhplay-cef-bundle – oder BB_CEF_BIN setzen.");
    };
    eprintln!("[renderer] {}", cef.display());
    // Takt gibt die Ausgabe vor (Monitor-VSync); BB_OUTPUT_PACING=off = eigene Uhr des Renderers (zum Vergleich)
    let external = std::env::var("BB_OUTPUT_PACING").map_or(true, |v| v != "off");
    let timing = renderer::RenderTiming {
        external_begin_frame: external,
        // Obergrenze knapp über 60: ein Anstoß im Takt kommt immer durch, der zweite (halber Bildabstand) nie
        frame_rate: external.then_some(renderer::FRAME_CAP_60),
    };
    let renderer =
        renderer::Renderer::start_with(&cef, source, width, height, timing).expect("Renderer starten");
    {
        let tx = renderer.sender();
        std::thread::spawn(move || {
            use std::io::BufRead;
            // gesteuert: endet das Hauptprogramm (stdin zu), endet auch die Ausgabe.
            // Entwicklung: jede Zeile geht als JavaScript an die Seite.
            for line in std::io::stdin().lock().lines().map_while(Result::ok) {
                if !line.trim().is_empty() && !managed {
                    let _ = tx.send(renderer::Command::Eval(line));
                }
            }
            if managed {
                std::process::exit(0);
            }
        });
    }
    let event_loop = winit::event_loop::EventLoop::new().expect("Event-Loop");
    let mut app = output::App::new(
        Config {
            outputs,
            luma_bg: bg,
            title,
            width,
            height,
            managed,
        },
        renderer,
    );
    event_loop.run_app(&mut app).expect("Ausgabe");
}

fn fail(msg: &str) -> ! {
    eprintln!("{msg}");
    std::process::exit(2);
}
