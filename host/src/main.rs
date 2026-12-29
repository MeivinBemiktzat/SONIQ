//! Desktop host: serves the studio on a loopback port, keeps API keys out of the page, forwards AI requests,
//! and supplies the recorded sound library from disk or from the project's repository.
#![cfg_attr(windows, windows_subsystem = "windows")]
mod keys;
mod library;
mod proxy;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::{io::{Cursor, Read}, path::PathBuf, sync::Arc, time::{Duration, Instant}};
use tiny_http::{Header, Method, Request, Response, Server};

const HTML: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../app/dist/index.html"));
/// A fixed port keeps the browser origin, and so the saved projects, the same between runs.
const PORT: u16 = 47611;
/// Hidden windows are throttled to about one timer a minute, so silence must last longer than that.
const SILENCE: u64 = 180;
/// After a window closes, another window that is open in the background has this long to report itself.
const LINGER: u64 = 75;

pub struct App { token: String, port: u16, html: String, start: Instant, last: AtomicU64, quit: AtomicU64, linger: u64, pub keys: keys::Store, pub lib: library::Library, pub net: ureq::Agent }

pub fn header(k: &str, v: &str) -> Header { Header::from_bytes(k.as_bytes(), v.as_bytes()).expect("header") }
type Body = Box<dyn Read + Send>;
pub type Reply = Response<Body>;
pub fn reply(status: u16, mime: &str, body: Vec<u8>) -> Reply {
    let n = body.len(); Response::new(status.into(), vec![header("Content-Type", mime), header("X-Content-Type-Options", "nosniff"), header("X-Frame-Options", "DENY"), header("Referrer-Policy", "no-referrer")], Box::new(Cursor::new(body)) as Body, Some(n), None)
}
fn json(status: u16, v: serde_json::Value) -> Reply { reply(status, "application/json", v.to_string().into_bytes()) }
pub fn fail(status: u16, msg: &str) -> Reply { json(status, serde_json::json!({ "error": { "message": msg } })) }
pub fn field<'a>(r: &'a Request, name: &str) -> Option<&'a str> { r.headers().iter().find(|h| h.field.as_str().as_str().eq_ignore_ascii_case(name)).map(|h| h.value.as_str()) }
pub fn body(r: &mut Request, max: u64) -> Result<Vec<u8>, String> { let mut b = vec![]; r.as_reader().take(max + 1).read_to_end(&mut b).map_err(|e| e.to_string())?; if b.len() as u64 > max { return Err("הבקשה גדולה מדי".into()); } Ok(b) }
fn same(a: &str, b: &str) -> bool { a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |x, (p, q)| x | (p ^ q)) == 0 }

fn route(app: &App, r: &mut Request) -> Reply {
    // only pages of this very origin may talk to the host: blocks DNS rebinding and other sites
    let own = [format!("127.0.0.1:{}", app.port), format!("localhost:{}", app.port)];
    if !field(r, "host").is_some_and(|h| own.iter().any(|o| o == h)) { return fail(403, "host"); }
    if let Some(o) = field(r, "origin") { if !own.iter().any(|x| o.strip_prefix("http://") == Some(x)) { return fail(403, "origin"); } }
    let url = r.url().to_string(); let (path, query) = url.split_once('?').unwrap_or((&url, ""));
    match (r.method(), path) {
        (Method::Get, "/") | (Method::Get, "/index.html") => return reply(200, "text/html; charset=utf-8", app.html.clone().into_bytes()),
        (Method::Get, "/api/hello") => return reply(200, "text/plain", b"soniq".to_vec()),
        (Method::Get, p) if p.starts_with("/lib/") => return match app.lib.get(&app.net, &p[5..]) { Ok(b) => { let mut x = reply(200, "audio/ogg", b); x.add_header(header("Cache-Control", "no-store")); x } Err((s, m)) => fail(s, &m) },
        // sent while the window closes, when headers can no longer be set
        (Method::Post, "/api/bye") if same(query, &app.token) => { app.quit.store(app.start.elapsed().as_secs() + app.linger, Relaxed); return json(200, serde_json::json!({})); }
        _ => {}
    }
    if !field(r, "x-soniq-token").is_some_and(|t| same(t, &app.token)) { return fail(403, "token"); }
    match (r.method().clone(), path) {
        (Method::Get, "/api/ping") => { app.last.store(app.start.elapsed().as_secs().max(1), Relaxed); app.quit.store(0, Relaxed); json(200, serde_json::json!({ "ok": true, "keys": app.keys.ids(), "library": app.lib.local() })) }
        (Method::Post, "/api/key") => match body(r, 65536).and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).map_err(|e| e.to_string())).and_then(|v| { let g = |k: &str| v[k].as_str().unwrap_or("").trim().to_string(); app.keys.set(&g("id"), &g("key"), &g("base")) }) { Ok(()) => json(200, serde_json::json!({ "ok": true })), Err(e) => fail(400, &e) },
        (Method::Post, "/proxy") => proxy::forward(app, r).unwrap_or_else(|(s, m)| fail(s, &m)),
        _ => fail(404, "not found"),
    }
}

pub fn data_dir() -> PathBuf {
    let v = |k: &str| std::env::var_os(k).filter(|x| !x.is_empty()).map(PathBuf::from);
    v("SONIQ_DATA").or_else(|| if cfg!(windows) { v("LOCALAPPDATA").map(|p| p.join("SONIQ")) } else if cfg!(target_os = "macos") { v("HOME").map(|p| p.join("Library/Application Support/SONIQ")) } else { v("XDG_DATA_HOME").or_else(|| v("HOME").map(|p| p.join(".local/share"))).map(|p| p.join("soniq")) }).unwrap_or_else(|| PathBuf::from("soniq-data"))
}
fn open_window(url: &str) {
    use std::process::Command; let env = |k: &str| std::env::var(k).unwrap_or_default(); let app = format!("--app={url}");
    let list: Vec<String> = if cfg!(windows) { let mut v = vec![]; for (root, tail) in [("ProgramFiles(x86)", r"Microsoft\Edge\Application\msedge.exe"), ("ProgramFiles", r"Microsoft\Edge\Application\msedge.exe"), ("ProgramFiles", r"Google\Chrome\Application\chrome.exe"), ("ProgramFiles(x86)", r"Google\Chrome\Application\chrome.exe"), ("LOCALAPPDATA", r"Google\Chrome\Application\chrome.exe")] { let p = format!(r"{}\{}", env(root), tail); if std::path::Path::new(&p).exists() { v.push(p); } } v }
        else if cfg!(target_os = "macos") { ["/Applications/Google Chrome.app/Contents/MacOS/Google Chrome", "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge"].iter().filter(|p| std::path::Path::new(p).exists()).map(|s| s.to_string()).collect() }
        else { ["google-chrome", "google-chrome-stable", "chromium", "chromium-browser", "microsoft-edge", "brave-browser"].iter().map(|s| s.to_string()).collect() };
    for b in list { if Command::new(&b).arg(&app).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn().is_ok() { return; } }
    let _ = if cfg!(windows) { Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn() } else if cfg!(target_os = "macos") { Command::new("open").arg(url).spawn() } else { Command::new("xdg-open").arg(url).spawn() };
}
#[cfg(windows)] fn alert(msg: &str) { use windows_sys::Win32::UI::WindowsAndMessaging::*; let w = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>(); unsafe { MessageBoxW(std::ptr::null_mut(), w(msg).as_ptr(), w("SONIQ").as_ptr(), MB_OK | MB_ICONERROR | MB_RTLREADING | MB_RIGHT); } }
#[cfg(not(windows))] fn alert(msg: &str) { eprintln!("{msg}"); }

fn main() {
    let args: Vec<String> = std::env::args().collect(); let opt = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).cloned(); let quiet = args.iter().any(|a| a == "--no-open");
    let net = proxy::agent(); let first = opt("--port").and_then(|p| p.parse().ok()).unwrap_or(PORT); let mut found = None;
    for port in first..first + 20 {
        if let Ok(s) = Server::http(("127.0.0.1", port)) { found = Some((s, port)); break; }
        // already running: bring up another window of the same studio
        let url = format!("http://127.0.0.1:{port}/"); if ureq::Agent::new_with_config(ureq::Agent::config_builder().proxy(None).timeout_global(Some(Duration::from_secs(2))).build()).get(format!("{url}api/hello")).call().ok().and_then(|mut r| r.body_mut().read_to_string().ok()).as_deref() == Some("soniq") { if !quiet { open_window(&url); } return; }
    }
    let Some((server, port)) = found else { alert("לא נמצאה כתובת פנויה להפעלת SONIQ במחשב זה."); return };
    let mut raw = [0u8; 24]; getrandom::fill(&mut raw).expect("random"); let token: String = raw.iter().map(|b| format!("{b:02x}")).collect();
    let html = HTML.replacen("<!--HOST-->", &format!("<script>window.__SONIQ_HOST__={{token:\"{token}\"}}</script>"), 1);
    let app = Arc::new(App { html, port, start: Instant::now(), last: AtomicU64::new(0), quit: AtomicU64::new(0), linger: opt("--linger").and_then(|s| s.parse().ok()).unwrap_or(LINGER), keys: keys::Store::open(data_dir().join("keys.json")), lib: library::Library::new(HTML, opt("--library").map(PathBuf::from)), net, token });
    let server = Arc::new(server); let url = format!("http://127.0.0.1:{port}/"); println!("SONIQ {url}");
    for _ in 0..12 { let (s, a) = (server.clone(), app.clone()); std::thread::spawn(move || while let Ok(mut r) = s.recv() { let x = route(&a, &mut r); let _ = r.respond(x); }); }
    if !quiet { open_window(&url); }
    loop { std::thread::sleep(Duration::from_secs(1)); let (now, last, quit) = (app.start.elapsed().as_secs(), app.last.load(Relaxed), app.quit.load(Relaxed)); if quit > 0 && now >= quit { return; } if if last == 0 { now > 600 } else { now > last + SILENCE } { return; } }
}
