//! Offline analysis and processing (runs in background workers).
use crate::dsp::*;
use crate::fx::PitchDet;
use crate::inst::Buf;

fn mono(b: &Buf) -> Vec<f32> { if b.r.is_empty() { b.l.clone() } else { b.l.iter().zip(&b.r).map(|(a, c)| (a + c) * 0.5).collect() } }

/// [integrated LUFS, short max, true peak dB, sample peak dB, rms dB, noise floor dB, LRA, DC, low%, mid%, high%, correlation, crest]
pub fn stats(b: &Buf) -> Vec<f32> {
    let mut m = Loudness::new(b.sr); let r = b.right(); let mut smax = -70.0f32; let mut pk = 0.0f32; let mut sq = 0.0f64; let mut dc = 0.0f64;
    for i in (0..b.l.len()).step_by(4800) { let e = (i + 4800).min(b.l.len()); m.feed(&b.l[i..e], &r[i..e]); smax = smax.max(m.short); }
    m.integrate();
    for (a, c) in b.l.iter().zip(r) { pk = pk.max(a.abs()).max(c.abs()); sq += (a * a + c * c) as f64 * 0.5; dc += *a as f64; }
    let n = b.l.len().max(1) as f64;
    let w = (b.sr * 0.05) as usize; let mut q: Vec<f32> = b.l.chunks(w).map(|c| lin2db((c.iter().map(|x| x * x).sum::<f32>() / c.len() as f32).sqrt())).filter(|x| *x > -100.0).collect(); q.sort_by(|a, b| a.total_cmp(b));
    let nf = q.get(q.len() / 12).copied().unwrap_or(-100.0);
    let x = mono(b); let mut lo = [Biquad::new(Coef::new(Shape::LowPass, b.sr, 250.0, 0.707, 0.0)); 2]; let mut hi = [Biquad::new(Coef::new(Shape::HighPass, b.sr, 4000.0, 0.707, 0.0)); 2]; let (mut el, mut eh, mut et) = (0.0f64, 0.0f64, 1e-12f64);
    for v in &x { let a = lo[0].run(*v); let a = lo[1].run(a); let c = hi[0].run(*v); let c = hi[1].run(c); el += (a * a) as f64; eh += (c * c) as f64; et += (v * v) as f64; }
    let (mut ab, mut aa, mut bb) = (0.0f64, 1e-12f64, 1e-12f64); for (a, c) in b.l.iter().zip(r) { ab += (a * c) as f64; aa += (a * a) as f64; bb += (c * c) as f64; }
    let rms = 10.0 * (sq / n).max(1e-12).log10() as f32;
    vec![m.integrated, smax, lin2db(m.tp.max(pk)), lin2db(pk), rms, nf, m.lra, (dc / n) as f32, (el / et * 100.0) as f32, ((1.0 - el / et - eh / et).max(0.0) * 100.0) as f32, (eh / et * 100.0) as f32, (ab / (aa * bb).sqrt()) as f32, lin2db(pk) - rms]
}

fn frames(x: &[f32], n: usize, hop: usize, mut f: impl FnMut(usize, &[f32])) {
    let fft = Fft::new(n); let w = hann(n); let mut i = 0; let mut k = 0;
    while i < x.len() { let mut re = vec![0.0; n]; let mut im = vec![0.0; n]; for j in 0..n { if i + j < x.len() { re[j] = x[i + j] * w[j]; } } fft.run(&mut re, &mut im, false);
        let m: Vec<f32> = (0..n / 2).map(|b| (re[b] * re[b] + im[b] * im[b]).sqrt()).collect(); f(k, &m); i += hop; k += 1; }
}
fn flux(x: &[f32]) -> Vec<f32> {
    let mut prev = vec![0.0f32; 512]; let mut o = vec![];
    frames(x, 1024, 512, |_, m| { let mut s = 0.0; for b in 1..512 { let v = (1.0 + 60.0 * m[b]).ln(); s += (v - prev[b]).max(0.0); prev[b] = v; } o.push(s); }); o
}
/// onset positions in samples
pub fn onsets(b: &Buf, sens: f32) -> Vec<f32> {
    let x = mono(b); let f = flux(&x); let mx = f.iter().fold(0.0f32, |a, b| a.max(*b)); let mut o = vec![]; let mut last = -99i64;
    for i in 0..f.len() { let a = i.saturating_sub(8); let e = (i + 9).min(f.len()); let mean = f[a..e].iter().sum::<f32>() / (e - a) as f32; let top = f[i.saturating_sub(3)..(i + 4).min(f.len())].iter().all(|v| *v <= f[i]);
        if top && f[i] > mean * (2.2 - sens) + mx * 0.06 * (1.5 - sens) && i as i64 - last > 5 { last = i as i64;
            // refine to the steepest energy rise around the frame
            let s = (i * 512).saturating_sub(512); let e = (i * 512 + 1024).min(x.len()); let mut best = (0.0, i * 512); let mut q = s; while q + 192 < e { let en = |r: &[f32]| r.iter().map(|v| v * v).sum::<f32>(); let d = en(&x[q + 64..q + 192]) - en(&x[q.saturating_sub(64)..q + 64]); if d > best.0 { best = (d, q + 48); } q += 32; }
            o.push(best.1 as f32); } }
    o
}
/// [bpm, confidence, first beat (s)]
pub fn tempo(b: &Buf) -> Vec<f32> {
    let x = mono(b); let f = flux(&x); if f.len() < 200 { return vec![0.0, 0.0, 0.0]; } let fr = b.sr / 512.0;
    let m = f.iter().sum::<f32>() / f.len() as f32; let g: Vec<f32> = f.iter().map(|v| v - m).collect(); let e: f32 = g.iter().map(|v| v * v).sum::<f32>() + 1e-9;
    let ac = |lag: f32| { let i = lag as usize; let fr = lag - i as f32; let c = |l: usize| if l < g.len() { g[l..].iter().zip(&g).map(|(a, b)| a * b).sum::<f32>() / (g.len() - l) as f32 * g.len() as f32 } else { 0.0 }; c(i) * (1.0 - fr) + c(i + 1) * fr };
    let mut best = (0.0f32, 120.0f32); let mut bp = 60.0; while bp < 190.0 { let l = 60.0 / bp * fr; let s = (ac(l) + 0.5 * ac(l * 2.0) + 0.25 * ac(l * 4.0)) * (-(bp / 118.0f32).log2().powi(2) * 0.9).exp(); if s > best.0 { best = (s, bp); } bp += 0.5; }
    // refine over a long span
    let (mut c, mut cb) = (f32::MIN, best.1); let mut bp = best.1 - 1.0; while bp < best.1 + 1.0 { let l = 60.0 / bp * fr; let s = ac(l * 4.0) + ac(l * 8.0) + ac(l * 16.0); if s > c { c = s; cb = bp; } bp += 0.05; }
    let l = 60.0 / cb * fr; let (mut pb, mut ps) = (0.0, f32::MIN); let mut p = 0.0; while p < l { let mut s = 0.0; let mut t = p; while (t as usize) < f.len() { s += f[t as usize]; t += l; } if s > ps { ps = s; pb = p; } p += 0.5; }
    vec![cb, (best.0 / e / 1.75).clamp(0.0, 1.0), pb / fr]
}
/// [tonic 0..11, minor?, confidence, chroma×12]
pub fn key(b: &Buf) -> Vec<f32> {
    let x = mono(b); let mut c = [0.0f32; 12];
    frames(&x, 8192, 8192, |_, m| { for b_ in 12..1400 { let f = b_ as f32 * b.sr / 8192.0; if f > 4200.0 { break; } if m[b_] > m[b_ - 1] && m[b_] > m[b_ + 1] { let n = 69.0 + 12.0 * (f / 440.0).log2(); c[(n.round() as i32).rem_euclid(12) as usize] += m[b_].sqrt(); } } });
    const MJ: [f32; 12] = [6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88]; const MN: [f32; 12] = [6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17];
    let cor = |k: usize, p: &[f32; 12]| { let (mc, mp) = (c.iter().sum::<f32>() / 12.0, p.iter().sum::<f32>() / 12.0); let (mut a, mut b, mut d) = (0.0, 1e-9, 1e-9); for i in 0..12 { let x = c[(i + k) % 12] - mc; let y = p[i] - mp; a += x * y; b += x * x; d += y * y; } a / (b * d).sqrt() };
    let mut r = (-2.0, 0, 0); for k in 0..12 { for (m, p) in [(0, &MJ), (1, &MN)] { let s = cor(k, p); if s > r.0 { r = (s, k, m); } } }
    let mut o = vec![r.1 as f32, r.2 as f32, r.0]; let s: f32 = c.iter().sum::<f32>() + 1e-9; o.extend(c.iter().map(|x| x / s)); o
}
/// Regions containing sound, as [start,end] sample pairs. thr<=-100 → automatic threshold.
pub fn regions(b: &Buf, thr: f32, min_sil: f32, pad: f32, min_len: f32) -> Vec<f32> {
    let w = (b.sr * 0.01) as usize; let x = mono(b); let e: Vec<f32> = x.chunks(w).map(|c| lin2db((c.iter().map(|v| v * v).sum::<f32>() / c.len() as f32).sqrt())).collect();
    let thr = if thr <= -100.0 { let mut s: Vec<f32> = e.iter().copied().filter(|v| *v > -110.0).collect(); if s.is_empty() { return vec![]; } s.sort_by(|a, b| a.total_cmp(b)); let (lo, hi) = (s[s.len() / 10], s[s.len() * 9 / 10]); (lo + (hi - lo) * 0.35).clamp(-65.0, -20.0) } else { thr };
    let mut o: Vec<(f32, f32)> = vec![]; let (ms, pd) = (min_sil * b.sr, pad * b.sr); let mut i = 0;
    while i < e.len() { if e[i] > thr { let s = i; while i < e.len() && e[i] > thr { i += 1; } let (a, z) = ((s * w) as f32, (i * w) as f32); match o.last_mut() { Some(l) if a - l.1 < ms => l.1 = z, _ => o.push((a, z)) } } i += 1; }
    o.retain(|r| r.1 - r.0 > min_len * b.sr); let n = x.len() as f32; let mut v = vec![]; for (a, z) in o { v.push((a - pd).max(0.0)); v.push((z + pd).min(n)); } v
}
/// Monophonic audio → notes: [start s, length s, midi, velocity]*
pub fn notes(b: &Buf) -> Vec<f32> {
    let x = mono(b); let mut d = PitchDet::new(b.sr); let mut tr: Vec<(f32, f32)> = vec![]; let mut e = 0.0f32; let k = tc(12.0, b.sr);
    for v in &x { e = v * v + k * (e - v * v); if d.push(*v) { tr.push((if d.conf > 0.8 && e > 1e-5 { 69.0 + 12.0 * (d.hz() / 440.0).log2() } else { -1.0 }, e.sqrt())); } }
    let h = 256.0 / b.sr; let med: Vec<f32> = (0..tr.len()).map(|i| { let mut w: Vec<f32> = tr[i.saturating_sub(4)..(i + 5).min(tr.len())].iter().map(|t| t.0).collect(); w.sort_by(|a, b| a.total_cmp(b)); w[w.len() / 2] }).collect();
    let mx = tr.iter().fold(1e-4f32, |a, t| a.max(t.1)); let mut o = vec![]; let mut i = 0;
    while i < med.len() { if med[i] < 0.0 { i += 1; continue; } let s = i; let mut sum = 0.0; let mut n = 0.0; let mut pk = 0.0f32; let mut off = 0;
        while i < med.len() && med[i] >= 0.0 { let c = if n > 0.0 { sum / n } else { med[i] }; if (med[i] - c).abs() > 0.65 { off += 1; if off > 6 { i -= 6; break; } } else { off = 0; sum += med[i]; n += 1.0; }
            // re-attack
            if i > s + 12 && tr[i].1 > tr[i - 6].1 * 2.2 && tr[i].1 > mx * 0.2 { break; } pk = pk.max(tr[i].1); i += 1; }
        let len = (i - s) as f32 * h; if len > 0.06 { o.extend([((s as f32 - 5.0).max(0.0)) * h, len, (sum / n).round(), (pk / mx).sqrt().clamp(0.15, 1.0)]); } if i == s { i += 1; } }
    o
}
pub fn spectrogram(b: &Buf, s: usize, len: usize, cols: usize, rows: usize) -> Vec<f32> {
    const N: usize = 2048; let x = &b.l; let fft = Fft::new(N); let w = hann(N); let mut o = vec![0.0; cols * rows]; let (f0, f1) = (40.0f32, (b.sr * 0.46).min(20000.0));
    for c in 0..cols { let at = (s as f64 + len as f64 * (c as f64 + 0.5) / cols as f64) as i64 - N as i64 / 2; let mut re = vec![0.0; N]; let mut im = vec![0.0; N];
        for j in 0..N { let k = at + j as i64; if k >= 0 && (k as usize) < x.len() { re[j] = x[k as usize] * w[j]; } } fft.run(&mut re, &mut im, false);
        for r in 0..rows { let q = |r: f32| f0 * (f1 / f0).powf(r / rows as f32) * N as f32 / b.sr; let (a, z) = (q(r as f32), q(r as f32 + 1.0)); let (i, e) = (a as usize, (z.ceil() as usize).min(N / 2)); let mut m = 0.0f32; for k in i..e.max(i + 1) { m = m.max(re[k] * re[k] + im[k] * im[k]); }
            o[r * cols + c] = ((10.0 * (m + 1e-12).log10() - 48.0 + 90.0) / 90.0).clamp(0.0, 1.0); } }
    o
}

/// Spectral noise removal using a learned profile; ns>=ne picks the quietest frames automatically.
pub fn denoise(b: &Buf, ns: usize, ne: usize, amt: f32, sens: f32) -> Buf {
    const N: usize = 2048; const H: usize = 512; let fft = Fft::new(N); let w: Vec<f32> = hann(N).iter().map(|x| x.sqrt()).collect(); let floor = db2lin(-amt); let bias = 1.0 + sens * 3.0;
    let one = |x: &[f32]| -> Vec<f32> {
        let mut nz = vec![0.0f32; N / 2 + 1];
        let mut pick: Vec<usize> = if ne > ns + N { (ns..ne - N).step_by(H).collect() } else { let mut v: Vec<(f32, usize)> = (0..x.len().saturating_sub(N)).step_by(N).map(|i| (x[i..i + N].iter().map(|v| v * v).sum::<f32>(), i)).filter(|v| v.0 > 1e-9).collect(); v.sort_by(|a, b| a.0.total_cmp(&b.0)); let n = (v.len() / 12).clamp(4, 200); v.iter().take(n).map(|v| v.1).collect() };
        pick.truncate(400); if pick.is_empty() { return x.to_vec(); }
        for i in &pick { let mut re: Vec<f32> = (0..N).map(|j| x[i + j] * w[j]).collect(); let mut im = vec![0.0; N]; fft.run(&mut re, &mut im, false); for k in 0..=N / 2 { nz[k] += (re[k] * re[k] + im[k] * im[k]) / pick.len() as f32; } }
        let mut o = vec![0.0; x.len() + N]; let (mut prev, mut gs) = (vec![0.0f32; N / 2 + 1], vec![floor; N / 2 + 1]); let mut i = -(N as i64) + H as i64;
        while i < x.len() as i64 { let mut re: Vec<f32> = (0..N as i64).map(|j| { let k = i + j; if k >= 0 && (k as usize) < x.len() { x[k as usize] * w[j as usize] } else { 0.0 } }).collect(); let mut im = vec![0.0; N]; fft.run(&mut re, &mut im, false);
            for k in 0..=N / 2 { let post = (re[k] * re[k] + im[k] * im[k]) / (nz[k] * bias + 1e-12); let pri = 0.95 * prev[k] + 0.05 * (post - 1.0).max(0.0); let g = (pri / (1.0 + pri)).max(floor); prev[k] = g * g * post; gs[k] = if g > gs[k] { g } else { 0.6 * gs[k] + 0.4 * g }; }
            for k in 0..=N / 2 { let g = if k > 0 && k < N / 2 { (gs[k - 1] + 2.0 * gs[k] + gs[k + 1]) * 0.25 } else { gs[k] }; re[k] *= g; im[k] *= g; if k > 0 && k < N / 2 { re[N - k] *= g; im[N - k] *= g; } }
            fft.run(&mut re, &mut im, true); for j in 0..N { let k = i + j as i64; if k >= 0 { o[k as usize] += re[j] * w[j] * 0.5; } } i += H as i64; }
        o.truncate(x.len()); o };
    Buf { l: one(&b.l), r: if b.r.is_empty() { vec![] } else { one(&b.r) }, sr: b.sr }
}

pub fn resample(x: &[f32], step: f64) -> Vec<f32> {
    let n = (x.len() as f64 / step) as usize; let cut = (1.0 / step).min(1.0) * 0.97; let hw = (16.0 / cut).ceil() as i64;
    let tab: Vec<f32> = (0..=(hw as usize * 256 + 256)).map(|i| { let t = i as f64 / 256.0; let a = std::f64::consts::PI * t * cut; let s = if a < 1e-9 { 1.0 } else { a.sin() / a }; let u = t / hw as f64; let w = if u >= 1.0 { 0.0 } else { let c = std::f64::consts::PI * u; 0.42 + 0.5 * c.cos() + 0.08 * (2.0 * c).cos() }; (s * w * cut) as f32 }).collect();
    (0..n).map(|i| { let p = i as f64 * step; let c = p as i64; let mut s = 0.0; for k in (c - hw + 1)..=(c + hw) { if k >= 0 && (k as usize) < x.len() { let d = (p - k as f64).abs() * 256.0; let j = d as usize; let f = (d - j as f64) as f32; if j + 1 < tab.len() { s += x[k as usize] * (tab[j] * (1.0 - f) + tab[j + 1] * f); } } } s }).collect()
}
/// Time-stretch by `ratio` (>1 = longer) and shift by `semi` semitones. mode 0 = speech (WSOLA), 1 = music (phase-locked vocoder)
pub fn stretch(b: &Buf, ratio: f64, semi: f64, mode: u32) -> Buf {
    let pr = (semi / 12.0).exp2(); let r = ratio * pr;
    let (mut l, mut rr) = if (r - 1.0).abs() < 1e-6 { (b.l.clone(), b.r.clone()) } else if mode == 0 { wsola(b, r) } else { pvoc(b, r) };
    if (pr - 1.0).abs() > 1e-6 { l = resample(&l, pr); if !rr.is_empty() { rr = resample(&rr, pr); } }
    let n = (b.l.len() as f64 * ratio) as usize; l.resize(n, 0.0); if !rr.is_empty() { rr.resize(n, 0.0); }
    Buf { l, r: rr, sr: b.sr }
}
fn wsola(b: &Buf, r: f64) -> (Vec<f32>, Vec<f32>) {
    let n = ((b.sr * 0.032) as usize) & !1; let h = n / 2; let sr = (b.sr * 0.011) as i64; let w = hann(n); let m = mono(b); let len = m.len() as i64; let on = (m.len() as f64 * r) as usize; let st = !b.r.is_empty();
    let mut ol = vec![0.0; on + n]; let mut or = if st { vec![0.0; on + n] } else { vec![] }; let mut prev: i64 = 0; let mut k = 0usize; let at = |i: i64| if i >= 0 && i < len { m[i as usize] } else { 0.0 };
    while k * h < on { let tgt = ((k * h) as f64 / r) as i64; let mut p = tgt;
        if k > 0 { let nat = prev + h as i64; let score = |d: i64, s: usize| { let (mut c, mut e) = (0.0f32, 1e-6f32); let mut j = 0; while j < n { let (a, q) = (at(nat + j as i64), at(tgt + d + j as i64)); c += a * q; e += q * q; j += s; } c / e.sqrt() };
            let mut best = (f32::MIN, 0); let mut d = -sr; while d <= sr { let s = score(d, 8); if s > best.0 { best = (s, d); } d += 6; } let c = best.1; best.0 = f32::MIN; for d in c - 6..=c + 6 { let s = score(d, 3); if s > best.0 { best = (s, d); } } p = tgt + best.1; }
        for j in 0..n { let i = p + j as i64; if i >= 0 && i < len { ol[k * h + j] += b.l[i as usize] * w[j]; if st { or[k * h + j] += b.r[i as usize] * w[j]; } } }
        if k == 0 { for j in 0..h { let i = p + j as i64; if i < len { ol[j] += b.l[i as usize] * (1.0 - w[j]); if st { or[j] += b.r[i as usize] * (1.0 - w[j]); } } } }
        prev = p; k += 1; }
    ol.truncate(on); or.truncate(on); (ol, or)
}
fn pvoc(b: &Buf, r: f64) -> (Vec<f32>, Vec<f32>) {
    const N: usize = 4096; const H: usize = 1024; const K: usize = N / 2 + 1; let fft = Fft::new(N); let w = hann(N); let st = !b.r.is_empty(); let on = (b.l.len() as f64 * r) as usize; let m = mono(b);
    let mut o = [vec![0.0f32; on + N * 2], vec![0.0f32; if st { on + N * 2 } else { 0 }]]; let mut syn = vec![0.0f32; K]; let mut lastm = vec![0.0f32; K]; let mut k = 0usize;
    let spec = |x: &[f32], at: i64| { let mut re = vec![0.0; N]; let mut im = vec![0.0; N]; for j in 0..N { let i = at + j as i64; if i >= 0 && (i as usize) < x.len() { re[j] = x[i as usize] * w[j]; } } fft.run(&mut re, &mut im, false); (re, im) };
    while k * H < on + N { let at = ((k * H) as f64 / r) as i64 - N as i64 / 2; let (re, im) = spec(&m, at); let (pr, pi) = spec(&m, at - H as i64);
        let mag: Vec<f32> = (0..K).map(|i| (re[i] * re[i] + im[i] * im[i]).sqrt()).collect(); let fl: f32 = (0..K).map(|i| (mag[i] - lastm[i]).max(0.0)).sum(); let tot: f32 = mag.iter().sum::<f32>() + 1e-6; let hit = k == 0 || fl / tot > 0.55;
        let mut rot = vec![0.0f32; K]; let mut ns = vec![0.0f32; K];
        if hit { for i in 0..K { ns[i] = im[i].atan2(re[i]); } } else {
            let mut pk: Vec<usize> = (2..K - 2).filter(|&i| mag[i] > mag[i - 1] && mag[i] >= mag[i + 1] && mag[i] > mag[i - 2] && mag[i] >= mag[i + 2]).collect(); if pk.is_empty() { pk.push(1); }
            for (q, &i) in pk.iter().enumerate() { let ph = im[i].atan2(re[i]); let pp = pi[i].atan2(pr[i]);
                // analysis frames are exactly one synthesis hop apart, so the phase advance transfers directly
                let t = syn[i] + (ph - pp); let ro = t - ph; let a = if q == 0 { 0 } else { (pk[q - 1] + i) / 2 + 1 }; let z = if q + 1 == pk.len() { K } else { (pk[q + 1] + i) / 2 + 1 }; for j in a..z { rot[j] = ro; ns[j] = (im[j].atan2(re[j]) + ro).rem_euclid(TAU); } } }
        syn = ns; lastm = mag;
        for c in 0..if st { 2 } else { 1 } { let (mut re, mut im) = spec(if c == 0 { &b.l } else { &b.r }, at); for i in 0..K { let (s, q) = rot[i].sin_cos(); let (a, d) = (re[i], im[i]); re[i] = a * q - d * s; im[i] = a * s + d * q; if i > 0 && i < N / 2 { re[N - i] = re[i]; im[N - i] = -im[i]; } }
            im[0] = 0.0; im[N / 2] = 0.0; fft.run(&mut re, &mut im, true); for j in 0..N { o[c][k * H + j] += re[j] * w[j] * (2.0 / 3.0); } }
        k += 1; }
    let [mut l, mut rr] = o; l.drain(..N / 2); l.truncate(on); if st { rr.drain(..N / 2); rr.truncate(on); } (l, rr)
}

/// Lossless FLAC (fixed predictors + partitioned Rice coding), 16 or 24 bit.
pub fn flac(b: &Buf, bits: u32) -> Vec<u8> {
    struct W { o: Vec<u8>, a: u64, n: u32 }
    impl W { fn put(&mut self, v: u64, n: u32) { if n > 32 { self.put(v >> 32, n - 32); return self.put(v & 0xffff_ffff, 32); } self.a = (self.a << n) | (v & ((1u64 << n) - 1)); self.n += n; while self.n >= 8 { self.n -= 8; self.o.push((self.a >> self.n) as u8); } self.a &= (1 << self.n) - 1; } fn align(&mut self) { if self.n > 0 { let k = 8 - self.n; self.put(0, k); } } }
    let ch = if b.r.is_empty() { 1 } else { 2 }; let bs = 4096usize; let sc = (1i64 << (bits - 1)) as f32; let q = |x: &[f32]| -> Vec<i64> { x.iter().map(|v| ((v * sc).round() as i64).clamp(-(sc as i64), sc as i64 - 1)).collect() };
    let s: Vec<Vec<i64>> = if ch == 1 { vec![q(&b.l)] } else { vec![q(&b.l), q(&b.r)] }; let n = b.l.len(); let sr = b.sr as u64;
    let mut w = W { o: b"fLaC".to_vec(), a: 0, n: 0 }; w.put(0x80, 8); w.put(34, 24); w.put(bs as u64, 16); w.put(bs as u64, 16); w.put(0, 24); w.put(0, 24); w.put(sr, 20); w.put(ch - 1, 3); w.put(bits as u64 - 1, 5); w.put(n as u64, 36); for _ in 0..16 { w.put(0, 8); }
    let crc8 = |d: &[u8]| d.iter().fold(0u8, |mut c, b| { c ^= b; for _ in 0..8 { c = if c & 0x80 != 0 { (c << 1) ^ 7 } else { c << 1 }; } c });
    let t16: Vec<u16> = (0..256u32).map(|i| { let mut c = (i << 8) as u16; for _ in 0..8 { c = if c & 0x8000 != 0 { (c << 1) ^ 0x8005 } else { c << 1 }; } c }).collect();
    for (fi, st) in (0..n).step_by(bs).enumerate() { let e = (st + bs).min(n); let len = e - st; let f0 = w.o.len();
        w.put(0xfff8, 16); w.put(7, 4); w.put(0, 4); w.put(ch - 1, 4); w.put(if bits == 16 { 4 } else { 6 }, 3); w.put(0, 1);
        let v = fi as u64; if v < 0x80 { w.put(v, 8) } else if v < 0x800 { w.put(0xc0 | v >> 6, 8); w.put(0x80 | v & 63, 8) } else if v < 0x10000 { w.put(0xe0 | v >> 12, 8); w.put(0x80 | v >> 6 & 63, 8); w.put(0x80 | v & 63, 8) } else { w.put(0xf0 | v >> 18, 8); w.put(0x80 | v >> 12 & 63, 8); w.put(0x80 | v >> 6 & 63, 8); w.put(0x80 | v & 63, 8) }
        w.put(len as u64 - 1, 16); let c = crc8(&w.o[f0..]); w.put(c as u64, 8);
        for x in &s { let x = &x[st..e];
            if x.iter().all(|v| *v == x[0]) { w.put(0, 8); w.put(x[0] as u64, bits); continue; }
            let mut res = vec![x.to_vec()]; for o in 1..=4usize.min(len.saturating_sub(1)) { let p = &res[o - 1]; let d: Vec<i64> = p.windows(2).map(|w| w[1] - w[0]).collect(); res.push(d); }
            let ord = (0..res.len()).min_by_key(|o| res[*o].iter().map(|v| v.unsigned_abs()).sum::<u64>() + *o as u64).unwrap(); let r = &res[ord];
            w.put(0b0001000 << 1 | (ord as u64) << 1, 8); for i in 0..ord { w.put(x[i] as u64, bits); }
            let po = if len % 64 == 0 && len >= 512 { 4 } else { 0 }; w.put(1, 2); w.put(po, 4); let ps = len >> po; let mut i = 0;
            for p in 0..1usize << po { let c = if p == 0 { ps - ord } else { ps }; let seg = &r[i..i + c]; i += c; let z = |v: i64| ((v << 1) ^ (v >> 63)) as u64; let mean = seg.iter().map(|v| z(*v)).sum::<u64>() / c.max(1) as u64; let k = (64 - mean.leading_zeros()).saturating_sub(1).min(30);
                w.put(k as u64, 5); for v in seg { let u = z(*v); let mut h = u >> k; while h >= 32 { w.put(0, 32); h -= 32; } w.put(1, h as u32 + 1); w.put(u & ((1 << k) - 1), k); } } }
        w.align(); let c = w.o[f0..].iter().fold(0u16, |c, b| (c << 8) ^ t16[((c >> 8) as u8 ^ b) as usize]); w.put(c as u64, 16); }
    w.o
}
