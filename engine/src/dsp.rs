//! Shared DSP building blocks.
use std::f32::consts::PI;

pub const TAU: f32 = PI * 2.0;

#[inline(always)] pub fn db2lin(db: f32) -> f32 { (db * 0.115_129_255).exp() }
#[inline(always)] pub fn lin2db(x: f32) -> f32 { 20.0 * x.max(1e-9).log10() }
#[inline(always)] pub fn midi2hz(m: f32) -> f32 { 440.0 * ((m - 69.0) / 12.0).exp2() }
#[inline(always)] pub fn undenorm(x: f32) -> f32 { if x.abs() < 1e-20 { 0.0 } else { x } }
/// One-pole coefficient for a time constant in milliseconds.
#[inline] pub fn tc(ms: f32, sr: f32) -> f32 { (-1.0 / (ms.max(0.01) * 0.001 * sr)).exp() }
/// Fast tanh-like soft clipper (Padé), clamped.
#[inline(always)] pub fn softclip(x: f32) -> f32 {
    let x = x.clamp(-3.0, 3.0);
    x * (27.0 + x * x) / (27.0 + 9.0 * x * x)
}

/// Fast sine of a phase in cycles (error < 4e-6).
#[inline(always)] pub fn sin1(t: f32) -> f32 {
    let t = t - (t + 0.5).floor(); // -0.5..0.5
    let a = t.abs(); let u = if a > 0.25 { 0.5 - a } else { a } * TAU; let q = u * u;
    let y = u * (1.0 + q * (-0.166_666_67 + q * (0.008_333_333 + q * (-0.000_198_412_7 + q * 2.755_731_9e-6))));
    if t < 0.0 { -y } else { y }
}

#[derive(Clone)]
pub struct Rng(pub u32);
impl Rng {
    #[inline(always)] pub fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 17; self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

/// RBJ biquad, transposed direct form II. Coefficients in f64-free f32; state kept per channel.
#[derive(Clone, Copy, Default)]
pub struct Coef { pub b0: f32, pub b1: f32, pub b2: f32, pub a1: f32, pub a2: f32 }

#[derive(Clone, Copy, PartialEq)]
pub enum Shape { Bell, LowShelf, HighShelf, HighPass, LowPass, Notch, BandPass, AllPass }

impl Coef {
    pub const ID: Coef = Coef { b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0 };
    pub fn new(s: Shape, sr: f32, f: f32, q: f32, gain_db: f32) -> Coef {
        let f = (f as f64).clamp(5.0, sr as f64 * 0.49);
        let q = (q as f64).max(0.05);
        let w = 2.0 * std::f64::consts::PI * f / sr as f64;
        let (sn, cs) = w.sin_cos();
        let al = sn / (2.0 * q);
        let a = 10f64.powf(gain_db as f64 / 40.0);
        let (b0, b1, b2, a0, a1, a2) = match s {
            Shape::Bell => (1.0 + al * a, -2.0 * cs, 1.0 - al * a, 1.0 + al / a, -2.0 * cs, 1.0 - al / a),
            Shape::LowShelf => { let k = 2.0 * a.sqrt() * al;
                (a * ((a + 1.0) - (a - 1.0) * cs + k), 2.0 * a * ((a - 1.0) - (a + 1.0) * cs), a * ((a + 1.0) - (a - 1.0) * cs - k),
                 (a + 1.0) + (a - 1.0) * cs + k, -2.0 * ((a - 1.0) + (a + 1.0) * cs), (a + 1.0) + (a - 1.0) * cs - k) }
            Shape::HighShelf => { let k = 2.0 * a.sqrt() * al;
                (a * ((a + 1.0) + (a - 1.0) * cs + k), -2.0 * a * ((a - 1.0) + (a + 1.0) * cs), a * ((a + 1.0) + (a - 1.0) * cs - k),
                 (a + 1.0) - (a - 1.0) * cs + k, 2.0 * ((a - 1.0) - (a + 1.0) * cs), (a + 1.0) - (a - 1.0) * cs - k) }
            Shape::HighPass => ((1.0 + cs) / 2.0, -(1.0 + cs), (1.0 + cs) / 2.0, 1.0 + al, -2.0 * cs, 1.0 - al),
            Shape::LowPass => ((1.0 - cs) / 2.0, 1.0 - cs, (1.0 - cs) / 2.0, 1.0 + al, -2.0 * cs, 1.0 - al),
            Shape::Notch => (1.0, -2.0 * cs, 1.0, 1.0 + al, -2.0 * cs, 1.0 - al),
            Shape::BandPass => (al, 0.0, -al, 1.0 + al, -2.0 * cs, 1.0 - al),
            Shape::AllPass => (1.0 - al, -2.0 * cs, 1.0 + al, 1.0 + al, -2.0 * cs, 1.0 - al),
        };
        Coef { b0: (b0 / a0) as f32, b1: (b1 / a0) as f32, b2: (b2 / a0) as f32, a1: (a1 / a0) as f32, a2: (a2 / a0) as f32 }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Biquad { pub c: Coef, z1: f32, z2: f32 }
impl Biquad {
    pub fn new(c: Coef) -> Self { Biquad { c, z1: 0.0, z2: 0.0 } }
    #[inline(always)] pub fn run(&mut self, x: f32) -> f32 {
        let y = self.c.b0 * x + self.z1;
        self.z1 = undenorm(self.c.b1 * x - self.c.a1 * y + self.z2);
        self.z2 = undenorm(self.c.b2 * x - self.c.a2 * y);
        y
    }
    pub fn reset(&mut self) { self.z1 = 0.0; self.z2 = 0.0; }
}

/// Topology-preserving state variable filter; stable under fast modulation.
#[derive(Clone, Copy, Default)]
pub struct Svf { ic1: f32, ic2: f32 }
impl Svf {
    /// returns (low, band, high)
    #[inline(always)] pub fn run(&mut self, x: f32, g: f32, k: f32) -> (f32, f32, f32) {
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let v3 = x - self.ic2;
        let v1 = a1 * self.ic1 + a2 * v3;
        let v2 = self.ic2 + g * v1;
        self.ic1 = undenorm(2.0 * v1 - self.ic1);
        self.ic2 = undenorm(2.0 * v2 - self.ic2);
        (v2, v1, x - k * v1 - v2)
    }
    pub fn g(f: f32, sr: f32) -> f32 { (PI * (f / sr).clamp(0.0002, 0.48)).tan() }
}

#[derive(Clone)]
pub struct Delay { buf: Vec<f32>, w: usize }
impl Delay {
    pub fn new(n: usize) -> Self { Delay { buf: vec![0.0; n.max(4).next_power_of_two()], w: 0 } }
    #[inline(always)] pub fn push(&mut self, x: f32) { self.w = (self.w + 1) & (self.buf.len() - 1); self.buf[self.w] = undenorm(x); }
    /// read d samples behind the most recent write
    #[inline(always)] pub fn at(&self, d: usize) -> f32 { self.buf[self.w.wrapping_sub(d) & (self.buf.len() - 1)] }
    #[inline(always)] pub fn frac(&self, d: f32) -> f32 {
        let i = d as usize; let f = d - i as f32;
        self.at(i) * (1.0 - f) + self.at(i + 1) * f
    }
    /// cubic Hermite read
    #[inline(always)] pub fn cubic(&self, d: f32) -> f32 {
        let d = d.max(1.0); let i = d as usize; let f = d - i as f32;
        hermite(self.at(i - 1), self.at(i), self.at(i + 1), self.at(i + 2), f)
    }
    pub fn len(&self) -> usize { self.buf.len() }
    pub fn reset(&mut self) { self.buf.iter_mut().for_each(|x| *x = 0.0); }
}

#[inline(always)] pub fn hermite(ym: f32, y0: f32, y1: f32, y2: f32, f: f32) -> f32 {
    let c1 = 0.5 * (y1 - ym);
    let c2 = ym - 2.5 * y0 + 2.0 * y1 - 0.5 * y2;
    let c3 = 0.5 * (y2 - ym) + 1.5 * (y0 - y1);
    ((c3 * f + c2) * f + c1) * f + y0
}

/// Radix-2 complex FFT with precomputed twiddles.
pub struct Fft { n: usize, cs: Vec<f32>, sn: Vec<f32>, rev: Vec<u32> }
impl Fft {
    pub fn new(n: usize) -> Self {
        assert!(n.is_power_of_two());
        let bits = n.trailing_zeros();
        Fft {
            n,
            cs: (0..n / 2).map(|i| (2.0 * std::f64::consts::PI * i as f64 / n as f64).cos() as f32).collect(),
            sn: (0..n / 2).map(|i| (2.0 * std::f64::consts::PI * i as f64 / n as f64).sin() as f32).collect(),
            rev: (0..n as u32).map(|i| i.reverse_bits() >> (32 - bits)).collect(),
        }
    }
    pub fn run(&self, re: &mut [f32], im: &mut [f32], inverse: bool) {
        let n = self.n;
        for i in 0..n { let j = self.rev[i] as usize; if i < j { re.swap(i, j); im.swap(i, j); } }
        let mut len = 2;
        while len <= n {
            let (half, step) = (len / 2, n / len);
            for s in (0..n).step_by(len) {
                for k in 0..half {
                    let c = self.cs[k * step];
                    let d = if inverse { self.sn[k * step] } else { -self.sn[k * step] };
                    let (a, b) = (s + k, s + k + half);
                    let tr = re[b] * c - im[b] * d;
                    let ti = re[b] * d + im[b] * c;
                    re[b] = re[a] - tr; im[b] = im[a] - ti;
                    re[a] += tr; im[a] += ti;
                }
            }
            len <<= 1;
        }
        if inverse { let k = 1.0 / n as f32; for i in 0..n { re[i] *= k; im[i] *= k; } }
    }
}
pub fn hann(n: usize) -> Vec<f32> { (0..n).map(|i| 0.5 - 0.5 * (TAU * i as f32 / n as f32).cos()).collect() }

/// ITU-R BS.1770 K-weighting (one channel).
#[derive(Clone)]
pub struct KWeight { a: Biquad, b: Biquad }
impl KWeight {
    pub fn new(sr: f32) -> Self {
        // high shelf +4 dB @ 1681 Hz, then high-pass @ 38 Hz (sample-rate independent design)
        let (f0, g, q) = (1681.974_450_955_533_2_f64, 3.999_843_853_973_347_f64, 0.707_175_236_955_419_6_f64);
        let k = (std::f64::consts::PI * f0 / sr as f64).tan();
        let vh = 10f64.powf(g / 20.0); let vb = vh.powf(0.499_666_774_154_541_6);
        let a0 = 1.0 + k / q + k * k;
        let a = Coef { b0: ((vh + vb * k / q + k * k) / a0) as f32, b1: (2.0 * (k * k - vh) / a0) as f32, b2: ((vh - vb * k / q + k * k) / a0) as f32,
            a1: (2.0 * (k * k - 1.0) / a0) as f32, a2: ((1.0 - k / q + k * k) / a0) as f32 };
        let (f0, q) = (38.135_470_876_024_44_f64, 0.500_327_037_323_877_3_f64);
        let k = (std::f64::consts::PI * f0 / sr as f64).tan();
        let a0 = 1.0 + k / q + k * k;
        let b = Coef { b0: 1.0, b1: -2.0, b2: 1.0, a1: (2.0 * (k * k - 1.0) / a0) as f32, a2: ((1.0 - k / q + k * k) / a0) as f32 };
        KWeight { a: Biquad::new(a), b: Biquad::new(b) }
    }
    #[inline(always)] pub fn run(&mut self, x: f32) -> f32 { let y = self.a.run(x); self.b.run(y) }
}

/// Streaming loudness meter: momentary, short-term, gated integrated, loudness range and inter-sample peak.
pub struct Loudness {
    kl: KWeight, kr: KWeight, acc: f64, cnt: usize, hop: usize,
    hops: Vec<f64>, blocks: Vec<f32>, st: Vec<f32>, pub momentary: f32, pub short: f32, pub integrated: f32, pub lra: f32, pub tp: f32,
    h: [[f32; 4]; 2],
}
impl Loudness {
    pub fn new(sr: f32) -> Self {
        Loudness { kl: KWeight::new(sr), kr: KWeight::new(sr), acc: 0.0, cnt: 0, hop: (sr * 0.1) as usize, hops: vec![], blocks: vec![], st: vec![],
            momentary: -70.0, short: -70.0, integrated: -70.0, lra: 0.0, tp: 0.0, h: [[0.0; 4]; 2] }
    }
    pub fn feed(&mut self, l: &[f32], r: &[f32]) {
        for i in 0..l.len() {
            let a = self.kl.run(l[i]); let b = self.kr.run(r[i]);
            self.acc += (a * a + b * b) as f64;
            for (c, x) in [(0, l[i]), (1, r[i])] {
                let h = &mut self.h[c];
                h[0] = h[1]; h[1] = h[2]; h[2] = h[3]; h[3] = x;
                let ax = x.abs();
                if ax > self.tp { self.tp = ax; }
                // cheap inter-sample estimate, only when near the current peak
                if h[1].abs().max(h[2].abs()) * 1.5 > self.tp {
                    for f in [0.25, 0.5, 0.75] { let y = isp(h, f).abs(); if y > self.tp { self.tp = y; } }
                }
            }
            self.cnt += 1;
            if self.cnt == self.hop { self.tick(); }
        }
    }
    fn tick(&mut self) {
        self.hops.push(self.acc / self.cnt as f64); self.acc = 0.0; self.cnt = 0;
        let n = self.hops.len();
        let mean = |k: usize| { let k = k.min(n); self.hops[n - k..].iter().sum::<f64>() / k as f64 };
        let lk = |p: f64| (-0.691 + 10.0 * p.max(1e-12).log10()) as f32;
        self.momentary = lk(mean(4)).max(-70.0); self.short = lk(mean(30)).max(-70.0);
        if n >= 4 { self.blocks.push(self.momentary); }
        if n >= 30 && n % 10 == 0 { self.st.push(self.short); }
        if n % 5 == 0 || n < 40 { self.integrate(); }
        if self.hops.len() > 40_000 { self.hops.drain(..39_960); }
    }
    pub fn integrate(&mut self) {
        let p = |v: f32| 10f64.powf((v as f64 + 0.691) / 10.0);
        let gate = |thr: f32| { let mut s = 0.0; let mut c = 0; for &b in &self.blocks { if b > thr { s += p(b); c += 1; } } if c > 0 { Some((-0.691 + 10.0 * (s / c as f64).log10()) as f32) } else { None } };
        self.integrated = gate(-69.9).and_then(|u| gate(u - 10.0)).unwrap_or(-70.0);
        if self.st.len() > 2 {
            let mut v: Vec<f32> = self.st.iter().copied().filter(|x| *x > (self.integrated - 20.0).max(-69.9)).collect();
            v.sort_by(|a, b| a.total_cmp(b));
            if v.len() > 1 { let q = |f: f32| v[((v.len() - 1) as f32 * f) as usize]; self.lra = q(0.95) - q(0.10); }
        }
    }
}
/// 4-point windowed-sinc inter-sample interpolation used for true-peak estimation.
#[inline] pub fn isp(h: &[f32; 4], f: f32) -> f32 {
    const W: [[f32; 4]; 3] = [[-0.128, 0.900, 0.300, -0.070], [-0.125, 0.625, 0.625, -0.125], [-0.070, 0.300, 0.900, -0.128]];
    let w = &W[(f * 4.0) as usize - 1];
    h[0] * w[0] + h[1] * w[1] + h[2] * w[2] + h[3] * w[3]
}
