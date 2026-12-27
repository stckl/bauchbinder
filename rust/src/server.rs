//! Webserver auf Port 5001 – wie bei der Electron-Version:
//!
//! - `/` und `/luma`: Ausgabeseite (Browser-Quelle für OBS/vMix, Luma-Key am Mischer)
//! - `/custom.css`: aktuelle Gestaltung als CSS
//! - `/v1/…`: Schnittstelle für Companion und andere Steuerungen (gleiche Pfade und Antworten)
//! - Socket.IO: dieselben Ereignisse wie bisher, die Ausgabeseiten bleiben unverändert
//! - alles andere: Dateien der Ausgabeseite, direkt aus den Quellen (ohne Build-Schritt):
//!   Seite im Web-Ordner, Module unter `src/renderer/`, sonst `public/` (CSS, Schriften, `vendor/`)

use crate::core::{Core, Event};
use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::Value;
use socketioxide::extract::SocketRef;
use socketioxide::SocketIo;
use std::path::PathBuf;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::ServeDir;

pub const DEFAULT_PORT: u16 = 5001;

/// Ereignisse, die an die Ausgabeseiten gehen (die übrigen sind nur für die Oberfläche)
const PAGE_EVENTS: &[&str] = &[
    "luma-bg",
    "animating-add",
    "animating-remove",
    "cancel-lowerthird",
    "hide-lowerthird",
    "kill-playout",
    "show-lowerthird",
    "status-update",
    "test-pattern",
    "ui-lang",
    "update-css",
    "update-js",
];

#[derive(Clone)]
struct App {
    core: Core,
    web: PathBuf,
}

/// Ordner mit den Dateien der Ausgabeseite: `BB_WEB_DIR`, sonst `web/` neben dem Programm
/// (bzw. `../Resources/web` im macOS-Bundle, `../lib/bauchbinder/web` im Linux-Paket), sonst der Projektordner (Entwicklung).
/// Aufbau überall gleich: Seite, `src/renderer/*.js`, `public/`.
pub fn web_dir() -> PathBuf {
    if let Ok(d) = std::env::var("BB_WEB_DIR") {
        return PathBuf::from(d);
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for c in [dir.join("web"), dir.join("../Resources/web"), dir.join("../lib/bauchbinder/web")] {
                if c.join("bauchbinde_h5.html").exists() {
                    return c;
                }
            }
        }
    }
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// Port belegen. Fehlertext, wenn er schon belegt ist (z. B. zweite Instanz).
pub fn bind(port: u16) -> Result<std::net::TcpListener, String> {
    let l = std::net::TcpListener::bind(("0.0.0.0", port)).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AddrInUse {
            format!(
                "Der Port {port} wird bereits verwendet.\n\nMögliche Ursachen:\n• Eine andere Instanz von Bauchbinder läuft bereits\n• Ein anderes Programm verwendet Port {port}\n\nBitte schließe die andere Anwendung und versuche es erneut."
            )
        } else {
            format!("Webserver: {e}")
        }
    })?;
    l.set_nonblocking(true).map_err(|e| e.to_string())?;
    Ok(l)
}

/// Server auf dem belegten Port betreiben.
pub async fn serve(core: Core, listener: std::net::TcpListener) -> Result<(), String> {
    let (layer, io) = SocketIo::new_layer();
    {
        let core = core.clone();
        io.ns("/", async move |s: SocketRef| {
            s.emit("status-update", &core.with(|st| st.status())).ok();
            let core = core.clone();
            s.on("request-state", async move |s: SocketRef| {
                let (css, js, status, tp, lang) = core.with(|st| {
                    (
                        st.design.clone(),
                        st.animation.clone(),
                        st.status(),
                        st.test_pattern_json(),
                        st.current_lang(),
                    )
                });
                s.emit("update-css", &css).ok();
                s.emit("update-js", &js).ok();
                s.emit("status-update", &status).ok();
                s.emit("test-pattern", &tp).ok();
                s.emit("ui-lang", &lang).ok();
                let luma = core
                    .setting("monitorOutputLuma")
                    .and_then(|v| v.get("bg").cloned())
                    .unwrap_or_else(|| serde_json::json!("#000000"));
                s.emit("luma-bg", &luma).ok();
            });
        });
    }
    // Änderungen des Kerns an alle Ausgabeseiten weitergeben
    {
        let mut rx = core.subscribe();
        let io = io.clone();
        tokio::spawn(async move {
            loop {
                match rx.recv().await {
                    Ok(Event { name, data }) if PAGE_EVENTS.contains(&name) => {
                        let _ = io.emit(name, &data).await;
                    }
                    Ok(_) => {}
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => {}
                    Err(_) => break,
                }
            }
        });
    }

    let app = App {
        core,
        web: web_dir(),
    };
    if !app.web.join("bauchbinde_h5.html").exists() {
        eprintln!(
            "[Server] Ausgabeseite fehlt in {} (BB_WEB_DIR setzen)",
            app.web.display()
        );
    }
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers([header::CONTENT_TYPE]);
    let v1 = Router::new()
        .route("/list", get(list))
        .route("/show/{id}", post(show))
        .route("/hide", post(hide))
        .route("/cut", post(cut));
    let v1 = v1.layer(cors);
    let router = Router::new()
        .route("/", get(playout_page))
        .route("/luma", get(playout_page))
        .route("/luma/", get(|| async { Redirect::permanent("/luma") }))
        .route("/custom.css", get(custom_css))
        // zweiter Programmstart mit einer Projektdatei: die laufende App öffnet sie (nur von diesem Rechner)
        .route("/app/open", post(open_file));
    let router = router
        .nest("/v1", v1)
        // nur diese beiden Ordner sind freigegeben, nicht der ganze Web-Ordner
        .nest_service("/src/renderer", ServeDir::new(app.web.join("src/renderer")))
        .fallback_service(ServeDir::new(app.web.join("public")))
        .layer(layer)
        .with_state(app);

    let listener = tokio::net::TcpListener::from_std(listener).map_err(|e| e.to_string())?;
    let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
    eprintln!("[Server] läuft auf Port {port}");
    axum::serve(listener, router.into_make_service_with_connect_info::<std::net::SocketAddr>())
        .await
        .map_err(|e| format!("Webserver: {e}"))
}

async fn playout_page(s: State<App>) -> Response {
    page_file(s, "bauchbinde_h5.html").await
}

async fn page_file(State(app): State<App>, file: &str) -> Response {
    match tokio::fs::read(app.web.join(file)).await {
        Ok(b) => (
            [
                (header::CONTENT_TYPE, "text/html; charset=utf-8"),
                (header::CACHE_CONTROL, "no-cache"),
            ],
            b,
        )
            .into_response(),
        Err(_) => (StatusCode::NOT_FOUND, "Playout files not found.").into_response(),
    }
}

async fn open_file(
    State(app): State<App>,
    axum::extract::ConnectInfo(peer): axum::extract::ConnectInfo<std::net::SocketAddr>,
    body: String,
) -> StatusCode {
    let path = PathBuf::from(body.trim());
    if !peer.ip().is_loopback() {
        return StatusCode::FORBIDDEN;
    }
    if !path.is_file() {
        return StatusCode::NOT_FOUND;
    }
    app.core.request_open(path);
    StatusCode::NO_CONTENT
}

async fn custom_css(State(app): State<App>) -> Response {
    let css = app.core.with(|s| {
        s.design
            .get("unifiedCss")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string()
    });
    ([(header::CONTENT_TYPE, "text/css")], css).into_response()
}

async fn list(State(app): State<App>) -> Json<Value> {
    Json(app.core.with(|s| s.list_json()))
}

async fn show(State(app): State<App>, Path(id): Path<String>) -> &'static str {
    // wie parseInt in JavaScript: führende Ziffern zählen
    let digits: String = id.trim().chars().take_while(char::is_ascii_digit).collect();
    if let Ok(n) = digits.parse::<usize>() {
        app.core.show_by_id(n);
    }
    "ok"
}

async fn hide(State(app): State<App>) -> &'static str {
    app.core.hide();
    "ok"
}

async fn cut(State(app): State<App>) -> &'static str {
    app.core.cancel();
    "ok"
}

