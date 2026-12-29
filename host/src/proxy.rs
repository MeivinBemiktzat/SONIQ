//! Forwards AI requests, inserting the stored key only for the service it belongs to.
use crate::{body, field, header, App, Reply};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use std::{io::Read, time::Duration};
use tiny_http::{Request, Response};
use ureq::tls::{RootCerts, TlsConfig};
/// Certificates come from the operating system, so filtered and corporate connections work as in the browser.
pub fn agent() -> ureq::Agent { ureq::Agent::new_with_config(ureq::Agent::config_builder().tls_config(TlsConfig::builder().root_certs(RootCerts::PlatformVerifier).build()).http_status_as_error(false).max_redirects(0).timeout_connect(Some(Duration::from_secs(20))).timeout_recv_response(Some(Duration::from_secs(600))).build()) }
/// https anywhere; plain http only on this computer or the home network
pub fn allowed(url: &str) -> bool {
    if url.chars().any(|c| c.is_control() || c.is_whitespace() || c == '\\') { return false; } if let Some(r) = url.strip_prefix("https://") { let h = r.split(['/', '?', '#']).next().unwrap_or(""); return !h.is_empty() && !h.contains('@'); }
    let Some(r) = url.strip_prefix("http://") else { return false }; let a = r.split(['/', '?', '#']).next().unwrap_or(""); if a.contains('@') { return false; } let h = if let Some(v6) = a.strip_prefix('[') { v6.split(']').next().unwrap_or("") } else { a.split(':').next().unwrap_or("") };
    h == "localhost" || h.parse::<std::net::Ipv4Addr>().is_ok_and(|i| i.is_loopback() || i.is_private()) || h.parse::<std::net::Ipv6Addr>().is_ok_and(|i| i.is_loopback())
}
fn fill(app: &App, v: &str, url: &str) -> Result<String, (u16, String)> { let mut v = v.to_string(); while let Some(a) = v.find("{{key:") { let e = v[a..].find("}}").ok_or((400, "כותרת לא תקינה".to_string()))? + a; let id = v[a + 6..e].to_string(); let k = app.keys.for_url(&id, url).ok_or((401, "אין מפתח שמור לכתובת הזו. יש להזין אותו מחדש בהגדרות".to_string()))?; v.replace_range(a..e + 2, &k.replace("{{", "")); } Ok(v) }
pub fn forward(app: &App, r: &mut Request) -> Result<Reply, (u16, String)> {
    let bad = |m: &str| (400, m.to_string()); let url = field(r, "x-soniq-target").unwrap_or("").to_string(); if !allowed(&url) { return Err(bad("הכתובת אינה מותרת")); }
    let method = field(r, "x-soniq-method").unwrap_or("POST").to_string(); if !["GET", "POST", "DELETE"].contains(&method.as_str()) { return Err(bad("method")); }
    let h: serde_json::Map<String, serde_json::Value> = B64.decode(field(r, "x-soniq-headers").unwrap_or("e30=")).ok().and_then(|b| serde_json::from_slice(&b).ok()).ok_or(bad("headers"))?;
    let mut q = ureq::http::Request::builder().method(method.as_str()).uri(&url); for (k, v) in &h { q = q.header(k.as_str(), fill(app, v.as_str().unwrap_or(""), &url)?); }
    let data = body(r, 512 << 20).map_err(|e| (413, e))?; let local = url.starts_with("http://"); let direct; let net = if local { direct = ureq::Agent::new_with_config(ureq::Agent::config_builder().proxy(None).http_status_as_error(false).max_redirects(0).build()); &direct } else { &app.net };
    let res = if method == "GET" { net.run(q.body(()).map_err(|e| bad(&e.to_string()))?) } else { net.run(q.body(data).map_err(|e| bad(&e.to_string()))?) }.map_err(|e| (502, if local { "השרת המקומי אינו זמין. יש לוודא שהוא פועל".to_string() } else { format!("החיבור לספק נכשל: {e}") }))?;
    let (p, b) = res.into_parts(); let ct = p.headers.get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("application/octet-stream"); let status = if (300..400).contains(&p.status.as_u16()) { 502 } else { p.status.as_u16() };
    Ok(Response::new(status.into(), vec![header("Content-Type", ct), header("X-Content-Type-Options", "nosniff"), header("Cache-Control", "no-store")], Box::new(b.into_reader()) as Box<dyn Read + Send>, None, None))
}
#[cfg(test)] mod tests { #[test] fn addresses() { for (u, ok) in [("https://api.openai.com/v1", true), ("http://localhost:11434/v1", true), ("http://192.168.1.5:8000", true), ("http://[::1]:80/", true), ("http://example.com", false), ("http://localhost@evil.com/", false), ("https://a@b.com/", false), ("file:///etc/passwd", false), ("https://a.com/\r\nx", false), ("http://127.0.0.1.evil.com/", false)] { assert_eq!(super::allowed(u), ok, "{u}"); } } }
