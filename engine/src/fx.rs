//! Insert effects. Every effect is a plain struct implementing [`Fx`]; metadata lives in [`catalog`].
use crate::dsp::*;
use crate::params::*;

pub struct Ctx<'a> { pub sr: f32, pub bpm: f32, pub beat: f64, pub playing: bool, pub sc: Option<(&'a [f32], &'a [f32])> }

pub trait Fx {
    /// Recompute coefficients after a parameter change.
    fn prep(&mut self, p: &[f32], c: &Ctx);
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], c: &Ctx);
    fn latency(&self) -> usize { 0 }
    /// gain reduction in dB (positive) or another activity readout
    fn gr(&self) -> f32 { 0.0 }
}

const DIV: [&str; 12] = ["1/1", "1/2", "1/2T", "1/4.", "1/4", "1/4T", "1/8.", "1/8", "1/8T", "1/16.", "1/16", "1/32"];
const DIVB: [f32; 12] = [4.0, 2.0, 4.0 / 3.0, 1.5, 1.0, 2.0 / 3.0, 0.75, 0.5, 1.0 / 3.0, 0.375, 0.25, 0.125];
pub const NOTES: [&str; 12] = ["דו", "דו♯", "רה", "רה♯", "מי", "פה", "פה♯", "סול", "סול♯", "לה", "לה♯", "סי"];
pub const SCALES: [(&str, u16); 12] = [
    ("כרומטי", 0b1111_1111_1111), ("מז'ור", 0b1010_1011_0101), ("מינור טבעי", 0b0101_1010_1101), ("מינור הרמוני", 0b1001_1010_1101),
    ("מינור מלודי", 0b1010_1010_1101), ("אהבה רבה (פריגי דומיננטי)", 0b0101_1011_0011), ("מי שברך (דורי אוקראיני)", 0b0110_1100_1101),
    ("דורי", 0b0110_1010_1101), ("מיקסולידי", 0b0110_1011_0101), ("פריגי", 0b0101_1010_1011), ("פנטטוני מז'ור", 0b0010_1001_0101), ("פנטטוני מינור", 0b0100_1010_1001)];

pub fn catalog() -> Vec<Kind> {
    let k = |id, name, cat, desc, params| Kind { id, name, cat, desc, params };
    let bt = ["מדף נמוך", "פעמון", "מדף גבוה", "חיתוך נמוכים", "חיתוך גבוהים", "נוץ'"];
    let mut eq = vec![];
    for (i, (t, f, on)) in [(3, 30.0, 0), (0, 100.0, 1), (1, 250.0, 1), (1, 700.0, 1), (1, 1800.0, 1), (1, 4500.0, 1), (2, 10000.0, 1), (4, 19000.0, 0)].into_iter().enumerate() {
        let n = i + 1;
        eq.push(sw(&format!("on{n}"), &format!("פס {n} פעיל"), on == 1));
        eq.push(ch(&format!("type{n}"), &format!("סוג {n}"), t, &bt));
        eq.push(lg(&format!("freq{n}"), &format!("תדר {n}"), 20.0, 20000.0, f, "Hz"));
        eq.push(p(&format!("gain{n}"), &format!("הגבר {n}"), -24.0, 24.0, 0.0, "dB"));
        eq.push(lg(&format!("q{n}"), &format!("Q {n}"), 0.1, 18.0, 0.8, ""));
    }
    eq.push(p("out", "יציאה", -24.0, 24.0, 0.0, "dB"));
    let sc: Vec<&'static str> = SCALES.iter().map(|s| s.0).collect();
    vec![
        k("eq", "אקולייזר פרמטרי", "tone", "8 פסים עם תצוגת ספקטרום. עיצוב צליל וניקוי תדרים", eq),
        k("comp", "קומפרסור", "dynamics", "דחיסת טווח דינמי, כולל Sidechain חיצוני", vec![
            p("thr", "סף", -60.0, 0.0, -20.0, "dB"), lg("ratio", "יחס", 1.0, 20.0, 3.0, ":1"), lg("att", "Attack", 0.1, 200.0, 10.0, "ms"), lg("rel", "Release", 5.0, 2000.0, 120.0, "ms"),
            p("knee", "ברך", 0.0, 24.0, 6.0, "dB"), p("makeup", "פיצוי הגבר", -12.0, 24.0, 0.0, "dB"), p("mix", "מיקס", 0.0, 100.0, 100.0, "%"), lg("schp", "סינון גלאי", 20.0, 500.0, 60.0, "Hz")]),
        k("multiband", "קומפרסור רב-פסי", "dynamics", "דחיסה נפרדת לנמוכים, אמצעים וגבוהים", vec![
            lg("x1", "חיתוך נמוך", 40.0, 800.0, 160.0, "Hz"), lg("x2", "חיתוך גבוה", 1000.0, 12000.0, 3500.0, "Hz"),
            p("t1", "סף נמוכים", -60.0, 0.0, -22.0, "dB"), p("t2", "סף אמצעים", -60.0, 0.0, -22.0, "dB"), p("t3", "סף גבוהים", -60.0, 0.0, -26.0, "dB"),
            p("g1", "הגבר נמוכים", -12.0, 12.0, 0.0, "dB"), p("g2", "הגבר אמצעים", -12.0, 12.0, 0.0, "dB"), p("g3", "הגבר גבוהים", -12.0, 12.0, 0.0, "dB"),
            lg("ratio", "יחס", 1.0, 20.0, 2.5, ":1"), lg("att", "Attack", 0.5, 200.0, 15.0, "ms"), lg("rel", "Release", 10.0, 2000.0, 150.0, "ms")]),
        k("limiter", "לימיטר True Peak", "dynamics", "מגביל שיאים עם מבט קדימה. מאסטרינג והגנה מעיוות", vec![
            p("gain", "הגבר כניסה", 0.0, 24.0, 0.0, "dB"), p("ceil", "תקרה", -12.0, 0.0, -1.0, "dB"), lg("rel", "Release", 5.0, 1000.0, 80.0, "ms")]),
        k("gate", "שער רעש", "dynamics", "משתיק רעשי רקע בין משפטים או מכות", vec![
            p("thr", "סף", -80.0, 0.0, -45.0, "dB"), p("range", "עומק", 0.0, 80.0, 30.0, "dB"), lg("att", "Attack", 0.1, 50.0, 1.0, "ms"), lg("hold", "Hold", 1.0, 500.0, 60.0, "ms"), lg("rel", "Release", 5.0, 1000.0, 120.0, "ms")]),
        k("deesser", "דה-אסר", "voice", "ריכוך צלילי ש׳ וס׳ חדים בקול", vec![
            lg("freq", "תדר", 2000.0, 12000.0, 5800.0, "Hz"), p("thr", "סף", -60.0, 0.0, -30.0, "dB"), p("range", "הפחתה מרבית", 0.0, 24.0, 10.0, "dB")]),
        k("denoise", "מפחית רעשים", "voice", "ניקוי ספקטרלי מסתגל של רחש, מזגן ומאוורר בזמן אמת", vec![
            p("amount", "עוצמה", 0.0, 40.0, 14.0, "dB"), p("sens", "רגישות", 0.0, 100.0, 50.0, "%")]),
        k("leveler", "מאזן עוצמה", "voice", "רוכב על עוצמת הקול לאט ושומר על רמה אחידה. מצוין לקריינות ופודקאסט", vec![
            p("target", "עוצמת יעד", -36.0, -8.0, -20.0, "dB"), p("max", "תיקון מרבי", 0.0, 24.0, 10.0, "dB"), lg("speed", "זמן תגובה", 100.0, 4000.0, 700.0, "ms"), p("gate", "סף שתיקה", -80.0, -20.0, -48.0, "dB")]),
        k("dehum", "מסיר זמזום חשמל", "voice", "מסנן 50/60 הרץ והרמוניות", vec![
            ch("base", "תדר רשת", 0, &["50Hz", "60Hz"]), p("harm", "הרמוניות", 1.0, 8.0, 5.0, "n"), lg("q", "צרות", 5.0, 80.0, 30.0, "")]),
        k("tune", "כוונון קולי", "voice", "תיקון זיוף אוטומטי לסולם שנבחר, מעדין ועד אפקט", vec![
            ch("key", "טוניקה", 0, &NOTES), ch("scale", "סולם", 0, &sc), lg("speed", "מהירות תיקון", 1.0, 400.0, 40.0, "ms"), p("amount", "מידת תיקון", 0.0, 100.0, 100.0, "%"), p("shift", "הזזה", -12.0, 12.0, 0.0, "st")]),
        k("pitch", "מזיז גובה צליל", "voice", "הזזת גובה בזמן אמת, להרמוניות ולאפקטים", vec![
            p("semi", "חצאי טונים", -24.0, 24.0, 0.0, "st"), p("cents", "סנטים", -100.0, 100.0, 0.0, "¢"), p("mix", "מיקס", 0.0, 100.0, 100.0, "%")]),
        k("sat", "סטורציה ועיוות", "tone", "חמימות אנלוגית, טייפ, מנורה ודיסטורשן (דגימת-יתר)", vec![
            ch("mode", "אופי", 0, &["טייפ", "מנורה", "קליפר", "קיפול", "פאז"]), p("drive", "דרייב", 0.0, 48.0, 8.0, "dB"), lg("tone", "גוון", 500.0, 20000.0, 14000.0, "Hz"), p("mix", "מיקס", 0.0, 100.0, 100.0, "%"), p("out", "יציאה", -24.0, 12.0, 0.0, "dB")]),
        k("amp", "מגבר גיטרה", "tone", "הגברה, סימולציית רמקול ובקרת צליל", vec![
            p("gain", "גיין", 0.0, 60.0, 24.0, "dB"), p("bass", "בס", -12.0, 12.0, 0.0, "dB"), p("mid", "אמצע", -12.0, 12.0, 0.0, "dB"), p("treble", "גבוהים", -12.0, 12.0, 2.0, "dB"), sw("cab", "רמקול", true), p("out", "יציאה", -24.0, 12.0, -6.0, "dB")]),
        k("exciter", "אקסייטר", "tone", "הוספת ברק ונוכחות בגבוהים", vec![
            lg("freq", "תדר", 1500.0, 12000.0, 4000.0, "Hz"), p("amount", "כמות", 0.0, 100.0, 25.0, "%")]),
        k("transient", "מעצב טרנזיינטים", "dynamics", "הדגשה או ריכוך של ההתקפה והזנב", vec![
            p("att", "התקפה", -100.0, 100.0, 0.0, "%"), p("sus", "זנב", -100.0, 100.0, 0.0, "%"), p("out", "יציאה", -12.0, 12.0, 0.0, "dB")]),
        k("reverb", "ריוורב", "space", "הדהוד חללי מחדר קטן ועד היכל", vec![
            lg("decay", "דעיכה", 0.1, 20.0, 1.8, "s"), p("size", "גודל", 10.0, 200.0, 100.0, "%"), p("pre", "השהיה מקדימה", 0.0, 200.0, 15.0, "ms"), lg("damp", "ריכוך גבוהים", 800.0, 20000.0, 7000.0, "Hz"),
            lg("lowcut", "חיתוך נמוכים", 20.0, 1000.0, 180.0, "Hz"), p("mod", "תנועה", 0.0, 100.0, 25.0, "%"), p("width", "רוחב", 0.0, 100.0, 100.0, "%"), p("mix", "מיקס", 0.0, 100.0, 25.0, "%")]),
        k("delay", "דיליי", "space", "הד מסונכרן לטמפו, כולל פינג-פונג ודאקינג", vec![
            sw("sync", "סנכרון לטמפו", true), ch("div", "חלוקה", 7, &DIV), lg("time", "זמן", 1.0, 2000.0, 350.0, "ms"), p("fb", "משוב", 0.0, 98.0, 35.0, "%"), sw("ping", "פינג-פונג", true),
            lg("lc", "חיתוך נמוכים", 20.0, 2000.0, 150.0, "Hz"), lg("hc", "חיתוך גבוהים", 500.0, 20000.0, 6000.0, "Hz"), p("duck", "דאקינג", 0.0, 100.0, 0.0, "%"), p("mix", "מיקס", 0.0, 100.0, 25.0, "%")]),
        k("chorus", "כורוס / פלנג'ר", "mod", "הרחבה ותנועה", vec![
            lg("rate", "קצב", 0.02, 10.0, 0.6, "Hz"), p("depth", "עומק", 0.0, 100.0, 40.0, "%"), p("delay", "השהיה", 0.5, 30.0, 12.0, "ms"), p("fb", "משוב", -95.0, 95.0, 0.0, "%"), p("mix", "מיקס", 0.0, 100.0, 45.0, "%")]),
        k("phaser", "פייזר", "mod", "סחרור פאזה", vec![
            lg("rate", "קצב", 0.02, 10.0, 0.35, "Hz"), p("depth", "עומק", 0.0, 100.0, 70.0, "%"), lg("center", "מרכז", 200.0, 5000.0, 900.0, "Hz"), p("fb", "משוב", 0.0, 95.0, 45.0, "%"), p("mix", "מיקס", 0.0, 100.0, 50.0, "%")]),
        k("tremolo", "טרמולו / פאן אוטומטי", "mod", "תנודת עוצמה או מיקום, גם מסונכרנת", vec![
            sw("sync", "סנכרון לטמפו", true), ch("div", "חלוקה", 7, &DIV), lg("rate", "קצב", 0.05, 30.0, 4.0, "Hz"), p("depth", "עומק", 0.0, 100.0, 50.0, "%"), ch("shape", "צורה", 0, &["סינוס", "משולש", "ריבוע", "פמפום"]), p("phase", "הפרש ערוצים", 0.0, 180.0, 0.0, "°")]),
        k("filter", "פילטר יצירתי", "mod", "פילטר עם LFO ועוקב מעטפת", vec![
            ch("type", "סוג", 0, &["מעביר נמוכים", "מעביר גבוהים", "מעביר פס"]), lg("cut", "תדר חיתוך", 20.0, 20000.0, 1200.0, "Hz"), p("res", "תהודה", 0.0, 100.0, 25.0, "%"), lg("rate", "קצב LFO", 0.02, 20.0, 0.5, "Hz"), p("lfo", "עומק LFO", 0.0, 100.0, 0.0, "%"), p("env", "מעטפת", -100.0, 100.0, 0.0, "%")]),
        k("crush", "ביט-קראשר", "mod", "הורדת רזולוציה וקצב דגימה", vec![
            p("bits", "ביטים", 2.0, 16.0, 8.0, "bit"), lg("rate", "קצב דגימה", 500.0, 48000.0, 12000.0, "Hz"), p("mix", "מיקס", 0.0, 100.0, 100.0, "%")]),
        k("stereo", "כלי סטריאו", "space", "רוחב, מונו לבס, היפוך פאזה והגבר", vec![
            p("gain", "הגבר", -36.0, 24.0, 0.0, "dB"), p("width", "רוחב", 0.0, 200.0, 100.0, "%"), lg("mono", "מונו מתחת ל", 20.0, 500.0, 20.0, "Hz"), sw("invl", "היפוך פאזה שמאל", false), sw("invr", "היפוך פאזה ימין", false), sw("swap", "החלפת ערוצים", false), p("haas", "השהיית ערוץ", 0.0, 30.0, 0.0, "ms")]),
    ]
}

pub fn make(id: &str, sr: f32) -> Option<Box<dyn Fx>> {
    Some(match id {
        "eq" => Box::new(Eq { f: [[Biquad::default(); 2]; 8], on: [false; 8], out: 1.0 }),
        "comp" => Box::new(Comp { env: 0.0, hp: [Biquad::default(); 2], g: 0.0, rms: 0.0 }),
        "multiband" => Box::new(Multi { x: Default::default(), env: [0.0; 3], ap: Default::default(), g: 0.0 }),
        "limiter" => Box::new(Limiter::new(sr)),
        "gate" => Box::new(Gate { env: 0.0, g: 1.0, hold: 0.0, open: false }),
        "deesser" => Box::new(DeEss { hp: Default::default(), env: 0.0, g: 0.0 }),
        "denoise" => Box::new(Denoise { c: [DnCh::new(), DnCh::new()], fft: Fft::new(DN), win: hann(DN).iter().map(|x| x.sqrt()).collect() }),
        "leveler" => Box::new(Leveler { env: 0.0, g: 0.0, k: [KWeight::new(sr), KWeight::new(sr)] }),
        "dehum" => Box::new(DeHum { f: [[Biquad::default(); 8]; 2], n: 0 }),
        "tune" => Box::new(Tune { det: PitchDet::new(sr), s: [Splicer::new(), Splicer::new()], ratio: 1.0, tgt: 1.0, note: 0.0 }),
        "pitch" => Box::new(Pitch { s: [Splicer::new(), Splicer::new()], dry: [Delay::new(4096), Delay::new(4096)] }),
        "sat" => Box::new(Sat { os: [Os2::new(), Os2::new()], lp: Default::default(), dc: Default::default(), dry: [Delay::new(16), Delay::new(16)] }),
        "amp" => Box::new(Amp { os: [Os2::new(), Os2::new()], f: [[Biquad::default(); 7]; 2] }),
        "exciter" => Box::new(Exciter { f: Default::default() }),
        "transient" => Box::new(Transient { f: 0.0, s: 0.0, f2: 0.0, s2: 0.0 }),
        "reverb" => Box::new(Reverb::new(sr)),
        "delay" => Box::new(Echo { d: [Delay::new((sr * 8.5) as usize), Delay::new((sr * 8.5) as usize)], f: Default::default(), t: 0.0, env: 0.0 }),
        "chorus" => Box::new(Chorus { d: [Delay::new(8192), Delay::new(8192)], ph: 0.0 }),
        "phaser" => Box::new(Phaser { z: [[0.0; 8]; 2], fb: [0.0; 2], ph: 0.0 }),
        "tremolo" => Box::new(Trem { ph: 0.0, g: [1.0; 2] }),
        "filter" => Box::new(Filt { s: [[Svf::default(); 2]; 2], ph: 0.0, env: 0.0 }),
        "crush" => Box::new(Crush { ph: 0.0, h: [0.0; 2] }),
        "stereo" => Box::new(Stereo { hp: Default::default(), d: Delay::new((sr * 0.04) as usize) }),
        _ => return None,
    })
}

// ───────────── EQ ─────────────
pub struct Eq { f: [[Biquad; 2]; 8], on: [bool; 8], out: f32 }
pub fn eq_shape(t: f32) -> Shape { [Shape::LowShelf, Shape::Bell, Shape::HighShelf, Shape::HighPass, Shape::LowPass, Shape::Notch][(t as usize).min(5)] }
impl Fx for Eq {
    fn prep(&mut self, p: &[f32], c: &Ctx) {
        for b in 0..8 { let q = &p[b * 5..]; self.on[b] = q[0] > 0.5;
            let co = Coef::new(eq_shape(q[1]), c.sr, q[2], q[4], q[3]); self.f[b][0].c = co; self.f[b][1].c = co; }
        self.out = db2lin(p[40]);
    }
    fn run(&mut self, _p: &[f32], l: &mut [f32], r: &mut [f32], _c: &Ctx) {
        for b in 0..8 { if !self.on[b] { continue; }
            let [a, d] = &mut self.f[b];
            for x in l.iter_mut() { *x = a.run(*x); }
            for x in r.iter_mut() { *x = d.run(*x); } }
        if self.out != 1.0 { for x in l.iter_mut().chain(r.iter_mut()) { *x *= self.out; } }
    }
}

// ───────────── Dynamics ─────────────
#[inline(always)] fn gain_curve(over: f32, ratio: f32, knee: f32) -> f32 {
    let s = 1.0 - 1.0 / ratio;
    if knee > 0.0 && over.abs() * 2.0 < knee { let k = over + knee * 0.5; s * k * k / (2.0 * knee) } else if over > 0.0 { s * over } else { 0.0 }
}
pub struct Comp { env: f32, hp: [Biquad; 2], g: f32, rms: f32 }
impl Fx for Comp {
    fn prep(&mut self, p: &[f32], c: &Ctx) { let k = Coef::new(Shape::HighPass, c.sr, p[7], 0.707, 0.0); self.hp[0].c = k; self.hp[1].c = k; }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let (a, re, rc) = (tc(p[2], c.sr), tc(p[3], c.sr), tc(4.0, c.sr));
        let (mk, wet) = (db2lin(p[5]), p[6] * 0.01);
        let mut mx = 0.0f32;
        for i in 0..l.len() {
            let (sl, sr) = match c.sc { Some((a, b)) => (a[i], b[i]), None => (l[i], r[i]) };
            let d = self.hp[0].run(sl).abs().max(self.hp[1].run(sr).abs());
            self.rms = d * d + rc * (self.rms - d * d);
            let lvl = lin2db(d.max(self.rms.sqrt() * 1.2));
            let t = gain_curve(lvl - p[0], p[1], p[4]);
            let k = if t > self.env { a } else { re };
            self.env = t + k * (self.env - t);
            let g = 1.0 - wet + db2lin(-self.env) * mk * wet;
            l[i] *= g; r[i] *= g; mx = mx.max(self.env);
        }
        self.g = mx;
    }
    fn gr(&self) -> f32 { self.g }
}
#[derive(Default)] struct Lr4 { lp: [[Biquad; 2]; 2], hp: [[Biquad; 2]; 2] }
impl Lr4 {
    fn set(&mut self, sr: f32, f: f32) { let (a, b) = (Coef::new(Shape::LowPass, sr, f, 0.7071, 0.0), Coef::new(Shape::HighPass, sr, f, 0.7071, 0.0));
        for c in 0..2 { for s in 0..2 { self.lp[c][s].c = a; self.hp[c][s].c = b; } } }
    #[inline(always)] fn run(&mut self, c: usize, x: f32) -> (f32, f32) {
        let a = self.lp[c][0].run(x); let a = self.lp[c][1].run(a); let b = self.hp[c][0].run(x); let b = self.hp[c][1].run(b); (a, b) }
}
pub struct Multi { x: [Lr4; 2], env: [f32; 3], ap: [Biquad; 2], g: f32 }
impl Fx for Multi {
    fn prep(&mut self, p: &[f32], c: &Ctx) { self.x[0].set(c.sr, p[0]); self.x[1].set(c.sr, p[1]); let k = Coef::new(Shape::AllPass, c.sr, p[1], 0.7071, 0.0); self.ap[0].c = k; self.ap[1].c = k; }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let (a, re) = (tc(p[9], c.sr), tc(p[10], c.sr));
        let mk = [db2lin(p[5]), db2lin(p[6]), db2lin(p[7])];
        self.g = 0.0;
        for i in 0..l.len() {
            let mut b = [[0.0f32; 2]; 3];
            for (ch, x) in [(0, l[i]), (1, r[i])] {
                let (lo, hi) = self.x[0].run(ch, x); let (m, h) = self.x[1].run(ch, hi);
                b[0][ch] = self.ap[ch].run(lo); b[1][ch] = m; b[2][ch] = h;
            }
            let (mut ol, mut or) = (0.0, 0.0);
            for k in 0..3 {
                let t = gain_curve(lin2db(b[k][0].abs().max(b[k][1].abs())) - p[2 + k], p[8], 6.0);
                let q = if t > self.env[k] { a } else { re };
                self.env[k] = t + q * (self.env[k] - t);
                let g = db2lin(-self.env[k]) * mk[k]; ol += b[k][0] * g; or += b[k][1] * g;
                self.g = self.g.max(self.env[k]);
            }
            l[i] = ol; r[i] = or;
        }
    }
    fn gr(&self) -> f32 { self.g }
}
pub struct Limiter { d: [Delay; 2], h: [[f32; 4]; 2], la: usize, q: std::collections::VecDeque<(u64, f32)>, t: u64, rel: f32, sum: f64, box_: Delay, g: f32 }
impl Limiter {
    pub fn new(sr: f32) -> Self { let la = (sr * 0.004) as usize; let mut b = Delay::new(la + 8); for _ in 0..b.len() { b.push(1.0); }
        Limiter { d: [Delay::new(la + 8), Delay::new(la + 8)], h: [[0.0; 4]; 2], la, q: Default::default(), t: 0, rel: 1.0, sum: la as f64, box_: b, g: 0.0 } }
}
impl Fx for Limiter {
    fn prep(&mut self, _: &[f32], _: &Ctx) {}
    fn latency(&self) -> usize { self.la + 2 }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let (gin, ceil, rel) = (db2lin(p[0]), db2lin(p[1]), tc(p[2], c.sr));
        let mut mn = 1.0f32;
        for i in 0..l.len() {
            let x = [l[i] * gin, r[i] * gin];
            let mut pk = 0.0f32;
            for c in 0..2 { let h = &mut self.h[c]; h[0] = h[1]; h[1] = h[2]; h[2] = h[3]; h[3] = x[c];
                pk = pk.max(h[1].abs()).max(h[2].abs()); if pk > ceil * 0.6 { for f in [0.25, 0.5, 0.75] { pk = pk.max(isp(h, f).abs()); } }
                self.d[c].push(x[c]); }
            // minimum required gain over the look-ahead window (monotonic queue)
            let need = if pk > ceil { ceil / pk } else { 1.0 };
            while self.q.back().map_or(false, |b| b.1 >= need) { self.q.pop_back(); }
            self.q.push_back((self.t, need));
            while self.q.front().unwrap().0 + (self.la as u64) < self.t { self.q.pop_front(); }
            self.t += 1;
            let m = self.q.front().unwrap().1;
            self.rel = if m < self.rel { m } else { m + rel * (self.rel - m) };
            // box smoothing guarantees the gain has fully arrived when the peak leaves the delay
            self.box_.push(self.rel);
            self.sum += (self.rel - self.box_.at(self.la)) as f64;
            let g = (self.sum / self.la as f64) as f32;
            mn = mn.min(g);
            l[i] = (self.d[0].at(self.la + 2) * g).clamp(-ceil, ceil);
            r[i] = (self.d[1].at(self.la + 2) * g).clamp(-ceil, ceil);
        }
        self.g = -lin2db(mn).min(0.0);
    }
    fn gr(&self) -> f32 { self.g }
}
pub struct Gate { env: f32, g: f32, hold: f32, open: bool }
impl Fx for Gate {
    fn prep(&mut self, _: &[f32], _: &Ctx) {}
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let (a, re, d) = (tc(p[2], c.sr), tc(p[4], c.sr), tc(8.0, c.sr));
        let floor = db2lin(-p[1]); let (on, off) = (db2lin(p[0]), db2lin(p[0] - 5.0));
        for i in 0..l.len() {
            let x = match c.sc { Some((a, b)) => a[i].abs().max(b[i].abs()), None => l[i].abs().max(r[i].abs()) };
            self.env = if x > self.env { x } else { x + d * (self.env - x) };
            if self.env > on { self.open = true; self.hold = p[3] * 0.001 * c.sr; }
            else if self.env < off { if self.hold > 0.0 { self.hold -= 1.0 } else { self.open = false } }
            let t = if self.open { 1.0 } else { floor };
            self.g = t + (if t > self.g { a } else { re }) * (self.g - t);
            l[i] *= self.g; r[i] *= self.g;
        }
    }
    fn gr(&self) -> f32 { -lin2db(self.g) }
}
pub struct DeEss { hp: [Biquad; 2], env: f32, g: f32 }
impl Fx for DeEss {
    fn prep(&mut self, p: &[f32], c: &Ctx) { let k = Coef::new(Shape::HighPass, c.sr, p[0], 0.707, 0.0); self.hp[0].c = k; self.hp[1].c = k; }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let (a, re) = (tc(0.8, c.sr), tc(60.0, c.sr)); self.g = 0.0;
        for i in 0..l.len() {
            let (a1, b1) = (self.hp[0].run(l[i]), self.hp[1].run(r[i]));
            let t = ((lin2db(a1.abs().max(b1.abs())) - p[1]) * 0.8).clamp(0.0, p[2]);
            self.env = t + (if t > self.env { a } else { re }) * (self.env - t);
            let g = 1.0 - db2lin(-self.env);
            l[i] -= a1 * g; r[i] -= b1 * g; self.g = self.g.max(self.env);
        }
    }
    fn gr(&self) -> f32 { self.g }
}
pub struct Leveler { env: f32, g: f32, k: [KWeight; 2] }
impl Fx for Leveler {
    fn prep(&mut self, _: &[f32], _: &Ctx) {}
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let (d, s) = (tc(300.0, c.sr), tc(p[2], c.sr));
        for i in 0..l.len() {
            let (a, b) = (self.k[0].run(l[i]), self.k[1].run(r[i]));
            let e = (a * a + b * b) * 0.5; self.env = e + d * (self.env - e);
            let lv = 10.0 * self.env.max(1e-12).log10();
            if lv > p[3] { let t = (p[0] - lv).clamp(-p[1], p[1]); self.g = t + s * (self.g - t); }
            let g = db2lin(self.g); l[i] *= g; r[i] *= g;
        }
    }
    fn gr(&self) -> f32 { -self.g }
}
pub struct Transient { f: f32, s: f32, f2: f32, s2: f32 }
impl Fx for Transient {
    fn prep(&mut self, _: &[f32], _: &Ctx) {}
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let (fa, sa, rl, r2) = (tc(0.5, c.sr), tc(20.0, c.sr), tc(60.0, c.sr), tc(500.0, c.sr)); let o = db2lin(p[2]);
        for i in 0..l.len() {
            let x = l[i].abs().max(r[i].abs());
            let f = |e: f32, a: f32, r: f32| x + (if x > e { a } else { r }) * (e - x);
            self.f = f(self.f, fa, rl); self.s = f(self.s, sa, rl); self.f2 = f(self.f2, fa, rl); self.s2 = f(self.s2, fa, r2);
            let a = (lin2db(self.f + 1e-5) - lin2db(self.s + 1e-5)).clamp(0.0, 18.0) * p[0] * 0.01;
            let s = (lin2db(self.s2 + 1e-5) - lin2db(self.f2 + 1e-5)).clamp(0.0, 18.0) * p[1] * 0.01;
            let g = db2lin((a + s).clamp(-30.0, 18.0)) * o; l[i] *= g; r[i] *= g;
        }
    }
}

// ───────────── Spectral denoiser ─────────────
const DN: usize = 2048; const HOP: usize = 512;
struct DnCh { inp: Vec<f32>, out: Vec<f32>, n: usize, pw: Vec<f32>, m0: Vec<f32>, m1: Vec<f32>, g: Vec<f32>, prev: Vec<f32>, cnt: usize, warm: usize }
impl DnCh { fn new() -> Self { let h = DN / 2 + 1; DnCh { inp: vec![0.0; DN], out: vec![0.0; DN * 2], n: 0, pw: vec![0.0; h], m0: vec![1e9; h], m1: vec![1e9; h], g: vec![1.0; h], prev: vec![0.0; h], cnt: 0, warm: 0 } } }
pub struct Denoise { c: [DnCh; 2], fft: Fft, win: Vec<f32> }
impl Fx for Denoise {
    fn prep(&mut self, _: &[f32], _: &Ctx) {}
    fn latency(&self) -> usize { DN }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], _c: &Ctx) {
        let floor = db2lin(-p[0]); let bias = 1.5 + p[1] * 0.05;
        for (c, x) in self.c.iter_mut().zip([l, r]) {
            for v in x.iter_mut() {
                let k = c.n; c.inp[DN - HOP + k] = *v; *v = c.out[k]; c.n += 1;
                if c.n < HOP { continue; }
                c.n = 0;
                let mut re: Vec<f32> = c.inp.iter().zip(&self.win).map(|(a, b)| a * b).collect(); let mut im = vec![0.0; DN];
                self.fft.run(&mut re, &mut im, false);
                let first = c.warm == 0; let energy: f32 = re.iter().map(|x| x.abs()).sum();
                if energy > 1e-6 { c.warm += 1; c.cnt += 1; }
                let silent = energy <= 1e-6; if silent { c.warm = 0; } let settling = c.warm < 8;
                for b in 0..=DN / 2 {
                    let pw = re[b] * re[b] + im[b] * im[b];
                    c.pw[b] = if first && !silent { pw } else { 0.8 * c.pw[b] + 0.2 * pw };
                    if settling && !silent { c.m0[b] = c.pw[b]; c.m1[b] = c.pw[b]; } else if !silent { c.m0[b] = c.m0[b].min(c.pw[b]); c.m1[b] = c.m1[b].min(c.pw[b]); }
                    let nz = c.m0[b] * bias;
                    let post = pw / (nz + 1e-12);
                    // decision-directed a-priori SNR keeps musical noise down
                    let pri = 0.94 * c.prev[b] + 0.06 * (post - 1.0).max(0.0);
                    let g = (pri / (1.0 + pri)).max(floor);
                    c.prev[b] = g * g * post;
                    c.g[b] = if g > c.g[b] { g * 0.7 + c.g[b] * 0.3 } else { g * 0.35 + c.g[b] * 0.65 };
                }
                if c.cnt > 140 { c.cnt = 0; std::mem::swap(&mut c.m0, &mut c.m1); let pw = &c.pw; c.m1.iter_mut().zip(pw).for_each(|(m, p)| *m = *p); }
                for b in 0..=DN / 2 {
                    let g = if b > 0 && b < DN / 2 { (c.g[b - 1] + 2.0 * c.g[b] + c.g[b + 1]) * 0.25 } else { c.g[b] };
                    re[b] *= g; im[b] *= g; if b > 0 && b < DN / 2 { re[DN - b] *= g; im[DN - b] *= g; }
                }
                self.fft.run(&mut re, &mut im, true);
                c.out.copy_within(HOP.., 0); let e = c.out.len(); c.out[e - HOP..].iter_mut().for_each(|x| *x = 0.0);
                for i in 0..DN { c.out[i] += re[i] * self.win[i] * 0.5; }
                c.inp.copy_within(HOP.., 0);
            }
        }
    }
}
pub struct DeHum { f: [[Biquad; 8]; 2], n: usize }
impl Fx for DeHum {
    fn prep(&mut self, p: &[f32], c: &Ctx) { let b = if p[0] < 0.5 { 50.0 } else { 60.0 }; self.n = p[1] as usize;
        for h in 0..self.n.min(8) { let k = Coef::new(Shape::Notch, c.sr, b * (h + 1) as f32, p[2], 0.0); self.f[0][h].c = k; self.f[1][h].c = k; } }
    fn run(&mut self, _: &[f32], l: &mut [f32], r: &mut [f32], _: &Ctx) {
        for h in 0..self.n.min(8) { for x in l.iter_mut() { *x = self.f[0][h].run(*x); } for x in r.iter_mut() { *x = self.f[1][h].run(*x); } } }
}

// ───────────── Pitch ─────────────
/// Monophonic pitch detector (YIN on a 4x decimated signal).
pub struct PitchDet { lp: [Biquad; 2], buf: Vec<f32>, w: usize, dec: usize, since: usize, sr: f32, pub period: f32, pub conf: f32 }
impl PitchDet {
    pub fn new(sr: f32) -> Self { let c = Coef::new(Shape::LowPass, sr, sr * 0.09, 0.707, 0.0); PitchDet { lp: [Biquad::new(c); 2], buf: vec![0.0; 1024], w: 0, dec: 0, since: 0, sr, period: 0.0, conf: 0.0 } }
    #[inline] pub fn push(&mut self, x: f32) -> bool {
        let y = self.lp[0].run(x); let y = self.lp[1].run(y);
        self.dec += 1; if self.dec < 4 { return false; } self.dec = 0;
        self.buf[self.w] = y; self.w = (self.w + 1) & 1023; self.since += 1;
        if self.since >= 64 { self.since = 0; self.detect(); return true; } false
    }
    fn detect(&mut self) {
        const W: usize = 340; let sr = self.sr / 4.0;
        let (lo, hi) = ((sr / 1000.0) as usize, (sr / 65.0) as usize);
        let base = self.w + 1024 - (W + hi + 2);
        let mut s = [0.0f32; 1024]; let n = (W + hi + 2).min(1023);
        for i in 0..n { s[i] = self.buf[(base + i) & 1023]; }
        let e: f32 = s[..n].iter().map(|x| x * x).sum::<f32>() / n as f32;
        if e < 1e-7 { self.conf = 0.0; return; }
        let mut d = [1.0f32; 256]; let mut run = 0.0; let hi = hi.min(250);
        for t in 1..=hi { let mut a = 0.0; for i in 0..W { let x = s[i] - s[i + t]; a += x * x; } run += a; d[t] = if run > 0.0 { a * t as f32 / run } else { 1.0 }; }
        let mut best = 0; let mut t = lo.max(2);
        while t < hi { if d[t] < 0.15 { while t + 1 < hi && d[t + 1] < d[t] { t += 1; } best = t; break; } t += 1; }
        if best == 0 { let mut m = 1.0; for t in lo.max(2)..hi { if d[t] < m { m = d[t]; best = t; } } }
        if best == 0 { self.conf = 0.0; return; }
        let (a, b, c) = (d[best - 1], d[best], d[best + 1]);
        let den = a - 2.0 * b + c; let off = if den.abs() > 1e-9 { 0.5 * (a - c) / den } else { 0.0 };
        self.period = (best as f32 + off.clamp(-0.5, 0.5)) * 4.0; self.conf = 1.0 - b;
    }
    pub fn hz(&self) -> f32 { if self.period > 0.0 { self.sr / self.period } else { 0.0 } }
}
const SPL: f32 = 1200.0;
/// Delay-line pitch shifter that splices whole periods (or best-correlated offsets for polyphonic input).
struct Splicer { d: Delay, pos: f32, alt: f32, fade: f32, step: f32 }
impl Splicer {
    fn new() -> Self { Splicer { d: Delay::new(8192), pos: SPL, alt: 0.0, fade: 0.0, step: 0.0 } }
    /// samples to jump; `dir` +1 = further back in time
    fn search(&self, dir: f32) -> f32 {
        let (mut best, mut bj) = (-1e9f32, 700.0f32); let p = self.pos as usize; let mut j = 380usize;
        while j < 1000 {
            let q = if dir > 0.0 { p + j } else { p.saturating_sub(j).max(2) };
            let (mut c, mut e) = (0.0, 1e-9); let mut i = 0;
            while i < 512 { let (a, b) = (self.d.at(p + i), self.d.at(q + i)); c += a * b; e += b * b; i += 4; }
            let s = c / e.sqrt(); if s > best { best = s; bj = j as f32; } j += 3;
        }
        bj
    }
    #[inline(always)] fn needs(&self, period: f32) -> f32 { if self.fade > 0.0 { return 0.0; } let e = self.pos - SPL; if e < -period * 0.5 - 2.0 { 1.0 } else if e > period * 0.5 + 2.0 { -1.0 } else { 0.0 } }
    #[inline(always)] fn jump(&mut self, by: f32, len: f32) { self.alt = self.pos; self.pos += by; self.fade = 1.0; self.step = 1.0 / len; }
    #[inline(always)] fn run(&mut self, x: f32, ratio: f32) -> f32 {
        self.d.push(x); self.pos += 1.0 - ratio;
        let mut y = self.d.cubic(self.pos);
        if self.fade > 0.0 { self.alt += 1.0 - ratio; let o = self.d.cubic(self.alt.max(1.0)); y += (o - y) * self.fade; self.fade -= self.step; }
        y
    }
}
pub struct Tune { det: PitchDet, s: [Splicer; 2], ratio: f32, tgt: f32, note: f32 }
impl Fx for Tune {
    fn prep(&mut self, _: &[f32], _: &Ctx) {}
    fn latency(&self) -> usize { SPL as usize }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let sm = tc(p[2], c.sr); let mask = SCALES[(p[1] as usize).min(11)].1; let key = p[0] as i32; let sh = (p[4] / 12.0).exp2();
        for i in 0..l.len() {
            if self.det.push((l[i] + r[i]) * 0.5) {
                if self.det.conf > 0.75 {
                    let m = 69.0 + 12.0 * (self.det.hz() / 440.0).log2();
                    let (mut b, mut bd) = (m, 99.0);
                    for n in (m as i32 - 3)..=(m as i32 + 4) { if mask >> ((n - key).rem_euclid(12)) & 1 == 1 { let mut d = (n as f32 - m).abs(); if n as f32 == self.note { d -= 0.15; } if d < bd { bd = d; b = n as f32; } } }
                    self.note = b; self.tgt = ((b - m) * p[3] * 0.01 / 12.0).exp2();
                } else { self.tgt = 1.0; }
            }
            self.ratio = self.tgt + sm * (self.ratio - self.tgt);
            let rt = self.ratio * sh;
            let per = if self.det.conf > 0.6 && self.det.period > 40.0 { self.det.period } else { 400.0 };
            let n = self.s[0].needs(per);
            if n != 0.0 { let ln = (per * 0.8).clamp(64.0, 400.0); for s in &mut self.s { s.jump(n * per, ln); } }
            l[i] = self.s[0].run(l[i], rt); r[i] = self.s[1].run(r[i], rt);
        }
    }
    fn gr(&self) -> f32 { 12.0 * self.ratio.log2() }
}
pub struct Pitch { s: [Splicer; 2], dry: [Delay; 2] }
impl Fx for Pitch {
    fn prep(&mut self, _: &[f32], _: &Ctx) {}
    fn latency(&self) -> usize { SPL as usize }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], _: &Ctx) {
        let rt = ((p[0] + p[1] * 0.01) / 12.0).exp2(); let m = p[2] * 0.01;
        for i in 0..l.len() {
            let n = self.s[0].needs(700.0);
            if n != 0.0 { let j = self.s[0].search(n); let ln = (300.0 / (1.0 - rt).abs().max(0.3)).min(500.0); for s in &mut self.s { s.jump(n * j, ln); } }
            for (c, x) in [&mut l[i], &mut r[i]].into_iter().enumerate() { self.dry[c].push(*x); let d = self.dry[c].at(SPL as usize); let w = self.s[c].run(*x, rt); *x = d + (w - d) * m; }
        }
    }
}

// ───────────── Saturation ─────────────
/// 2x oversampler with a short half-band FIR.
struct Os2 { u: [f32; 16], d: [f32; 32], ui: usize, di: usize }
/// group delay of the oversampler in samples
const OSL: usize = 11;
const HB: [f32; 8] = [-0.00576, 0.01468, -0.03249, 0.0686, -0.1583, 0.6133, 0.0, 0.0];
impl Os2 {
    fn new() -> Self { Os2 { u: [0.0; 16], d: [0.0; 32], ui: 0, di: 0 } }
    #[inline(always)] fn run(&mut self, x: f32, f: impl Fn(f32) -> f32) -> f32 {
        self.ui = (self.ui + 1) & 15; self.u[self.ui] = x;
        let u = |k: usize| self.u[self.ui.wrapping_sub(k) & 15];
        // even phase = pure delay, odd phase = FIR
        let mut odd = 0.0; for k in 0..6 { odd += HB[k] * (u(k) + u(11 - k)); }
        let (a, b) = (f(u(6)), f(odd));
        self.di = (self.di + 1) & 31; self.d[self.di] = a; self.di = (self.di + 1) & 31; self.d[self.di] = b;
        let d = |k: usize| self.d[self.di.wrapping_sub(k) & 31];
        let mut o = d(11) * 0.5; for k in 0..6 { o += 0.5 * HB[k] * (d(k * 2) + d(22 - k * 2)); }
        o
    }
}
#[inline(always)] fn shape(m: usize, x: f32) -> f32 {
    match m {
        0 => softclip(x * 0.9) * 1.05,
        1 => { let y = softclip(x + 0.18) - 0.1786; if y > 0.0 { y } else { y * 0.92 } }
        2 => x.clamp(-1.0, 1.0),
        3 => (x * 1.2).sin(),
        _ => x.signum() * (1.0 - (-x.abs() * 1.8).exp()),
    }
}
pub struct Sat { os: [Os2; 2], lp: [Biquad; 2], dc: [Biquad; 2], dry: [Delay; 2] }
impl Fx for Sat {
    fn latency(&self) -> usize { OSL }
    fn prep(&mut self, p: &[f32], c: &Ctx) { let k = Coef::new(Shape::LowPass, c.sr, p[2], 0.6, 0.0); let d = Coef::new(Shape::HighPass, c.sr, 12.0, 0.707, 0.0); for i in 0..2 { self.lp[i].c = k; self.dc[i].c = d; } }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], _: &Ctx) {
        let (m, d, w, o) = (p[0] as usize, db2lin(p[1]), p[3] * 0.01, db2lin(p[4])); let comp = db2lin(-p[1] * 0.55);
        for (c, x) in [l, r].into_iter().enumerate() { for v in x.iter_mut() {
            let y = self.os[c].run(*v * d, |x| shape(m, x)) * comp; let y = self.lp[c].run(y); let y = self.dc[c].run(y);
            self.dry[c].push(*v); *v = (self.dry[c].at(OSL) * (1.0 - w) + y * w) * o; } }
    }
}
pub struct Amp { os: [Os2; 2], f: [[Biquad; 7]; 2] }
impl Fx for Amp {
    fn latency(&self) -> usize { OSL }
    fn prep(&mut self, p: &[f32], c: &Ctx) { let s = c.sr;
        let k = [Coef::new(Shape::HighPass, s, 90.0, 0.7, 0.0), Coef::new(Shape::LowShelf, s, 140.0, 0.7, p[1]), Coef::new(Shape::Bell, s, 650.0, 0.6, p[2]), Coef::new(Shape::HighShelf, s, 2800.0, 0.7, p[3]),
            Coef::new(Shape::LowPass, s, 4800.0, 0.8, 0.0), Coef::new(Shape::Bell, s, 2600.0, 1.2, 4.0), Coef::new(Shape::LowPass, s, 6200.0, 0.7, 0.0)];
        for c in 0..2 { for i in 0..7 { self.f[c][i].c = k[i]; } } }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], _: &Ctx) {
        let (g, o) = (db2lin(p[0]), db2lin(p[5])); let cab = p[4] > 0.5;
        for (c, x) in [l, r].into_iter().enumerate() { for v in x.iter_mut() {
            let y = self.f[c][0].run(*v * g); let y = self.os[c].run(y, |x| shape(1, shape(4, x) * 1.4));
            let y = self.f[c][1].run(y); let y = self.f[c][2].run(y); let mut y = self.f[c][3].run(y);
            if cab { y = self.f[c][4].run(y); y = self.f[c][5].run(y); y = self.f[c][6].run(y); }
            *v = y * o; } }
    }
}
pub struct Exciter { f: [Biquad; 4] }
impl Fx for Exciter {
    fn prep(&mut self, p: &[f32], c: &Ctx) { let k = Coef::new(Shape::HighPass, c.sr, p[0], 0.707, 0.0); for f in &mut self.f { f.c = k; } }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], _: &Ctx) { let a = p[1] * 0.012;
        for (c, x) in [l, r].into_iter().enumerate() { for v in x.iter_mut() { let h = self.f[c].run(*v); let e = self.f[c + 2].run(shape(1, h * 5.0)); *v += e * a * 0.5; } } }
}
pub struct Crush { ph: f32, h: [f32; 2] }
impl Fx for Crush {
    fn prep(&mut self, _: &[f32], _: &Ctx) {}
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], c: &Ctx) { let q = (p[0] - 1.0).exp2(); let st = (p[1] / c.sr).min(1.0); let m = p[2] * 0.01;
        for i in 0..l.len() { self.ph += st; if self.ph >= 1.0 { self.ph -= 1.0; self.h = [(l[i] * q).round() / q, (r[i] * q).round() / q]; }
            l[i] += (self.h[0] - l[i]) * m; r[i] += (self.h[1] - r[i]) * m; } }
}

// ───────────── Space ─────────────
pub struct Reverb { pre: [Delay; 2], ap: Vec<Delay>, d: Vec<Delay>, z: [f32; 8], len: [f32; 8], g: [f32; 8], hp: [Biquad; 2], ph: f32, k: f32 }
const RL: [f32; 8] = [1123.0, 1289.0, 1493.0, 1699.0, 1931.0, 2203.0, 2477.0, 2767.0];
const AL: [usize; 8] = [142, 107, 379, 277, 149, 113, 367, 283];
impl Reverb { fn new(sr: f32) -> Self { let s = sr / 48000.0; Reverb { pre: [Delay::new((sr * 0.22) as usize), Delay::new((sr * 0.22) as usize)], ap: AL.iter().map(|n| Delay::new((*n as f32 * s) as usize + 4)).collect(),
    d: RL.iter().map(|n| Delay::new((*n * s * 2.1) as usize + 64)).collect(), z: [0.0; 8], len: RL, g: [0.5; 8], hp: Default::default(), ph: 0.0, k: 0.5 } } }
impl Fx for Reverb {
    fn prep(&mut self, p: &[f32], c: &Ctx) { let s = c.sr / 48000.0 * p[1] * 0.01;
        for i in 0..8 { self.len[i] = RL[i] * s; self.g[i] = 10f32.powf(-3.0 * self.len[i] / (c.sr * p[0])); }
        self.k = (-TAU * p[3] / c.sr).exp(); let h = Coef::new(Shape::HighPass, c.sr, p[4], 0.707, 0.0); self.hp[0].c = h; self.hp[1].c = h; }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let s = c.sr / 48000.0; let pre = (p[2] * 0.001 * c.sr) as usize; let md = p[5] * 0.12 * s; let w = p[6] * 0.01; let m = p[7] * 0.01; let dph = 0.7 / c.sr;
        // equal-power-ish dry/wet so 100% is a pure send return
        let (dg, wg) = ((1.0 - m).min(0.5) * 2.0, m.min(0.5) * 2.0);
        let (dg, wg) = (dg.sqrt(), wg * 0.9);
        for i in 0..l.len() {
            self.pre[0].push(l[i]); self.pre[1].push(r[i]);
            let mut x = [self.hp[0].run(self.pre[0].at(pre)), self.hp[1].run(self.pre[1].at(pre))];
            for c in 0..2 { for a in 0..4 { let q = &mut self.ap[c * 4 + a]; let n = (AL[c * 4 + a] as f32 * s) as usize; let g = if a < 2 { 0.75 } else { 0.625 }; let d = q.at(n - 1); let v = x[c] - g * d; q.push(v); x[c] = d + g * v; } }
            self.ph += dph; if self.ph >= 1.0 { self.ph -= 1.0; }
            let mut o = [0.0f32; 8]; let mut sum = 0.0;
            for k in 0..8 {
                let mo = if k & 1 == 0 { let t = (self.ph + k as f32 * 0.125).fract(); (if t < 0.5 { t * 4.0 - 1.0 } else { 3.0 - t * 4.0 }) * md } else { 0.0 };
                let y = self.d[k].frac((self.len[k] + mo - 1.0).max(1.0));
                self.z[k] = undenorm(y + self.k * (self.z[k] - y)); o[k] = self.z[k] * self.g[k]; sum += o[k];
            }
            let h = sum * 0.25;
            for k in 0..8 { let inp = if k & 1 == 0 { x[0] } else { x[1] }; self.d[k].push(inp * 0.5 + o[k] - h); }
            let (a, b) = (o[0] - o[2] + o[4] - o[6], o[1] - o[3] + o[5] - o[7]);
            let (mi, sd) = ((a + b) * 0.5, (a - b) * 0.5 * w);
            l[i] = l[i] * dg + (mi + sd) * wg; r[i] = r[i] * dg + (mi - sd) * wg;
        }
    }
}
pub struct Echo { d: [Delay; 2], f: [[Biquad; 2]; 2], t: f32, env: f32 }
impl Fx for Echo {
    fn prep(&mut self, p: &[f32], c: &Ctx) { let (a, b) = (Coef::new(Shape::HighPass, c.sr, p[5], 0.6, 0.0), Coef::new(Shape::LowPass, c.sr, p[6], 0.6, 0.0)); for i in 0..2 { self.f[i][0].c = a; self.f[i][1].c = b; } }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let t = if p[0] > 0.5 { DIVB[p[1] as usize] * 60.0 / c.bpm * c.sr } else { p[2] * 0.001 * c.sr }.clamp(2.0, c.sr * 8.0);
        if self.t == 0.0 { self.t = t; }
        let (fb, ping, m, dk, rel) = (p[3] * 0.01, p[4] > 0.5, p[8] * 0.01, p[7] * 0.01, tc(250.0, c.sr));
        for i in 0..l.len() {
            self.t += (t - self.t) * 0.0004;
            let (a, b) = (self.d[0].frac(self.t - 1.0), self.d[1].frac(self.t - 1.0));
            let a = self.f[0][0].run(a); let a = self.f[0][1].run(a); let b = self.f[1][0].run(b); let b = self.f[1][1].run(b);
            if ping { self.d[0].push((l[i] + r[i]) * 0.5 + b * fb); self.d[1].push(a * if fb > 0.0 { 1.0 } else { 0.0 }); } else { self.d[0].push(l[i] + a * fb); self.d[1].push(r[i] + b * fb); }
            let x = l[i].abs().max(r[i].abs()); self.env = if x > self.env { x } else { x + rel * (self.env - x) };
            let g = m * (1.0 - dk * (self.env * 4.0).min(1.0));
            let dg = (2.0 * (1.0 - m)).min(1.0); let wg = g * 2f32.min(1.0 / m.max(0.5)) ;
            l[i] = l[i] * dg + a * wg; r[i] = r[i] * dg + b * wg;
        }
    }
}
pub struct Chorus { d: [Delay; 2], ph: f32 }
impl Fx for Chorus {
    fn prep(&mut self, _: &[f32], _: &Ctx) {}
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let ms = c.sr * 0.001; let base = p[2] * ms; let dep = p[1] * 0.01 * base.min(8.0 * ms) * 0.9; let (fb, m) = (p[3] * 0.01, p[4] * 0.01); let st = p[0] / c.sr;
        for i in 0..l.len() {
            self.ph += st; if self.ph >= 1.0 { self.ph -= 1.0; }
            for (ch, x) in [&mut l[i], &mut r[i]].into_iter().enumerate() {
                let a = ((self.ph + ch as f32 * 0.25) * TAU).sin(); let b = ((self.ph * 1.0 + 0.5 + ch as f32 * 0.25) * TAU).sin();
                let y1 = self.d[ch].cubic(base + dep * a); let y2 = if fb.abs() < 0.01 { self.d[ch].cubic(base * 1.31 + dep * b * 0.8) } else { y1 };
                let w = (y1 + y2) * 0.5; self.d[ch].push(*x + w * fb); *x = *x * (1.0 - m * 0.5) + w * m;
            }
        }
    }
}
pub struct Phaser { z: [[f32; 8]; 2], fb: [f32; 2], ph: f32 }
impl Fx for Phaser {
    fn prep(&mut self, _: &[f32], _: &Ctx) {}
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let st = p[0] / c.sr; let (fb, m) = (p[3] * 0.01, p[4] * 0.01);
        let mut co = [0.0f32; 2];
        for i in 0..l.len() {
            if i % 16 == 0 { for ch in 0..2 { let q = ((self.ph + ch as f32 * 0.25) * TAU).sin(); let f = p[2] * (q * p[1] * 0.02).exp2(); let t = Svf::g(f, c.sr); co[ch] = (t - 1.0) / (t + 1.0); } }
            self.ph += st; if self.ph >= 1.0 { self.ph -= 1.0; }
            for (ch, x) in [&mut l[i], &mut r[i]].into_iter().enumerate() {
                let mut y = *x + self.fb[ch] * fb;
                for z in self.z[ch].iter_mut().take(6) { let o = co[ch] * y + *z; *z = undenorm(y - co[ch] * o); y = o; }
                self.fb[ch] = y; *x = *x * (1.0 - m) + y * m;
            }
        }
    }
}
pub struct Trem { ph: f32, g: [f32; 2] }
impl Fx for Trem {
    fn prep(&mut self, _: &[f32], _: &Ctx) {}
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let cyc = DIVB[p[1] as usize]; let sync = p[0] > 0.5;
        let st = if sync { c.bpm / 60.0 / cyc } else { p[2] } / c.sr;
        if sync && c.playing { self.ph = (c.beat / cyc as f64).rem_euclid(1.0) as f32; }
        let f = |t: f32| match p[4] as usize { 0 => 0.5 + 0.5 * (t * TAU).cos(), 1 => (1.0 - 2.0 * t).abs(), 2 => if t < 0.5 { 1.0 } else { 0.0 }, _ => (t * 1.6).min(1.0).powi(2) };
        for i in 0..l.len() {
            let a = 1.0 - p[3] * 0.01 * (1.0 - f(self.ph)); let b = 1.0 - p[3] * 0.01 * (1.0 - f((self.ph + p[5] / 360.0).fract()));
            self.g[0] += (a - self.g[0]) * 0.02; self.g[1] += (b - self.g[1]) * 0.02;
            l[i] *= self.g[0]; r[i] *= self.g[1]; self.ph = (self.ph + st).fract();
        }
    }
}
pub struct Filt { s: [[Svf; 2]; 2], ph: f32, env: f32 }
impl Fx for Filt {
    fn prep(&mut self, _: &[f32], _: &Ctx) {}
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let k = 2.0 - p[2] * 0.0195; let st = p[3] / c.sr; let d = tc(120.0, c.sr); let mut g = 0.0;
        for i in 0..l.len() {
            let x = l[i].abs().max(r[i].abs()); self.env = if x > self.env { x } else { x + d * (self.env - x) };
            if i % 8 == 0 { let o = (self.ph * TAU).sin() * p[4] * 0.03 + self.env * p[5] * 0.06; g = Svf::g((p[1] * o.exp2()).clamp(20.0, 19000.0), c.sr); }
            self.ph = (self.ph + st).fract();
            for (ch, x) in [&mut l[i], &mut r[i]].into_iter().enumerate() {
                let q = |o: (f32, f32, f32)| match p[0] as usize { 0 => o.0, 1 => o.2, _ => o.1 * k };
                let y = q(self.s[ch][0].run(*x, g, k)); *x = q(self.s[ch][1].run(y, g, 1.6));
            }
        }
    }
}
pub struct Stereo { hp: [Biquad; 2], d: Delay }
impl Fx for Stereo {
    fn prep(&mut self, p: &[f32], c: &Ctx) { let k = Coef::new(Shape::HighPass, c.sr, p[2], 0.6, 0.0); self.hp[0].c = k; self.hp[1].c = k; }
    fn run(&mut self, p: &[f32], l: &mut [f32], r: &mut [f32], c: &Ctx) {
        let g = db2lin(p[0]); let w = p[1] * 0.01; let mono = p[2] > 21.0; let h = (p[6] * 0.001 * c.sr) as usize;
        for i in 0..l.len() {
            let (mut a, mut b) = (l[i], r[i]);
            if p[3] > 0.5 { a = -a; } if p[4] > 0.5 { b = -b; } if p[5] > 0.5 { std::mem::swap(&mut a, &mut b); }
            let m = (a + b) * 0.5; let mut s = (a - b) * 0.5 * w; if mono { s = self.hp[0].run(s); s = self.hp[1].run(s); }
            self.d.push(m - s); l[i] = (m + s) * g; r[i] = self.d.at(h) * g;
        }
    }
}
