//! Built-in instruments.
use crate::dsp::*;
use crate::params::*;
use std::rc::Rc;

pub struct Buf { pub l: Vec<f32>, pub r: Vec<f32>, pub sr: f32 }
impl Buf { #[inline(always)] pub fn right(&self) -> &[f32] { if self.r.is_empty() { &self.l } else { &self.r } } }
/// Library recordings are kept as 16-bit audio, so a deeply sampled instrument takes half the memory.
pub struct Pcm { pub l: Vec<i16>, pub r: Vec<i16>, pub sr: f32 }
#[derive(Clone, Default)] pub enum Take { #[default] None, F(Rc<Buf>), I(Rc<Pcm>) }
impl Take { fn len(&self) -> usize { match self { Take::None => 0, Take::F(b) => b.l.len(), Take::I(b) => b.l.len() } } fn sr(&self) -> f32 { match self { Take::None => 48000.0, Take::F(b) => b.sr, Take::I(b) => b.sr } } }
trait Smp: Copy { fn f(self) -> f32; }
impl Smp for f32 { #[inline(always)] fn f(self) -> f32 { self } }
impl Smp for i16 { #[inline(always)] fn f(self) -> f32 { self as f32 * (1.0 / 32768.0) } }

pub trait Inst {
    fn on(&mut self, note: i32, vel: f32, p: &[f32]);
    fn off(&mut self, note: i32);
    fn kill(&mut self);
    /// adds into l/r
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], bpm: f32);
    fn sample(&mut self, _b: Option<Rc<Buf>>) {}
    /// further recordings that zones can point to
    /// recording number `i` of a multi-sample instrument; it may arrive while the instrument is playing
    fn part(&mut self, _i: usize, _b: Take) {}
    /// key/velocity map of a multi-sample instrument, 16 numbers per zone (see `Zone`)
    fn zones(&mut self, _z: &[f64]) {}
}

pub const DRUMS: [(i32, &str); 16] = [(36, "קיק"), (38, "סנר"), (37, "רים"), (39, "קלאפ"), (42, "היי-האט סגור"), (44, "היי-האט פדל"), (46, "היי-האט פתוח"), (49, "קראש"), (51, "רייד"), (41, "טום נמוך"), (45, "טום אמצעי"), (48, "טום גבוה"), (56, "פעמון"), (70, "מרקס"), (54, "טמבורין"), (64, "קונגה")];

pub fn catalog() -> Vec<Kind> {
    let k = |id, name, cat, desc, params| Kind { id, name, cat, desc, params };
    let w = ["סינוס", "משולש", "מסור", "ריבוע", "פולס 25%"];
    let adsr = |a: f32, d: f32, s: f32, r: f32| vec![lg("a", "Attack", 0.5, 5000.0, a, "ms"), lg("d", "Decay", 1.0, 8000.0, d, "ms"), p("s", "Sustain", 0.0, 100.0, s, "%"), lg("r", "Release", 1.0, 8000.0, r, "ms")];
    let mut poly = adsr(5.0, 300.0, 70.0, 200.0);
    poly.extend([ch("w1", "אוסצילטור 1", 2, &w), p("o1", "אוקטבה 1", -3.0, 3.0, 0.0, "st"), ch("w2", "אוסצילטור 2", 2, &w), p("o2", "אוקטבה 2", -3.0, 3.0, 0.0, "st"), p("semi2", "חצאי טון 2", -12.0, 12.0, 0.0, "st"), p("det2", "דיטיון 2", -50.0, 50.0, 7.0, "¢"),
        p("mix", "איזון 1/2", 0.0, 100.0, 50.0, "%"), p("sub", "סאב", 0.0, 100.0, 0.0, "%"), p("noise", "רעש", 0.0, 100.0, 0.0, "%"), p("uni", "יוניסון", 1.0, 7.0, 1.0, "n"), p("udet", "פריסת יוניסון", 0.0, 60.0, 14.0, "¢"), p("spread", "רוחב סטריאו", 0.0, 100.0, 60.0, "%"),
        ch("ftype", "פילטר", 0, &["מעביר נמוכים", "מעביר גבוהים", "מעביר פס"]), lg("cut", "תדר חיתוך", 30.0, 20000.0, 4000.0, "Hz"), p("res", "תהודה", 0.0, 100.0, 15.0, "%"), p("track", "מעקב מקלדת", 0.0, 100.0, 40.0, "%"), p("fenv", "מעטפת לפילטר", -100.0, 100.0, 30.0, "%"), lg("fa", "Attack פילטר", 0.5, 5000.0, 2.0, "ms"), lg("fd", "Decay פילטר", 1.0, 8000.0, 350.0, "ms"), p("fs", "Sustain פילטר", 0.0, 100.0, 20.0, "%"),
        lg("lrate", "קצב LFO", 0.05, 20.0, 5.0, "Hz"), p("lpitch", "LFO לגובה", 0.0, 100.0, 0.0, "¢"), p("lcut", "LFO לפילטר", 0.0, 100.0, 0.0, "%"), p("glide", "גלייד", 0.0, 500.0, 0.0, "ms"), p("drive", "דרייב", 0.0, 24.0, 0.0, "dB"), sw("mono", "מונופוני", false), p("gain", "עוצמה", -36.0, 12.0, -9.0, "dB")]);
    let mut fm = vec![ch("algo", "אלגוריתם", 0, &["2 זוגות", "שרשרת", "3 לאחד", "אורגן"])];
    for (i, (r, l, d)) in [(1.0, 100.0, 2500.0), (1.0, 35.0, 1200.0), (1.0, 60.0, 2000.0), (14.0, 12.0, 250.0)].into_iter().enumerate() { let n = i + 1;
        fm.push(p(&format!("r{n}"), &format!("יחס {n}"), 0.25, 16.0, r, "")); fm.push(p(&format!("l{n}"), &format!("רמה {n}"), 0.0, 100.0, l, "%")); fm.push(lg(&format!("d{n}"), &format!("דעיכה {n}"), 10.0, 12000.0, d, "ms")); }
    fm.extend([lg("a", "Attack", 0.5, 3000.0, 1.0, "ms"), p("s", "Sustain", 0.0, 100.0, 0.0, "%"), lg("r", "Release", 5.0, 6000.0, 300.0, "ms"), p("fb", "משוב", 0.0, 100.0, 0.0, "%"), p("trem", "טרמולו סטריאו", 0.0, 100.0, 0.0, "%"), p("gain", "עוצמה", -36.0, 12.0, -9.0, "dB")]);
    let mut drums = vec![ch("kit", "ערכה", 0, &["אקוסטי", "אלקטרוני 808", "האוס 909", "לו-פיי", "כלי הקשה"]), p("tune", "כיוון", -12.0, 12.0, 0.0, "st"), p("decay", "אורך", 25.0, 300.0, 100.0, "%"), p("punch", "פאנץ'", 0.0, 100.0, 40.0, "%"), p("tone", "בהירות", 0.0, 100.0, 50.0, "%"), p("width", "רוחב", 0.0, 100.0, 60.0, "%"), p("gain", "עוצמה", -36.0, 12.0, -4.0, "dB")];
    for (n, name) in DRUMS { drums.push(p(&format!("v{n}"), &format!("רמת {name}"), -48.0, 12.0, 0.0, "dB")); }
    let mut org: Vec<P> = [("16'", 80.0), ("5⅓'", 50.0), ("8'", 100.0), ("4'", 60.0), ("2⅔'", 30.0), ("2'", 40.0), ("1⅗'", 0.0), ("1⅓'", 0.0), ("1'", 20.0)].iter().enumerate().map(|(i, (n, d))| p(&format!("b{}", i + 1), &format!("מוט {n}"), 0.0, 100.0, *d, "%")).collect();
    org.extend([p("perc", "פרקשן", 0.0, 100.0, 20.0, "%"), p("click", "קליק", 0.0, 100.0, 15.0, "%"), lg("rot", "מהירות רוטור", 0.1, 9.0, 0.8, "Hz"), p("rdep", "עומק רוטור", 0.0, 100.0, 40.0, "%"), p("drive", "דרייב", 0.0, 30.0, 4.0, "dB"), p("gain", "עוצמה", -36.0, 12.0, -10.0, "dB")]);
    let mut smp = adsr(1.0, 100.0, 100.0, 80.0);
    smp.extend([p("root", "תו בסיס", 0.0, 127.0, 60.0, "n"), ch("mode", "מצב", 0, &["כרומטי", "פרוסות", "מכה שלמה"]), p("slices", "מספר פרוסות", 2.0, 64.0, 16.0, "n"), p("start", "התחלה", 0.0, 100.0, 0.0, "%"), p("end", "סוף", 0.0, 100.0, 100.0, "%"), sw("loop", "לולאה", false), p("tune", "כיוון", -24.0, 24.0, 0.0, "st"), p("fine", "כיוון עדין", -100.0, 100.0, 0.0, "¢"), lg("cut", "פילטר", 40.0, 20000.0, 20000.0, "Hz"), p("gain", "עוצמה", -36.0, 12.0, -3.0, "dB")]);
    vec![
        k("poly", "סינתיסייזר אנלוגי", "synth", "שני אוסצילטורים, יוניסון, פילטר ומעטפות. לידים, פאדים, בסים", poly),
        k("fm", "סינתיסייזר FM", "synth", "4 אופרטורים. פסנתר חשמלי, פעמונים וצלילים מתכתיים", fm),
        k("piano", "פסנתר", "keys", "מודל אדיטיבי עם אי-הרמוניות, פטישים ודעיכה טבעית", vec![p("bright", "בהירות", 0.0, 100.0, 50.0, "%"), p("hard", "קושי פטיש", 0.0, 100.0, 45.0, "%"), p("decay", "דעיכה", 20.0, 300.0, 100.0, "%"), lg("r", "Release", 20.0, 3000.0, 180.0, "ms"), p("detune", "דיטיון מיתרים", 0.0, 20.0, 2.5, "¢"), p("width", "רוחב", 0.0, 100.0, 70.0, "%"), p("gain", "עוצמה", -36.0, 12.0, -6.0, "dB")]),
        k("organ", "אורגן", "keys", "9 מוטות הרמוניים עם רוטור מסתובב", org),
        k("pluck", "מיתרי פריטה", "string", "מודל פיזיקלי של מיתר: גיטרה, עוד, נבל ובס", vec![p("decay", "דעיכה", 0.0, 100.0, 75.0, "%"), p("bright", "בהירות", 0.0, 100.0, 55.0, "%"), p("pick", "מיקום פריטה", 2.0, 50.0, 18.0, "%"), p("body", "תיבת תהודה", 0.0, 100.0, 45.0, "%"), p("dbl", "מיתר כפול", 0.0, 100.0, 0.0, "%"), lg("r", "Release", 10.0, 4000.0, 250.0, "ms"), p("oct", "אוקטבה", -2.0, 2.0, 0.0, "st"), p("gain", "עוצמה", -36.0, 12.0, -3.0, "dB")]),
        k("drums", "מכונת תופים", "drums", "16 כלים מסונתזים ב-5 ערכות, מיפוי GM", drums),
        k("multi", "כלי מוקלט", "sampler", "כלי נגינה אמיתי מספריית ההקלטות: שכבות עוצמה, דגימות מתחלפות ולופים", { let mut m = adsr(1.0, 2000.0, 100.0, 200.0); m.extend([lg("cut", "תדר חיתוך", 80.0, 20000.0, 20000.0, "Hz"), p("dyn", "רגישות לעוצמה", 0.0, 100.0, 70.0, "%"), p("bright", "עוצמה לבהירות", 0.0, 100.0, 0.0, "%"), p("tune", "כיוון", -24.0, 24.0, 0.0, "st"), p("fine", "כיוון עדין", -100.0, 100.0, 0.0, "¢"), p("vib", "ויברטו", 0.0, 60.0, 0.0, "¢"), p("vrate", "קצב ויברטו", 2.0, 9.0, 5.2, "Hz"), p("human", "אנושיות", 0.0, 100.0, 15.0, "%"), p("width", "רוחב סטריאו", 0.0, 200.0, 100.0, "%"), sw("mono", "מונופוני", false), p("gain", "עוצמה", -36.0, 12.0, -3.0, "dB")]); m }),
        k("sampler", "סמפלר", "sampler", "ניגון קובץ אודיו על המקלדת, חיתוך לפרוסות ולופים", smp),
    ]
}

pub fn make(id: &str, sr: f32) -> Option<Box<dyn Inst>> {
    Some(match id {
        "poly" => Box::new(Poly { sr, v: vec![], lfo: 0.0, rng: Rng(77), last: 60.0 }),
        "fm" => Box::new(Fm { sr, v: vec![], ph: 0.0 }),
        "piano" => Box::new(Piano { sr, v: vec![], rng: Rng(99) }),
        "organ" => Box::new(Organ { sr, v: vec![], rot: 0.0 }),
        "pluck" => Box::new(Pluck { sr, v: vec![], rng: Rng(5), body: [[Biquad::new(Coef::new(Shape::Bell, sr, 110.0, 2.5, 7.0)), Biquad::new(Coef::new(Shape::Bell, sr, 220.0, 3.0, 6.0)), Biquad::new(Coef::new(Shape::Bell, sr, 430.0, 2.0, 4.0))]; 2] }),
        "drums" => Box::new(Drums { sr, v: vec![], rng: Rng(1234) }),
        "multi" => Box::new(Multi { sr, v: vec![], b: vec![], z: vec![], rr: [0; 128], lfo: 0.0, rng: Rng(77), p: [0.0, 20000.0], play: vec![] }),
        "sampler" => Box::new(Sampler { sr, v: vec![], b: None }),
        _ => return None,
    })
}

const MAXV: usize = 32;
/// Linear-attack, exponential-decay envelope.
#[derive(Clone, Copy)] struct Env { v: f32, st: u8 }
impl Env {
    fn new() -> Self { Env { v: 0.0, st: 0 } }
    #[inline(always)] fn run(&mut self, a: f32, d: f32, s: f32, r: f32) -> f32 {
        match self.st { 0 => { self.v += a; if self.v >= 1.0 { self.v = 1.0; self.st = 1; } } 1 => self.v = s + d * (self.v - s), _ => self.v *= r } self.v }
    fn done(&self) -> bool { self.st == 2 && self.v < 1e-4 }
}
#[inline] fn etc(ms: f32, sr: f32) -> f32 { tc(ms * 0.3, sr) }
fn steal<V>(v: &mut Vec<V>) { if v.len() >= MAXV { v.remove(0); } }

// ───── subtractive ─────
struct PV { n: i32, f: f32, vel: f32, a: Env, fe: Env, ph: [[f32; 7]; 2], sub: f32, s: [[Svf; 2]; 2] }
struct Poly { sr: f32, v: Vec<PV>, lfo: f32, rng: Rng, last: f32 }
#[inline(always)] fn blep(t: f32, dt: f32) -> f32 { if t < dt { let x = t / dt; x + x - x * x - 1.0 } else if t > 1.0 - dt { let x = (t - 1.0) / dt; x * x + x + x + 1.0 } else { 0.0 } }
#[inline(always)] fn osc(w: usize, t: f32, dt: f32) -> f32 {
    match w { 0 => sin1(t), 1 => 1.0 - 4.0 * (t - 0.5).abs(), 2 => 2.0 * t - 1.0 - blep(t, dt),
        _ => { let d = if w == 3 { 0.5 } else { 0.25 }; (if t < d { 1.0 } else { -1.0 }) + blep(t, dt) - blep((t + 1.0 - d).fract(), dt) } }
}
impl Inst for Poly {
    fn on(&mut self, n: i32, vel: f32, p: &[f32]) {
        let gl = p[27] > 0.5;
        if p[29] > 0.5 { if let Some(v) = self.v.last_mut() { if v.a.st < 2 { v.n = n; v.vel = vel; self.v.drain(..self.v.len() - 1); self.last = n as f32; return; } } for v in &mut self.v { v.a.st = 2; } }
        steal(&mut self.v); let mut ph = [[0.0; 7]; 2]; for a in ph.iter_mut() { for x in a.iter_mut() { *x = self.rng.next() * 0.5 + 0.5; } }
        self.v.push(PV { n, f: if gl { self.last } else { n as f32 }, vel, a: Env::new(), fe: Env::new(), ph, sub: 0.0, s: Default::default() }); self.last = n as f32;
    }
    fn off(&mut self, n: i32) { for v in &mut self.v { if v.n == n && v.a.st < 2 { v.a.st = 2; v.fe.st = 2; } } }
    fn kill(&mut self) { self.v.clear(); }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], _: f32) {
        let sr = self.sr; let (a, d, s, rl) = (1000.0 / (p[0] * sr), etc(p[1], sr), p[2] * 0.01, etc(p[3], sr));
        let (fa, fd, fs) = (1000.0 / (p[21] * sr), etc(p[22], sr), p[23] * 0.01);
        let (w1, w2) = (p[4] as usize, p[6] as usize); let mix = p[10] * 0.01; let un = (p[13] as usize).clamp(1, 7);
        let gl = if p[27] > 0.5 { tc(p[27] * 0.4, sr / 16.0) } else { 0.0 }; let ug = 1.0 / (un as f32).sqrt();
        let g0 = db2lin(p[30]) * 0.5; let dr = db2lin(p[28]); let k = 2.0 - p[18] * 0.019; let ft = p[16] as usize; let ls = p[24] / sr; let l0 = self.lfo;
        for v in &mut self.v {
            let mut lfo = l0; let mut inc = [[0.0f32; 7]; 2]; let mut si = 0.0; let mut g = 0.0;
            for i in 0..l.len() {
                if i % 16 == 0 {
                    v.f = v.n as f32 + gl * (v.f - v.n as f32);
                    let lf = (lfo * TAU).sin(); let nn = v.f + lf * p[25] * 0.01;
                    for u in 0..un { let q = if un > 1 { (u as f32 / (un - 1) as f32 * 2.0 - 1.0) * p[14] * 0.01 } else { 0.0 };
                        inc[0][u] = (midi2hz(nn + p[5] * 12.0 + q) / sr).min(0.49); inc[1][u] = (midi2hz(nn + p[7] * 12.0 + p[8] + p[9] * 0.01 + q) / sr).min(0.49); }
                    si = midi2hz(nn - 12.0) / sr;
                    let c = p[17] * ((v.f - 60.0) / 12.0 * p[19] * 0.01 + v.fe.v * p[20] * 0.07 * (0.5 + 0.5 * v.vel) + lf * p[26] * 0.03).exp2();
                    g = Svf::g(c.clamp(20.0, 20000.0), sr);
                }
                lfo += ls;
                let e = v.a.run(a, d, s, rl); v.fe.run(fa, fd, fs, rl);
                let (mut x, mut y) = (0.0, 0.0);
                for u in 0..un {
                    let mut o = 0.0;
                    if mix < 0.999 { o += osc(w1, v.ph[0][u], inc[0][u]) * (1.0 - mix); } if mix > 0.001 { o += osc(w2, v.ph[1][u], inc[1][u]) * mix; }
                    for q in 0..2 { v.ph[q][u] += inc[q][u]; if v.ph[q][u] >= 1.0 { v.ph[q][u] -= 1.0; } }
                    let pn = if un > 1 { (u as f32 / (un - 1) as f32 - 0.5) * p[15] * 0.01 * if u & 1 == 0 { 1.0 } else { -1.0 } } else { 0.0 };
                    x += o * (1.0 - pn) * ug; y += o * (1.0 + pn) * ug;
                }
                v.sub = (v.sub + si).fract(); let c = sin1(v.sub) * p[11] * 0.01 + self.rng.next() * p[12] * 0.006; x += c; y += c;
                if dr > 1.0 { x = softclip(x * dr); y = softclip(y * dr); }
                let mut f = |c: usize, z: f32| { let t = v.s[c][0].run(z, g, k); let t = match ft { 0 => t.0, 1 => t.2, _ => t.1 * k }; let t = v.s[c][1].run(t, g, 1.5); if ft == 1 { t.2 } else { t.0 } };
                let e = e * (0.25 + 0.75 * v.vel) * g0; l[i] += f(0, x) * e; r[i] += f(1, y) * e;
            }
        }
        self.lfo = (l0 + ls * l.len() as f32).fract(); self.v.retain(|v| !v.a.done());
    }
}

// ───── FM ─────
struct FV { n: i32, vel: f32, ph: [f32; 4], e: [f32; 4], a: Env, fb: f32 }
struct Fm { sr: f32, v: Vec<FV>, ph: f32 }
impl Inst for Fm {
    fn on(&mut self, n: i32, vel: f32, _: &[f32]) { steal(&mut self.v); self.v.push(FV { n, vel, ph: [0.0; 4], e: [1.0; 4], a: Env::new(), fb: 0.0 }); }
    fn off(&mut self, n: i32) { for v in &mut self.v { if v.n == n { v.a.st = 2; } } }
    fn kill(&mut self) { self.v.clear(); }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], _: f32) {
        let sr = self.sr; let al = p[0] as usize; let a = 1000.0 / (p[13] * sr); let sus = p[14] * 0.01; let rl = etc(p[15], sr); let g = db2lin(p[18]) * 0.45; let fb = p[16] * 0.012; let p0 = self.ph;
        for v in &mut self.v {
            let f = midi2hz(v.n as f32) / sr; let kt = ((60 - v.n) as f32 / 36.0).exp2();
            let mut dc = [0.0; 4]; for o in 0..4 { dc[o] = etc(p[3 + o * 3] * 2.5 * kt, sr); }
            let bri = 0.35 + 0.65 * v.vel; let hi = (1.0 - (v.n - 72).max(0) as f32 / 60.0).max(0.2);
            let mut tp = p0;
            for i in 0..l.len() {
                let env = v.a.run(a, 1.0, 1.0, rl);
                for o in 0..4 { v.e[o] = sus + dc[o] * (v.e[o] - sus); v.ph[o] = (v.ph[o] + f * p[1 + o * 3]).fract(); }
                let lv = |o: usize| v.e[o] * p[2 + o * 3] * 0.01; let ix = |o: usize| lv(o) * bri * hi * 0.9;
                let s = |o: usize, m: f32| sin1(v.ph[o] + m);
                let y = match al {
                    0 => { let m1 = s(1, v.fb * fb) * ix(1); v.fb = m1; s(0, m1) * lv(0) + s(2, s(3, 0.0) * ix(3)) * lv(2) }
                    1 => { let d = s(3, v.fb * fb); v.fb = d; s(0, s(1, s(2, d * ix(3)) * ix(2)) * ix(1)) * lv(0) * 1.4 }
                    2 => { let d = s(3, v.fb * fb); v.fb = d; s(0, s(1, 0.0) * ix(1) + s(2, 0.0) * ix(2) + d * ix(3)) * lv(0) * 1.4 }
                    _ => (0..4).map(|o| s(o, 0.0) * lv(o)).sum::<f32>() * 0.7,
                };
                let y = y * env * (0.2 + 0.8 * v.vel) * g; let t = sin1(tp) * p[17] * 0.005; tp += 5.2 / sr;
                l[i] += y * (1.0 + t); r[i] += y * (1.0 - t);
            }
            if v.a.st < 2 && v.e.iter().all(|e| *e < 1e-4) { v.a.st = 2; }
        }
        self.ph = (p0 + 5.2 / sr * l.len() as f32).fract(); self.v.retain(|v| !v.a.done());
    }
}

// ───── piano ─────
/// 8 decaying oscillators processed in lock-step so the compiler can vectorise them.
#[derive(Clone, Copy, Default)] struct Part { c: [f32; 8], s: [f32; 8], x: [f32; 8], y: [f32; 8], a: [f32; 8], a2: [f32; 8], d: [f32; 8], d2: [f32; 8], p: [f32; 8] }
struct PnV { n: i32, vel: f32, pt: Vec<Part>, rel: bool, e: f32, t: u32, nz: Biquad, pan: f32 }
struct Piano { sr: f32, v: Vec<PnV>, rng: Rng }
impl Inst for Piano {
    fn on(&mut self, n: i32, vel: f32, p: &[f32]) {
        for v in &mut self.v { if v.n == n { v.rel = true; } }
        steal(&mut self.v);
        let f = midi2hz(n as f32); let b = 0.00022 * ((n - 49) as f32 / 14.0).exp2().clamp(0.4, 30.0); let hard = (p[1] * 0.01 * 0.6 + vel * 0.6) * (0.6 + p[0] * 0.008);
        let mut pt = vec![]; let base = 7.0 * (-(n - 40) as f32 / 22.0).exp2() * p[2] * 0.01; let mut sum = 0.0;
        for k in 1..=28 {
            let kf = k as f32; let fr = f * kf * (1.0 + b * kf * kf).sqrt(); if fr > self.sr * 0.42 || fr > 14000.0 { break; }
            let strike = (std::f32::consts::PI * kf * 0.125).sin().abs() + 0.08;
            let a = strike * (-(kf - 1.0) * (0.62 - 0.5 * hard.min(1.1)) * (0.4 + f / 900.0).min(1.5)).exp() / kf.powf(0.55);
            sum += a * a;
            let t = base / (1.0 + 0.10 * kf + fr * fr * 1.2e-7); let dt = (p[4] * 0.5 / 1200.0).exp2();
            let w = [TAU * fr / dt / self.sr, TAU * fr * dt / self.sr];
            let ph = self.rng.next() * 0.6;
            for q in 0..2 { let j = ((k - 1) * 2 + q) % 8; if j == 0 { pt.push(Part::default()); } let o: &mut Part = pt.last_mut().unwrap();
                o.c[j] = w[q].cos(); o.s[j] = w[q].sin(); o.x[j] = ph.cos(); o.y[j] = ph.sin(); o.a[j] = a * 0.72; o.a2[j] = a * 0.28; o.d[j] = (-1.0 / (t * 0.28 * self.sr)).exp(); o.d2[j] = (-1.0 / (t * self.sr)).exp(); o.p[j] = if (k & 1 == 0) ^ (q == 0) { 0.25 } else { -0.25 }; }
        }
        let nrm = 0.55 / sum.sqrt().max(0.1); for q in &mut pt { for j in 0..8 { q.a[j] *= nrm; q.a2[j] *= nrm; } }
        self.v.push(PnV { n, vel, pt, rel: false, e: 1.0, t: 0, nz: Biquad::new(Coef::new(Shape::BandPass, self.sr, (f * 2.5).clamp(180.0, 2500.0), 0.8, 0.0)), pan: ((n - 60) as f32 / 48.0).clamp(-1.0, 1.0) });
    }
    fn off(&mut self, n: i32) { for v in &mut self.v { if v.n == n { v.rel = true; } } }
    fn kill(&mut self) { self.v.clear(); }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], _: f32) {
        let g = db2lin(p[6]); let rl = etc(p[3] * 2.0, self.sr); let w = p[5] * 0.01; let nd = tc(9.0, self.sr); let sr = self.sr;
        for v in &mut self.v {
            let vg = (0.12 + 0.88 * v.vel * v.vel.sqrt()) * g; let (gl, gr) = (vg * (1.0 - v.pan * w * 0.5), vg * (1.0 + v.pan * w * 0.5));
            let ne0 = (-(v.t as f32) / (0.009 * sr)).exp(); let mut ne = ne0;
            let n = l.len(); let mut a = [0.0f32; 128]; let mut b = [0.0f32; 128];
            for q in &mut v.pt {
                let (mut ga, mut gb) = ([0.0f32; 8], [0.0f32; 8]); for j in 0..8 { ga[j] = 0.5 + q.p[j] * w; gb[j] = 0.5 - q.p[j] * w; }
                for i in 0..n { let (mut sa, mut sb) = ([0.0f32; 8], [0.0f32; 8]);
                    for j in 0..8 { let x = q.x[j] * q.c[j] - q.y[j] * q.s[j]; let y = q.y[j] * q.c[j] + q.x[j] * q.s[j]; q.x[j] = x; q.y[j] = y; let o = y * (q.a[j] + q.a2[j]); q.a[j] *= q.d[j]; q.a2[j] *= q.d2[j]; sa[j] = o * ga[j]; sb[j] = o * gb[j]; }
                    a[i] += (sa[0] + sa[4]) + (sa[1] + sa[5]) + (sa[2] + sa[6]) + (sa[3] + sa[7]); b[i] += (sb[0] + sb[4]) + (sb[1] + sb[5]) + (sb[2] + sb[6]) + (sb[3] + sb[7]); }
                for j in 0..8 { let m = 1.5 - 0.5 * (q.x[j] * q.x[j] + q.y[j] * q.y[j]); q.x[j] *= m; q.y[j] *= m; if q.a[j] < 1e-12 { q.a[j] = 0.0; } if q.a2[j] < 1e-12 { q.a2[j] = 0.0; } }
            }
            for i in 0..n {
                if v.rel { v.e *= rl; }
                let nz = if ne > 1e-4 { ne *= nd; v.nz.run(self.rng.next()) * ne * 0.5 * v.vel } else { 0.0 };
                let at = ((v.t as f32 + i as f32) / (0.0012 * sr)).min(1.0);
                l[i] += (a[i] * at + nz) * gl * v.e; r[i] += (b[i] * at + nz) * gr * v.e;
            }
            v.t = v.t.saturating_add(n as u32);
        }
        self.v.retain(|v| v.e > 1e-4 && v.pt.iter().any(|q| q.a2.iter().any(|a| *a > 1e-5)));
    }
}

// ───── organ ─────
struct OV { n: i32, ph: [f32; 9], e: Env, pc: f32, t: u32 }
struct Organ { sr: f32, v: Vec<OV>, rot: f32 }
const HR: [f32; 9] = [0.5, 1.498, 1.0, 2.0, 2.997, 4.0, 5.04, 5.993, 8.0];
impl Inst for Organ {
    fn on(&mut self, n: i32, _: f32, _: &[f32]) { steal(&mut self.v); self.v.push(OV { n, ph: [0.0; 9], e: Env::new(), pc: 1.0, t: 0 }); }
    fn off(&mut self, n: i32) { for v in &mut self.v { if v.n == n { v.e.st = 2; } } }
    fn kill(&mut self) { self.v.clear(); }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], _: f32) {
        let sr = self.sr; let mut b = [0.0f32; 128]; let n = l.len(); let (pd, rl) = (tc(180.0, sr), tc(8.0, sr)); let at = 1.0 / (0.004 * sr);
        for v in &mut self.v { let f = midi2hz(v.n as f32) / sr;
            for i in 0..n { let e = v.e.run(at, 1.0, 1.0, rl); let mut y = 0.0;
                for h in 0..9 { let mut d = f * HR[h]; if d > 0.25 { d *= 0.5; } v.ph[h] = (v.ph[h] + d).fract(); if p[h] > 0.0 { y += sin1(v.ph[h]) * p[h] * 0.01; } }
                v.pc *= pd; y += (v.ph[4] * TAU).sin() * v.pc * p[9] * 0.02;
                if v.t < 200 { y += ((v.t as f32) * 1.9).sin() * p[10] * 0.01 * (1.0 - v.t as f32 / 200.0); v.t += 1; }
                b[i] += y * e * 0.25; } }
        let (g, dr) = (db2lin(p[14]), db2lin(p[13])); let st = p[11] / sr; let dp = p[12] * 0.01;
        for i in 0..n { self.rot = (self.rot + st).fract(); let s = (self.rot * TAU).sin(); let c = (self.rot * TAU).cos(); let y = softclip(b[i] * dr) * g;
            l[i] += y * (1.0 + dp * 0.45 * s + dp * 0.1 * c); r[i] += y * (1.0 - dp * 0.45 * s + dp * 0.1 * c); }
        self.v.retain(|v| !v.e.done());
    }
}

// ───── plucked string ─────
struct KV { n: i32, d: [Delay; 2], len: [f32; 2], z: [f32; 2], ap: [f32; 2], g: f32, k: f32, rel: bool, e: f32, q: f32, pan: f32 }
struct Pluck { sr: f32, v: Vec<KV>, rng: Rng, body: [[Biquad; 3]; 2] }
impl Inst for Pluck {
    fn on(&mut self, n: i32, vel: f32, p: &[f32]) {
        for v in &mut self.v { if v.n == n { v.rel = true; } } steal(&mut self.v);
        let f = midi2hz(n as f32 + p[6] * 12.0); let len = self.sr / f; let br = (p[1] * 0.01 * 0.75 + vel * 0.25).clamp(0.02, 1.0);
        let mk = |rng: &mut Rng, ln: f32| { let m = ln as usize + 2; let mut x: Vec<f32> = (0..m).map(|_| rng.next()).collect();
            let c = 0.92 * (1.0 - br); for _ in 0..2 { let mut z = 0.0; for v in x.iter_mut() { z = *v + c * (z - *v); *v = z; } }
            let pk = ((m as f32 * p[2] * 0.01) as usize).max(1); let y: Vec<f32> = (0..m).map(|i| x[i] - x[(i + m - pk) % m]).collect();
            let mean = y.iter().sum::<f32>() / m as f32; let mx = y.iter().fold(1e-3f32, |a, b| a.max((b - mean).abs()));
            let mut d = Delay::new(m + 8); for v in y { d.push((v - mean) / mx * 0.7); } d };
        let l2 = len * (-6.0f32 / 1200.0).exp2();
        let d = [mk(&mut self.rng, len), mk(&mut self.rng, l2)]; let t60 = 0.3 * (p[0] * 0.055).exp2() * (-(n - 55) as f32 / 30.0).exp2();
        self.v.push(KV { n, d, len: [len, l2], z: [0.0; 2], ap: [0.0; 2], g: 10f32.powf(-3.0 / (f * t60)), k: 0.03 + 0.42 * (1.0 - br), rel: false, e: 1.0, q: vel, pan: ((n - 55) as f32 / 60.0).clamp(-0.5, 0.5) });
    }
    fn off(&mut self, n: i32) { for v in &mut self.v { if v.n == n { v.rel = true; } } }
    fn kill(&mut self) { self.v.clear(); }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], _: f32) {
        let g = db2lin(p[7]) * 0.7; let rl = etc(p[5], self.sr); let db = p[4] * 0.01; let bd = p[3] * 0.01; let n = l.len(); let mut o = [[0.0f32; 128]; 2];
        for v in &mut self.v { let vg = 0.15 + 0.85 * v.q; for i in 0..n { let mut y = [0.0f32; 2];
            for s in 0..if db > 0.0 { 2 } else { 1 } {
                // loop filter delay is k/(1-k)-ish; compensate so tuning stays exact
                let t = v.len[s] - v.k - 1.0; let x = v.d[s].at(t.max(1.0) as usize); let fr = t.fract();
                let c = (1.0 - fr) / (1.0 + fr); let x1 = v.d[s].at(t.max(1.0) as usize + 1); let q = c * x + x1 - c * v.ap[s]; v.ap[s] = q; let _ = x1;
                let w = (1.0 - v.k) * q + v.k * v.z[s]; v.z[s] = q; v.d[s].push(w * v.g); y[s] = q; }
            if v.rel { v.e *= rl; } let m = (y[0] + y[1] * db) * v.e * vg; o[0][i] += m * (1.0 - v.pan) - y[1] * db * 0.2 * v.e; o[1][i] += m * (1.0 + v.pan) + y[1] * db * 0.2 * v.e; }
            let q = v.d[0].at(0).abs() + v.z[0].abs(); if q < 1e-6 { v.e = v.e.min(0.5) * 0.9; } }
        for (c, x) in [l, r].into_iter().enumerate() { for i in 0..n { let d = o[c][i]; let mut y = d; for b in &mut self.body[c] { y = b.run(y); } x[i] += (d + (y - d) * bd) * g; } }
        self.v.retain(|v| v.e > 1e-4);
    }
}

// ───── drums ─────
struct DV { n: i32, t: f32, vel: f32, ph: [f32; 6], f: [Biquad; 3], pan: f32 }
struct Drums { sr: f32, v: Vec<DV>, rng: Rng }
impl Inst for Drums {
    fn on(&mut self, n: i32, vel: f32, p: &[f32]) {
        let n = match n { 35 => 36, 40 => 38, 43 => 41, 47 => 45, 50 => 48, 57 | 52 | 55 => 49, 53 | 59 => 51, 69 | 82 => 70, 62 | 63 => 64, x => x };
        if matches!(n, 42 | 44) { self.v.retain(|v| v.n != 46); } self.v.retain(|v| v.n != n || v.t < 0.002); steal(&mut self.v);
        let s = self.sr; let br = (p[4] * 0.02 - 1.0).exp2(); let c = |sh, f: f32, q, g| Biquad::new(Coef::new(sh, s, f, q, g));
        use Shape::*;
        let f = match n {
            38 => [c(HighPass, 700.0, 0.7, 0.0), c(LowPass, 9000.0 * br, 0.7, 0.0), c(Bell, 3200.0, 1.0, 4.0)],
            39 => [c(BandPass, 1300.0 * br, 1.4, 0.0), c(HighPass, 600.0, 0.7, 0.0), c(LowPass, 9000.0, 0.7, 0.0)],
            42 | 44 | 46 => [c(HighPass, 7000.0 * br.sqrt(), 0.8, 0.0), c(HighPass, 6000.0, 0.7, 0.0), c(LowPass, 16000.0, 0.7, 0.0)],
            49 | 51 => [c(HighPass, 3500.0 * br.sqrt(), 0.7, 0.0), c(Bell, 7500.0, 0.8, 4.0), c(LowPass, 15000.0, 0.7, 0.0)],
            54 | 70 => [c(HighPass, 5500.0, 0.9, 0.0), c(Bell, 8000.0, 1.5, 6.0), c(LowPass, 15000.0, 0.7, 0.0)],
            _ => [c(LowPass, 6000.0 * br, 0.7, 0.0), c(HighPass, 25.0, 0.7, 0.0), c(HighPass, 25.0, 0.7, 0.0)],
        };
        let pan = match n { 42 | 44 | 46 => 0.35, 49 => -0.5, 51 => 0.5, 41 => 0.5, 45 => 0.1, 48 => -0.35, 56 => 0.4, 70 => -0.4, 54 => -0.3, 64 => 0.3, _ => 0.0 };
        self.v.push(DV { n, t: 0.0, vel, ph: [0.0; 6], f, pan });
    }
    fn off(&mut self, _: i32) {}
    fn kill(&mut self) { self.v.clear(); }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], _: f32) {
        let kit = p[0] as usize; let tn = (p[1] / 12.0).exp2(); let dc = p[2] * 0.01; let pu = p[3] * 0.01; let g0 = db2lin(p[6]); let w = p[5] * 0.01; let dt = 1.0 / self.sr;
        const M: [f32; 6] = [2.0, 3.0, 4.16, 5.43, 6.79, 8.21];
        for v in &mut self.v {
            let lv = DRUMS.iter().position(|d| d.0 == v.n).map(|i| p[7 + i]).unwrap_or(0.0); let g = g0 * db2lin(lv) * (0.1 + 0.9 * v.vel * v.vel); let (gl, gr) = (g * (1.0 - v.pan * w), g * (1.0 + v.pan * w));
            for i in 0..l.len() {
                let t = v.t; v.t += dt; let ex = |d: f32| (-t / (d * dc)).exp(); let nz = self.rng.next();
                let mut s = |k: usize, f: f32| { v.ph[k] = (v.ph[k] + f * tn * dt).fract(); sin1(v.ph[k]) };
                let y = match v.n {
                    36 => { let (f0, sw, st, d) = [(52.0, 110.0, 0.018, 0.16), (44.0, 90.0, 0.03, 0.5), (50.0, 190.0, 0.022, 0.22), (58.0, 80.0, 0.02, 0.13), (62.0, 60.0, 0.03, 0.25)][kit.min(4)];
                        let b = s(0, f0 + sw * (-t / st).exp()) * ex(d); let c = v.f[0].run(nz) * (-t / 0.004).exp() * (0.15 + pu * 0.7); softclip((b * (1.0 + pu) + c) * 1.25) }
                    38 => { let (f0, bd, nd, nl) = [(185.0, 0.09, 0.13, 0.75), (180.0, 0.07, 0.14, 0.6), (200.0, 0.08, 0.17, 0.85), (165.0, 0.07, 0.10, 0.6), (240.0, 0.12, 0.05, 0.3)][kit.min(4)];
                        let b = (s(0, f0 * (1.0 + 0.4 * (-t / 0.01).exp())) + 0.6 * s(1, f0 * 1.78)) * ex(bd) * 0.55; let q = v.f[0].run(nz); let q = v.f[1].run(q); let q = v.f[2].run(q); softclip((b + q * nl * ex(nd) + q * pu * (-t / 0.008).exp()) * 1.3) }
                    37 => (s(0, 1700.0) * 0.6 + s(1, 480.0)) * ex(0.018) * 0.8,
                    39 => { let e = if t < 0.03 { let q = (t % 0.0105) / 0.0105; (-q * 3.5).exp() } else { (-(t - 0.03) / (0.11 * dc)).exp() }; let q = v.f[0].run(nz); let q = v.f[1].run(q); q * e * 2.6 }
                    42 | 44 | 46 => { let d = match v.n { 42 => 0.035, 44 => 0.05, _ => 0.28 }; let mut m = 0.0; for k in 0..6 { m += if s(k, 205.0 * M[k] / 2.0 * 2.0) > 0.0 { 0.16 } else { -0.16 }; }
                        let x = if kit == 1 || kit == 2 { m * 0.9 + nz * 0.15 } else { m * 0.35 + nz * 0.5 }; let q = v.f[0].run(x); let q = v.f[1].run(q); q * ex(d) * 1.1 }
                    49 | 51 => { let d = if v.n == 49 { 0.9 } else { 0.7 }; let mut m = 0.0; for k in 0..6 { m += s(k, 317.0 * M[k] * (1.0 + 0.03 * k as f32)) * 0.2; }
                        let bell = if v.n == 51 { s(5, 3100.0) * ex(0.25) * 0.25 } else { 0.0 }; let q = v.f[0].run(m * if v.n == 51 { 0.9 } else { 0.5 } + nz * if v.n == 51 { 0.15 } else { 0.5 }); let q = v.f[1].run(q); q * (ex(d) * 0.6 + ex(0.06) * 0.4) + bell }
                    41 | 45 | 48 => { let f = match v.n { 41 => 92.0, 45 => 128.0, _ => 172.0 }; let b = s(0, f * (1.0 + 0.5 * (-t / 0.03).exp())) * ex(0.22) + 0.25 * s(1, f * 1.6) * ex(0.09); b * 1.0 + v.f[0].run(nz) * (-t / 0.006).exp() * 0.3 }
                    56 => { let a = if s(0, 562.0) > 0.0 { 0.35 } else { -0.35 }; let b = if s(1, 845.0) > 0.0 { 0.35 } else { -0.35 }; v.f[0].run(a + b) * (ex(0.12) * 0.5 + ex(0.015) * 0.5) }
                    70 | 54 => { let q = v.f[0].run(nz); let q = v.f[1].run(q); let j = if v.n == 54 { s(0, 7200.0) * 0.3 * ex(0.09) } else { 0.0 }; let e = if v.n == 70 { (t / 0.012).min(1.0) * ex(0.035) } else { ex(0.08) }; q * e * 0.8 + j }
                    _ => { let f = 196.0 * ((v.n - 64) as f32 / 12.0).exp2(); s(0, f * (1.0 + 0.15 * (-t / 0.012).exp())) * ex(0.14) * 0.9 + v.f[0].run(nz) * (-t / 0.003).exp() * 0.3 }
                };
                l[i] += y * gl; r[i] += y * gr;
            }
        }
        self.v.retain(|v| v.t < 5.0 * dc);
    }
}

// ───── sampler ─────
struct SV { n: i32, pos: f64, end: f64, st: f64, rate: f64, vel: f32, e: Env, f: [Svf; 2], one: bool }
struct Sampler { sr: f32, v: Vec<SV>, b: Option<Rc<Buf>> }
impl Inst for Sampler {
    fn sample(&mut self, b: Option<Rc<Buf>>) { self.b = b; self.v.clear(); }
    fn on(&mut self, n: i32, vel: f32, p: &[f32]) {
        let Some(b) = &self.b else { return }; steal(&mut self.v);
        let len = b.l.len() as f64; let (mut s, mut e) = (len * p[7] as f64 * 0.01, len * p[8] as f64 * 0.01); let m = p[5] as usize; let tn = p[10] + p[11] * 0.01;
        let semi = if m == 1 { let c = p[6].floor() as f64; let i = (n - 36) as f64; if i < 0.0 || i >= c { return; } let w = (e - s) / c; s += w * i; e = s + w; tn } else { n as f32 - p[4] + tn };
        self.v.push(SV { n, pos: s, st: s, end: e, rate: (semi / 12.0).exp2() as f64 * (b.sr / self.sr) as f64, vel, e: Env::new(), f: Default::default(), one: m > 0 });
    }
    fn off(&mut self, n: i32) { for v in &mut self.v { if v.n == n && !v.one { v.e.st = 2; } } }
    fn kill(&mut self) { self.v.clear(); }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], _: f32) {
        let Some(b) = self.b.clone() else { return }; let sr = self.sr; let (a, d, s, rl) = (1000.0 / (p[0] * sr), etc(p[1], sr), p[2] * 0.01, etc(p[3], sr)); let g = db2lin(p[13]); let fg = Svf::g(p[12], sr); let fl = p[12] < 19500.0; let lp = p[9] > 0.5;
        let (bl, br) = (&b.l, b.right()); let last = bl.len() as i64 - 1; if last < 4 { return; }
        for v in &mut self.v { for i in 0..l.len() {
            if v.pos >= v.end - 1.0 { if lp && !v.one { v.pos = v.st + (v.pos - v.end + 1.0); } else { v.e = Env { v: 0.0, st: 2 }; break; } }
            if v.pos + v.rate * 64.0 > v.end && !(lp && !v.one) && v.e.st < 2 { v.e.st = 2; }
            let e = v.e.run(a, d, s, rl) * v.vel * g; let k = v.pos as i64; let f = (v.pos - k as f64) as f32; let at = |x: &[f32], o: i64| x[(k + o).clamp(0, last) as usize];
            let mut x = hermite(at(bl, -1), at(bl, 0), at(bl, 1), at(bl, 2), f); let mut y = hermite(at(br, -1), at(br, 0), at(br, 1), at(br, 2), f);
            if fl { x = v.f[0].run(x, fg, 1.2).0; y = v.f[1].run(y, fg, 1.2).0; }
            l[i] += x * e; r[i] += y * e; v.pos += v.rate; } }
        self.v.retain(|v| !v.e.done());
    }
}

// ───── recorded multi-sample instrument ─────
/// lokey hikey lovel hivel root tune(cents) gain start end loopStart loopEnd rrIndex rrCount choke oneshot recording release
#[derive(Clone, Copy)] struct Zone { k: (i32, i32), vl: (f32, f32), root: f32, gain: f32, st: f64, end: f64, lp: (f64, f64), rr: u32, rrn: u32, choke: i32, one: bool, tune: f32, b: usize, rel: bool }
pub const ZONE: usize = 17;
struct MV { n: i32, z: Zone, pos: f64, rate: f64, g: f32, e: Env, cut: f32, f: [Svf; 2], one: bool, dy: f32, age: usize }
struct Multi { sr: f32, v: Vec<MV>, b: Vec<Take>, z: Vec<Zone>, rr: [u32; 128], lfo: f32, rng: Rng, p: [f32; 2], play: Vec<usize> }
impl Multi {
    fn has(&self, z: &Zone) -> bool { self.b.get(z.b).map_or(false, |b| (z.st as usize) < b.len()) }
    /// zones to sound for a key; a layer whose recording has not arrived yet is covered by the nearest one that has
    fn pick(&mut self, n: i32, vm: f32, c: u32) {
        self.play.clear(); let mut gap = false; let mut best = f32::MAX;
        for (i, z) in self.z.iter().enumerate() { if z.rel || n < z.k.0 || n > z.k.1 || vm < z.vl.0 - 0.5 || vm >= z.vl.1 + 0.5 || c % z.rrn != z.rr { continue; } if self.has(z) { self.play.push(i); } else { gap = true; } }
        if !self.play.is_empty() || !gap { return; }
        let far = |z: &Zone| { let q = |a: f32, b: f32, x: f32| (a - x).max(x - b).max(0.0); q(z.vl.0, z.vl.1, vm) + q(z.k.0 as f32, z.k.1 as f32, n as f32) * 24.0 + if c % z.rrn == z.rr { 0.0 } else { 0.5 } };
        let mut k = usize::MAX; for (i, z) in self.z.iter().enumerate() { if !z.rel && !z.one && self.has(z) { let d = far(z); if d < best { best = d; k = i; } } }
        if k == usize::MAX { for (i, z) in self.z.iter().enumerate() { if !z.rel && z.one && n >= z.k.0 && n <= z.k.1 && self.has(z) { let d = far(z); if d < best { best = d; k = i; } } } }
        if k < usize::MAX { self.play.push(k); }
    }
    fn start(&mut self, z: Zone, n: i32, g: f32, semi: f32, cut: f32, dy: f32) {
        let b = &self.b[z.b]; let len = b.len() as f64; if self.v.len() >= MAXV * 2 { let k = self.v.iter().position(|v| v.e.st >= 2).unwrap_or(0); self.v.remove(k); }
        self.v.push(MV { n, z: Zone { end: z.end.min(len), lp: if z.lp.1 > z.lp.0 && z.lp.1 <= len { z.lp } else { (0.0, 0.0) }, ..z }, pos: z.st, rate: (semi / 12.0).exp2() as f64 * (b.sr() / self.sr) as f64, g, e: Env::new(), cut, f: Default::default(), one: z.one || z.rel, dy, age: 0 });
    }
}
/// render settings shared by all voices of a block
struct Blk { a: f32, d: f32, s: f32, rel: f32, g: f32, w: f32, vib: f64, sr: f32 }
fn voice<T: Smp>(v: &mut MV, bl: &[T], br: &[T], stereo: bool, q: &Blk, l: &mut [f32], r: &mut [f32]) {
    let last = bl.len() as i64 - 1; let at = |x: &[T], o: i64| x[o.clamp(0, last) as usize].f(); let hm = |x: &[T], k: i64, f: f32| hermite(at(x, k - 1), at(x, k), at(x, k + 1), at(x, k + 2), f);
    let rate = v.rate * q.vib; let lp = v.z.lp.1 > 0.0; let ll = v.z.lp.1 - v.z.lp.0; let fl = v.cut < 19500.0; let fg = Svf::g(v.cut.clamp(60.0, 19500.0), q.sr); v.age += l.len();
    for i in 0..l.len() {
        if lp { while v.pos >= v.z.lp.1 { v.pos -= ll; } } else if v.pos >= v.z.end - 1.0 { v.e = Env { v: 0.0, st: 2 }; break; }
        let mut e = v.e.run(q.a, q.d, if v.one { 1.0 } else { q.s }, q.rel) * v.g * q.g; let rem = (v.z.end - v.pos) as f32; if !lp && rem < 256.0 { e *= rem / 256.0; }
        let k = v.pos as i64; let f = (v.pos - k as f64) as f32; let mut x = hm(bl, k, f); let mut y = if stereo { hm(br, k, f) } else { x };
        if fl { x = v.f[0].run(x, fg, 1.2).0; y = if stereo { v.f[1].run(y, fg, 1.2).0 } else { x }; }
        if stereo { let (m, sd) = ((x + y) * 0.5, (x - y) * 0.5 * q.w); x = m + sd; y = m - sd; }
        l[i] += x * e; r[i] += y * e; v.pos += rate;
    }
}
impl Inst for Multi {
    fn sample(&mut self, b: Option<Rc<Buf>>) { self.b = b.into_iter().map(Take::F).collect(); self.v.clear(); }
    fn part(&mut self, i: usize, b: Take) { if i < 4096 { if self.b.len() <= i { self.b.resize(i + 1, Take::None); } self.b[i] = b; } }
    fn zones(&mut self, z: &[f64]) {
        self.v.clear(); self.z = z.chunks_exact(ZONE).map(|z| Zone { k: (z[0] as i32, z[1] as i32), vl: (z[2] as f32, z[3] as f32), root: z[4] as f32 - z[5] as f32 * 0.01, gain: z[6] as f32, st: z[7].max(0.0), end: z[8], lp: (z[9], z[10]), rr: z[11] as u32, rrn: (z[12] as u32).max(1), choke: z[13] as i32, one: z[14] > 0.5, tune: z[5] as f32 * 0.01, b: z[15].max(0.0) as usize, rel: z[16] > 0.5 }).collect();
        self.play.reserve(64); self.v.reserve(MAXV * 2);
    }
    fn on(&mut self, n: i32, vel: f32, p: &[f32]) {
        let vm = vel.clamp(0.0, 1.0) * 127.0; let c = { let c = &mut self.rr[(n & 127) as usize]; let o = *c; *c = c.wrapping_add(1); o };
        let hum = p[11] * 0.01; let mono = p[13] > 0.5; self.p = [p[7] + p[8] * 0.01, p[4]];
        // a retriggered key releases its previous voice, as a damper or a re-bow would; choke groups cut fast
        for v in &mut self.v { if !v.one && (mono || v.n == n) { v.e.st = 2; } }
        self.pick(n, vm, c);
        for i in 0..self.play.len() { let c = self.z[self.play[i]].choke; if c > 0 { for v in &mut self.v { if v.z.choke == c { v.e.st = 3; } } } }
        let cut = p[4] * ((1.0 - vel) * -p[6] * 0.04).exp2(); let q = p[5] * 0.01; let dy = 1.0 - q + q * vel.max(0.02).powf(1.3);
        for i in 0..self.play.len() {
            let z = self.z[self.play[i]]; let semi = if z.one { z.tune } else { n as f32 - z.root } + self.p[0] + self.rng.next() * hum * 0.05;
            let g = z.gain * dy * (1.0 + self.rng.next() * hum * 0.12); self.start(z, n, g, semi, cut, dy);
        }
    }
    fn off(&mut self, n: i32) {
        let mut held: Option<(f32, usize)> = None; for v in &mut self.v { if v.n == n && !v.one && v.e.st < 2 { v.e.st = 2; held = Some((v.dy, v.age)); } }
        // the mechanical sound of letting go, softer the longer the note has already decayed
        let Some((dy, age)) = held else { return }; let dy = dy * (-(age as f32) / self.sr * 0.35).exp().max(0.25); let c = self.rr[(n & 127) as usize].wrapping_sub(1);
        for i in 0..self.z.len() { let z = self.z[i]; if z.rel && n >= z.k.0 && n <= z.k.1 && c % z.rrn == z.rr && self.has(&z) { let semi = n as f32 - z.root + self.p[0]; self.start(z, n, z.gain * dy, semi, self.p[1], dy); break; } }
    }
    fn kill(&mut self) { self.v.clear(); }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], _: f32) {
        if self.v.is_empty() { return; } let sr = self.sr; self.lfo = (self.lfo + p[10] / sr * l.len() as f32).fract(); let rl = etc(p[3], sr);
        let mut q = Blk { a: (1000.0 / (p[0] * sr)).min(0.1), d: etc(p[1], sr), s: p[2] * 0.01, rel: rl, g: db2lin(p[14]), w: p[12] * 0.01, vib: ((self.lfo * std::f32::consts::TAU).sin() * p[9] / 1200.0).exp2() as f64, sr };
        for v in &mut self.v {
            q.rel = if v.e.st == 3 { etc(12.0, sr) } else { rl };
            match self.b.get(v.z.b) { Some(Take::F(b)) => voice(v, &b.l, b.right(), !b.r.is_empty(), &q, l, r), Some(Take::I(b)) => voice(v, &b.l, if b.r.is_empty() { &b.l } else { &b.r }, !b.r.is_empty(), &q, l, r), _ => v.e = Env { v: 0.0, st: 2 } }
        }
        self.v.retain(|v| !(v.e.st >= 2 && v.e.v < 1e-4));
    }
}
