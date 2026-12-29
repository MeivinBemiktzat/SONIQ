//! API keys, stored for this user only. On Windows they are encrypted with the user's account (DPAPI).
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use std::{collections::BTreeMap, path::PathBuf, sync::Mutex};
pub struct Store { path: PathBuf, m: Mutex<BTreeMap<String, (String, String)>> }
impl Store {
    pub fn open(path: PathBuf) -> Self {
        let mut m = BTreeMap::new();
        if let Some(serde_json::Value::Object(o)) = std::fs::read(&path).ok().and_then(|b| serde_json::from_slice(&b).ok()) { for (k, v) in o { if let (Some(s), Some(b)) = (v["key"].as_str().and_then(|s| B64.decode(s).ok()).and_then(|b| unseal(&b)).and_then(|b| String::from_utf8(b).ok()), v["base"].as_str()) { m.insert(k, (s, b.to_string())); } } }
        Store { path, m: Mutex::new(m) }
    }
    pub fn ids(&self) -> Vec<String> { self.m.lock().unwrap().keys().cloned().collect() }
    /// the key, only for the server it was entered for (providers spread their API over /v1 and /v2)
    pub fn for_url(&self, id: &str, url: &str) -> Option<String> { let m = self.m.lock().unwrap(); let (k, base) = m.get(id)?; (origin(url)? == origin(base)?).then(|| k.clone()) }
    pub fn set(&self, id: &str, key: &str, base: &str) -> Result<(), String> {
        if id.is_empty() || id.len() > 40 || !id.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-' || c == b'_') { return Err("מזהה ספק לא תקין".into()); }
        if key.chars().any(|c| c.is_control() || !c.is_ascii()) { return Err("המפתח מכיל תווים לא תקינים".into()); }
        let mut m = self.m.lock().unwrap(); if key.is_empty() { m.remove(id); } else { if !crate::proxy::allowed(base) { return Err("כתובת הספק אינה תקינה".into()); } m.insert(id.into(), (key.into(), base.into())); }
        let mut o = serde_json::Map::new(); for (k, (s, b)) in m.iter() { o.insert(k.clone(), serde_json::json!({ "key": B64.encode(seal(s.as_bytes()).ok_or("הצפנת המפתח נכשלה")?), "base": b })); }
        let e = |e: std::io::Error| format!("שמירת המפתח נכשלה: {e}"); if let Some(d) = self.path.parent() { std::fs::create_dir_all(d).map_err(e)?; } let tmp = self.path.with_extension("tmp"); write_private(&tmp, serde_json::Value::Object(o).to_string().as_bytes()).map_err(e)?; std::fs::rename(&tmp, &self.path).map_err(e)
    }
}
/// scheme and authority, compared without letter case
fn origin(url: &str) -> Option<String> { if url.contains('\\') { return None; } let (s, r) = url.split_once("://")?; let a = r.split(['/', '?', '#']).next()?; (!a.is_empty() && !a.contains('@')).then(|| format!("{s}://{a}").to_ascii_lowercase()) }
#[cfg(unix)] fn write_private(p: &std::path::Path, b: &[u8]) -> std::io::Result<()> { use std::{io::Write, os::unix::fs::OpenOptionsExt}; std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(p)?.write_all(b) }
#[cfg(not(unix))] fn write_private(p: &std::path::Path, b: &[u8]) -> std::io::Result<()> { std::fs::write(p, b) }
#[cfg(not(windows))] fn seal(b: &[u8]) -> Option<Vec<u8>> { Some(b.to_vec()) }
#[cfg(not(windows))] fn unseal(b: &[u8]) -> Option<Vec<u8>> { Some(b.to_vec()) }
#[cfg(windows)] fn seal(b: &[u8]) -> Option<Vec<u8>> { dpapi(b, true) }
#[cfg(windows)] fn unseal(b: &[u8]) -> Option<Vec<u8>> { dpapi(b, false) }
#[cfg(windows)] fn dpapi(b: &[u8], enc: bool) -> Option<Vec<u8>> {
    use windows_sys::Win32::{Foundation::LocalFree, Security::Cryptography::*}; use std::ptr::null;
    let i = CRYPT_INTEGER_BLOB { cbData: b.len() as u32, pbData: b.as_ptr() as *mut u8 }; let mut o = CRYPT_INTEGER_BLOB { cbData: 0, pbData: std::ptr::null_mut() };
    // SAFETY: the input blob outlives the call, and the output is copied before it is freed
    unsafe { let ok = if enc { CryptProtectData(&i, null(), null(), null(), null(), CRYPTPROTECT_UI_FORBIDDEN, &mut o) } else { CryptUnprotectData(&i, std::ptr::null_mut(), null(), null(), null(), CRYPTPROTECT_UI_FORBIDDEN, &mut o) }; if ok == 0 { return None; } let v = std::slice::from_raw_parts(o.pbData, o.cbData as usize).to_vec(); LocalFree(o.pbData as _); Some(v) }
}
#[cfg(test)] mod tests { use super::*;
    #[test] fn keys_only_reach_their_service() { let d = std::env::temp_dir().join(format!("soniq-test-{}", std::process::id())); let p = d.join("keys.json"); let s = Store::open(p.clone()); s.set("a", "sk-1", "https://api.a.com/v1").unwrap(); assert!(s.set("../x", "k", "https://a.com").is_err()); assert!(s.set("b", "k", "http://evil.com").is_err()); assert!(s.set("b", "k\r\nx: y", "https://b.com").is_err());
        let s = Store::open(p); for (u, ok) in [("https://api.a.com/v1/chat", true), ("https://api.a.com/v1", true), ("https://api.a.com/v2/voices", true), ("http://api.a.com/v1", false), ("https://api.a.com:8443/v1", false), ("https://api.a.com\\@evil.com/v1", false), ("https://api.a.com@evil.com/v1", false), ("https://api.a.com.evil.com/v1/x", false), ("https://evil.com/?https://api.a.com/v1/", false)] { assert_eq!(s.for_url("a", u).is_some(), ok, "{u}"); }
        s.set("a", "", "").unwrap(); assert!(s.ids().is_empty()); let _ = std::fs::remove_dir_all(d); }
}
