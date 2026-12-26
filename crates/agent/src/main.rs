mod capture;
mod input;

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        State,
    },
    response::Html,
    routing::get,
    Router,
};
use protocol::ClientMsg;
use std::{fs, sync::mpsc, time::Duration};
use tokio::sync::watch;

#[derive(Clone)]
struct App {
    token: String,
    frames: watch::Receiver<capture::Frame>,
    input: mpsc::Sender<input::Event>,
}

fn load_token() -> std::io::Result<String> {
    const PATH: &str = ".td-token";
    if let Ok(t) = fs::read_to_string(PATH) {
        if t.trim().len() == 32 {
            return Ok(t.trim().to_string());
        }
    }
    let token: String = rand::random::<[u8; 16]>()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    fs::write(PATH, &token)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(PATH, fs::Permissions::from_mode(0o600))?;
    }
    Ok(token)
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let token = load_token()?;
    // Localhost by default. Set TD_BIND to your Tailscale IP to reach it from a phone.
    let bind = std::env::var("TD_BIND").unwrap_or_else(|_| "127.0.0.1:7878".into());
    // TD_URL is the address the phone uses, e.g. the HTTPS one from `tailscale serve`.
    let url = std::env::var("TD_URL").unwrap_or_else(|_| format!("http://{bind}"));
    let pair = format!("{}/#pair={token}", url.trim_end_matches('/'));
    use qrcode::{render::unicode::Dense1x2, QrCode};
    let qr = QrCode::new(pair.as_bytes())?
        .render::<Dense1x2>()
        .dark_color(Dense1x2::Light)
        .light_color(Dense1x2::Dark)
        .build();
    println!("TouchDesk on {url}\nScan to pair (keep this private):\n{qr}\nPairing token: {token}");

    let app = App { token, frames: capture::start(), input: input::start() };
    let router = Router::new()
        .route("/", get(|| async { Html(include_str!("../../../web/index.html")) }))
        .route(
            "/ws",
            get(|ws: WebSocketUpgrade, State(app): State<App>| async move {
                ws.max_message_size(16 * 1024)
                    .on_upgrade(move |s| session(s, app))
            }),
        )
        .with_state(app);
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    axum::serve(listener, router).await?;
    Ok(())
}

async fn session(mut socket: WebSocket, app: App) {
    // The first message must be a valid token, within 5 seconds.
    let first = tokio::time::timeout(Duration::from_secs(5), socket.recv()).await;
    let ok = matches!(first, Ok(Some(Ok(Message::Text(t))))
        if matches!(serde_json::from_str(&t), Ok(ClientMsg::Auth { token }) if token == app.token));
    if !ok {
        return;
    }
    let mut frames = app.frames.clone();
    let mut tick = tokio::time::interval(Duration::from_millis(100));
    loop {
        tokio::select! {
            _ = tick.tick() => {
                if frames.has_changed().unwrap_or(false) {
                    let jpeg = frames.borrow_and_update().jpeg.clone();
                    if socket.send(Message::Binary(jpeg)).await.is_err() { break; }
                }
            }
            msg = socket.recv() => match msg {
                Some(Ok(Message::Text(t))) => {
                    if let Ok(m) = serde_json::from_str::<ClientMsg>(&t) {
                        let (w, h) = { let f = frames.borrow(); (f.width, f.height) };
                        if w > 0 { let _ = app.input.send((m, w, h)); }
                    }
                }
                Some(Ok(_)) => {}
                _ => break,
            }
        }
    }
}
