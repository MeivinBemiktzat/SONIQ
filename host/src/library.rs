//! Recordings: from a `library` folder beside the program, else downloaded once and kept in the user's data folder.
use std::{io::Read, path::PathBuf, time::Duration};
pub struct Library { dirs: Vec<PathBuf>, cache: PathBuf, remote: String }
fn valid(f: &str) -> bool { f.strip_suffix(".opus").is_some_and(|n| (n.starts_with("i/") || n.starts_with("s/")) && n.len() < 64 && !n.contains("//") && n.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'/')) }
impl Library {
    /// the page names the exact commit its catalogue was built from
    pub fn new(html: &str, dir: Option<PathBuf>) -> Self {
        let r = html.split("name=\"soniq-library\" content=\"").nth(1).and_then(|s| s.split('"').next()).filter(|s| !s.is_empty() && s.bytes().all(|c| c.is_ascii_alphanumeric())).unwrap_or("main");
        let mut dirs: Vec<PathBuf> = dir.into_iter().collect(); if let Some(d) = std::env::current_exe().ok().and_then(|p| p.parent().map(|p| p.join("library"))) { dirs.push(d); }
        Library { dirs, cache: crate::data_dir().join("library"), remote: format!("https://raw.githubusercontent.com/MeivinBemiktzat/SONIQ/{r}/library/") }
    }
    pub fn local(&self) -> bool { self.dirs.iter().any(|d| d.join("i").is_dir()) }
    pub fn get(&self, net: &ureq::Agent, f: &str) -> Result<Vec<u8>, (u16, String)> {
        if !valid(f) { return Err((404, "not found".into())); } for d in &self.dirs { if let Ok(b) = std::fs::read(d.join(f)) { return Ok(b); } }
        // the revision is part of the name, so an updated recording is never mixed with an old catalogue
        let rev = self.remote.split('/').nth(5).unwrap_or("main"); let p = self.cache.join(rev).join(f); if let Ok(b) = std::fs::read(&p) { return Ok(b); }
        let e = |m: String| (502, format!("הורדת ההקלטה נכשלה: {m}")); let mut r = net.get(format!("{}{f}", self.remote)).config().timeout_global(Some(Duration::from_secs(300))).build().call().map_err(|x| e(x.to_string()))?; if r.status() != 200 { return Err(e(r.status().to_string())); }
        let mut b = vec![]; r.body_mut().as_reader().take(100 << 20).read_to_end(&mut b).map_err(|x| e(x.to_string()))?; if !b.starts_with(b"OggS") { return Err(e("התקבל קובץ לא תקין".into())); }
        if let Some(d) = p.parent() { let t = p.with_extension(format!("{:?}.part", std::thread::current().id()).replace(['(', ')'], "")); if std::fs::create_dir_all(d).and_then(|_| std::fs::write(&t, &b)).and_then(|_| std::fs::rename(&t, &p)).is_err() { let _ = std::fs::remove_file(&t); } } Ok(b)
    }
}
#[cfg(test)] mod tests { #[test] fn names() { for (f, ok) in [("i/steinway.opus", true), ("s/0/0ab3.opus", true), ("i/../../x.opus", false), ("/etc/passwd", false), ("i/a.txt", false), ("s//a.opus", false)] { assert_eq!(super::valid(f), ok, "{f}"); } } }
