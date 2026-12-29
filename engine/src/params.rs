//! Parameter metadata: the single source of truth shared by the engine, the UI and the AI tools.
#[derive(Clone)]
pub struct P { pub id: String, pub name: String, pub min: f32, pub max: f32, pub def: f32, pub unit: &'static str, pub log: bool, pub choices: Vec<&'static str> }

pub fn p(id: &str, name: &str, min: f32, max: f32, def: f32, unit: &'static str) -> P {
    P { id: id.into(), name: name.into(), min, max, def, unit, log: false, choices: vec![] }
}
pub fn lg(id: &str, name: &str, min: f32, max: f32, def: f32, unit: &'static str) -> P { P { log: true, ..p(id, name, min, max, def, unit) } }
pub fn ch(id: &str, name: &str, def: usize, c: &[&'static str]) -> P {
    P { choices: c.to_vec(), ..p(id, name, 0.0, c.len() as f32 - 1.0, def as f32, "") }
}
pub fn sw(id: &str, name: &str, def: bool) -> P { P { unit: "sw", ..p(id, name, 0.0, 1.0, def as u8 as f32, "sw") } }
impl P { pub fn stepped(&self) -> bool { !self.choices.is_empty() || self.unit == "sw" || self.unit == "st" || self.unit == "n" } }

pub struct Kind { pub id: &'static str, pub name: &'static str, pub cat: &'static str, pub desc: &'static str, pub params: Vec<P> }

fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }
pub fn to_json(ks: &[Kind]) -> String {
    let mut o = String::from("[");
    for (i, k) in ks.iter().enumerate() {
        if i > 0 { o.push(','); }
        o += &format!("{{\"id\":\"{}\",\"name\":\"{}\",\"cat\":\"{}\",\"desc\":\"{}\",\"params\":[", k.id, esc(k.name), k.cat, esc(k.desc));
        for (j, q) in k.params.iter().enumerate() {
            if j > 0 { o.push(','); }
            o += &format!("{{\"id\":\"{}\",\"name\":\"{}\",\"min\":{},\"max\":{},\"def\":{},\"unit\":\"{}\",\"log\":{},\"choices\":[{}]}}",
                q.id, esc(&q.name), q.min, q.max, q.def, q.unit, q.log, q.choices.iter().map(|c| format!("\"{}\"", esc(c))).collect::<Vec<_>>().join(","));
        }
        o += "]}";
    }
    o.push(']'); o
}
