//! The mixer graph and transport. The same code drives real-time playback and offline export.
use crate::dsp::*;
use crate::fx::{self, Ctx, Fx};
use crate::inst::{self, Buf, Inst};
use crate::params::Kind;
use std::collections::HashMap;
use std::rc::Rc;

pub const BLK: usize = 128;
type B = [f32; BLK];

#[derive(Clone, Copy, Default)]
pub struct Clip { pub start: i64, pub len: i64, pub buf: u32, pub off: f64, pub rate: f64, pub gain: f32, pub fin: i64, pub fout: i64, pub cin: u8, pub cout: u8, pub rev: bool, pub lp: f64, pub pan: f32 }
#[derive(Clone, Copy)] pub struct Ev { pub t: i64, pub n: i32, pub v: f32 }
pub struct Auto { pub kind: u8, pub uid: u32, pub param: usize, pub pts: Vec<(i64, f32)> }
impl Auto { fn at(&self, t: i64) -> f32 {
    let i = self.pts.partition_point(|p| p.0 <= t);
    if i == 0 { return self.pts[0].1; } if i == self.pts.len() { return self.pts[i - 1].1; }
    let (a, b) = (self.pts[i - 1], self.pts[i]); a.1 + (b.1 - a.1) * ((t - a.0) as f64 / (b.0 - a.0).max(1) as f64) as f32 } }
#[derive(Default)] struct Link { d: Option<Box<(Delay, Delay)>>, n: usize }
impl Link {
    fn set(&mut self, n: usize) { if n != self.n { self.n = n; self.d = if n > 0 { Some(Box::new((Delay::new(n + 2), Delay::new(n + 2)))) } else { None }; } }
    #[inline] fn add(&mut self, l: &B, r: &B, dl: &mut B, dr: &mut B, n: usize, g0: f32, g1: f32) {
        let st = (g1 - g0) / n as f32;
        for i in 0..n { let g = g0 + st * i as f32; let (mut a, mut b) = (l[i] * g, r[i] * g);
            if let Some(d) = &mut self.d { d.0.push(a); d.1.push(b); a = d.0.at(self.n); b = d.1.at(self.n); } dl[i] += a; dr[i] += b; } }
}
pub struct Send { pub dest: u32, pub db: f32, pub pre: bool, cur: f32, link: Link }
pub struct Slot { pub uid: u32, pub kind: usize, pub on: bool, pub sc: u32, pub tgt: Vec<f32>, cur: Vec<f32>, step: Vec<bool>, f: Box<dyn Fx>, dirty: bool, active: f32, lag: Link }
impl Slot { pub fn gr_(&self) -> f32 { if self.on { self.f.gr() } else { 0.0 } } }
pub fn mk_send(dest: u32) -> Send { Send { dest, db: -90.0, pre: false, cur: 0.0, link: Link::default() } }
pub fn t_wake(t: &mut Track) { t.quiet = 0; }
pub struct Track {
    pub id: u32, pub kind: u8, pub vol: f32, pub pan: f32, pub audible: bool, pub out: u32, pub sends: Vec<Send>, pub clips: Vec<Clip>, pub evs: Vec<Ev>, pub fx: Vec<Slot>,
    pub inst: Option<Box<dyn Inst>>, pub ik: i32, pub ip: Vec<f32>, pub autos: Vec<Auto>, /// 0 off, 1 stereo, 2 left input, 3 right input
    pub mon: u8, pub avol: Option<f32>, pub apan: Option<f32>,
    inl: B, inr: B, ol: B, or: B, gl: f32, gr: f32, link: Link, lat_in: usize, lat_out: usize, pub pk: [f32; 2], quiet: usize, fresh: bool,
}
impl Track { fn new(id: u32, kind: u8) -> Self { Track { id, kind, vol: 0.0, pan: 0.0, audible: true, out: 0, sends: vec![], clips: vec![], evs: vec![], fx: vec![], inst: None, ik: -1, ip: vec![], autos: vec![], mon: 0, avol: None, apan: None,
    inl: [0.0; BLK], inr: [0.0; BLK], ol: [0.0; BLK], or: [0.0; BLK], gl: 0.0, gr: 0.0, link: Link::default(), lat_in: 0, lat_out: 0, pk: [0.0; 2], quiet: 0, fresh: true } } }

pub struct Engine {
    pub sr: f32, pub pos: i64, pub playing: bool, pub loop_on: bool, pub ls: i64, pub le: i64, pub passes: u32, pub audible_from: i64,
    pub tracks: Vec<Option<Box<Track>>>, order: Vec<usize>, pub bufs: HashMap<u32, Rc<Buf>>, pub tempo: Vec<(i64, f64, f64)>, pub sig: (f64, f64),
    pub metro: f32, click: (f32, f32, f32), pub prev: Option<(Rc<Buf>, f64, f32)>, pub loud: Loudness, pub fxk: Vec<Kind>, pub ink: Vec<Kind>,
    pub scope: Vec<f32>, pub sw: usize, pub scope_id: u32, pub offline: bool,
}

impl Engine {
    pub fn new(sr: f32) -> Self {
        let mut e = Engine { sr, pos: 0, playing: false, loop_on: false, ls: 0, le: 0, passes: 0, audible_from: i64::MIN, tracks: vec![], order: vec![], bufs: HashMap::new(), tempo: vec![(0, 0.0, 120.0)], sig: (4.0, 4.0),
            metro: 0.0, click: (1.0, 0.0, 0.0), prev: None, loud: Loudness::new(sr), fxk: fx::catalog(), ink: inst::catalog(), scope: vec![0.0; 8192], sw: 0, scope_id: 0, offline: false };
        e.add_track(0, 3); e
    }
    pub fn idx(&self, id: u32) -> Option<usize> { self.tracks.iter().position(|t| t.as_ref().map_or(false, |t| t.id == id)) }
    pub fn tr(&mut self, id: u32) -> Option<&mut Track> { self.tracks.iter_mut().flatten().find(|t| t.id == id).map(|b| b.as_mut()) }
    pub fn add_track(&mut self, id: u32, kind: u8) { if self.idx(id).is_none() { self.tracks.push(Some(Box::new(Track::new(id, kind)))); self.relink(); } }
    pub fn del_track(&mut self, id: u32) { if id != 0 { self.tracks.retain(|t| t.as_ref().unwrap().id != id); self.relink(); } }
    /// Topological order + automatic delay compensation for every connection.
    pub fn relink(&mut self) {
        let n = self.tracks.len(); let ids: Vec<u32> = self.tracks.iter().map(|t| t.as_ref().unwrap().id).collect(); let ix = |id: u32| ids.iter().position(|x| *x == id);
        let mut src: Vec<Vec<usize>> = vec![vec![]; n];
        for (i, t) in self.tracks.iter().enumerate() { let t = t.as_ref().unwrap(); if t.id == 0 { for s in &t.fx { if let Some(q) = ix(s.sc) { if s.sc != 0 { src[i].push(q); } } } continue; }
            if let Some(d) = ix(t.out) { src[d].push(i); } for s in &t.sends { if let Some(d) = ix(s.dest) { src[d].push(i); } } for s in &t.fx { if s.sc != 0 { if let Some(q) = ix(s.sc) { src[i].push(q); } } } }
        let mut st = vec![0u8; n]; self.order.clear();
        fn visit(i: usize, src: &[Vec<usize>], st: &mut [u8], o: &mut Vec<usize>) { if st[i] != 0 { return; } st[i] = 1; for &s in &src[i] { visit(s, src, st, o); } st[i] = 2; o.push(i); }
        let m = ix(0).unwrap(); for i in 0..n { if i != m { visit(i, &src, &mut st, &mut self.order); } } visit(m, &src, &mut st, &mut self.order);
        let mut li = vec![0usize; n]; let mut lo = vec![0usize; n];
        for &i in &self.order { li[i] = src[i].iter().map(|s| lo[*s]).max().unwrap_or(0); let t = self.tracks[i].as_ref().unwrap(); lo[i] = li[i] + t.fx.iter().filter(|s| s.on).map(|s| s.f.latency()).sum::<usize>(); }
        for i in 0..n { let t = self.tracks[i].as_mut().unwrap(); t.lat_in = li[i]; t.lat_out = lo[i]; if t.id == 0 { continue; }
            if let Some(d) = ix(t.out) { t.link.set(li[d].saturating_sub(lo[i])); } for s in &mut t.sends { if let Some(d) = ix(s.dest) { s.link.set(li[d].saturating_sub(lo[i])); } }
            let mut at = li[i]; for s in &mut t.fx { if s.sc != 0 { if let Some(q) = ix(s.sc) { s.lag.set(at.saturating_sub(lo[q])); } } if s.on { at += s.f.latency(); } } }
    }
    pub fn latency(&self) -> usize { self.tracks.iter().flatten().find(|t| t.id == 0).map_or(0, |t| t.lat_out) }
    /// chain items: [uid, kind, on, sidechain]
    pub fn fx_sync(&mut self, id: u32, items: &[f64]) {
        let sr = self.sr; let defs: Vec<(Vec<f32>, Vec<bool>, &'static str)> = self.fxk.iter().map(|k| (k.params.iter().map(|p| p.def).collect(), k.params.iter().map(|p| p.stepped()).collect(), k.id)).collect();
        if let Some(t) = self.tr(id) { let mut old = std::mem::take(&mut t.fx);
            for c in items.chunks(4) { let (u, k) = (c[0] as u32, c[1] as usize); if k >= defs.len() { continue; }
                let mut s = match old.iter().position(|s| s.uid == u && s.kind == k) { Some(i) => old.swap_remove(i), None => Slot { uid: u, kind: k, on: true, sc: 0, tgt: defs[k].0.clone(), cur: defs[k].0.clone(), step: defs[k].1.clone(), f: fx::make(defs[k].2, sr).unwrap(), dirty: true, active: c[2] as f32, lag: Link::default() } };
                s.on = c[2] > 0.5; s.sc = c[3] as u32; t.fx.push(s); }
            t.quiet = 0; }
        self.relink();
    }
    pub fn beat_at(&self, s: i64) -> (f64, f64) { let i = self.tempo.partition_point(|p| p.0 <= s).max(1) - 1; let p = self.tempo[i]; (p.1 + (s - p.0) as f64 / self.sr as f64 * p.2 / 60.0, p.2) }
    pub fn play(&mut self, from: i64, pre: i64) { self.silence(); self.pos = from - pre; self.audible_from = from; self.playing = true; self.passes = 0; }
    pub fn stop(&mut self) { self.playing = false; self.silence(); }
    pub fn silence(&mut self) { for t in self.tracks.iter_mut().flatten() { if let Some(i) = &mut t.inst { for n in 0..128 { i.off(n); } if self.offline { i.kill(); } } } }

    /// Render `l.len()` frames (any size), with live input available for monitoring.
    pub fn process(&mut self, il: &[f32], ir: &[f32], l: &mut [f32], r: &mut [f32]) {
        let mut d = 0;
        while d < l.len() {
            let mut n = (l.len() - d).min(BLK);
            if self.playing {
                if self.loop_on && self.le > self.ls + 256 && self.pos < self.le { n = n.min((self.le - self.pos) as usize); }
                if self.pos < self.audible_from { n = n.min((self.audible_from - self.pos) as usize); }
            }
            let (a, b) = if il.len() >= d + n { (&il[d..d + n], &ir[d..d + n]) } else { (&[][..], &[][..]) };
            self.block(n, a, b, &mut l[d..d + n], &mut r[d..d + n]);
            d += n;
            if self.playing { self.pos += n as i64; if self.loop_on && self.le > self.ls + 256 && self.pos == self.le { self.pos = self.ls; self.passes += 1; self.silence(); } }
        }
    }
    fn block(&mut self, n: usize, il: &[f32], ir: &[f32], outl: &mut [f32], outr: &mut [f32]) {
        let (beat, bpm) = self.beat_at(self.pos); let live = self.playing && self.pos >= self.audible_from; let (pos, sr) = (self.pos, self.sr);
        for oi in 0..self.order.len() {
            let i = self.order[oi]; let mut t = self.tracks[i].take().unwrap();
            let (mut l, mut r) = (t.inl, t.inr); t.inl[..n].fill(0.0); t.inr[..n].fill(0.0);
            // automation
            t.avol = None; t.apan = None;
            for a in &t.autos { if a.pts.is_empty() { continue; } let v = a.at(pos + n as i64);
                match a.kind { 0 => t.avol = Some(v), 1 => t.apan = Some(v), 2 => if let Some(s) = t.sends.get_mut(a.param) { s.db = v; },
                    3 => if let Some(s) = t.fx.iter_mut().find(|s| s.uid == a.uid) { if let Some(q) = s.tgt.get_mut(a.param) { *q = v; } }, _ => if let Some(q) = t.ip.get_mut(a.param) { *q = v; } } }
            if t.kind == 0 {
                if live { for c in &t.clips { if c.start < pos + n as i64 && c.start + c.len > pos { if let Some(b) = self.bufs.get(&c.buf) { render_clip(c, b, sr, pos, n, &mut l, &mut r); } } } }
                if t.mon > 0 && !il.is_empty() { let (a, b) = match t.mon { 2 => (il, il), 3 => (ir, ir), _ => (il, ir) }; for k in 0..n { l[k] += a[k]; r[k] += b[k]; } }
            } else if t.kind == 1 { if let Some(ins) = &mut t.inst {
                let mut at = 0usize;
                if live { let mut e = t.evs.partition_point(|e| e.t < pos); while e < t.evs.len() && t.evs[e].t < pos + n as i64 { let ev = t.evs[e]; let o = (ev.t - pos) as usize;
                    if o > at { ins.run(&t.ip, &mut l[at..o], &mut r[at..o], bpm as f32); at = o; } if ev.v > 0.0 { ins.on(ev.n, ev.v, &t.ip); } else { ins.off(ev.n); } e += 1; } }
                ins.run(&t.ip, &mut l[at..n], &mut r[at..n], bpm as f32); } }
            let silent = l[..n].iter().chain(&r[..n]).all(|x| x.abs() < 1e-7);
            if silent { t.quiet += n; } else { t.quiet = 0; }
            if t.quiet < (sr * 12.0) as usize || t.kind == 3 {
                for s in &mut t.fx {
                    let mut scl = [0.0; BLK]; let mut scr = [0.0; BLK];
                    let has = s.sc != 0 && match self.tracks.iter().flatten().find(|q| q.id == s.sc) { Some(q) => { s.lag.add(&q.ol, &q.or, &mut scl, &mut scr, n, 1.0, 1.0); true } None => false };
                    if !s.on && s.active <= 0.0 { continue; }
                    for k in 0..s.tgt.len() { if s.cur[k] != s.tgt[k] { let d = s.tgt[k] - s.cur[k]; s.cur[k] = if s.step[k] || t.fresh || d.abs() < 1e-3 * (1.0 + s.tgt[k].abs()) { s.tgt[k] } else { s.cur[k] + d * 0.3 }; s.dirty = true; } }
                    let c = Ctx { sr, bpm: bpm as f32, beat, playing: self.playing, sc: if has { Some((&scl[..n], &scr[..n])) } else { None } };
                    if s.dirty { s.f.prep(&s.cur, &c); s.dirty = false; }
                    let to = if s.on { 1.0 } else { 0.0 };
                    if s.active == to { s.f.run(&s.cur, &mut l[..n], &mut r[..n], &c); }
                    else { let (dl, dr) = (l, r); s.f.run(&s.cur, &mut l[..n], &mut r[..n], &c); let a0 = s.active; let a1 = if to > a0 { (a0 + 0.25).min(1.0) } else { (a0 - 0.25).max(0.0) };
                        for k in 0..n { let a = a0 + (a1 - a0) * k as f32 / n as f32; l[k] = dl[k] + (l[k] - dl[k]) * a; r[k] = dr[k] + (r[k] - dr[k]) * a; } s.active = a1; }
                }
                for k in 0..n { if !l[k].is_finite() { l[k] = 0.0; } if !r[k].is_finite() { r[k] = 0.0; } }
            }
            let vol = t.avol.unwrap_or(t.vol); let on = if t.audible && vol > -89.0 { 1.0 } else { 0.0 };
            for s in &mut t.sends { if !s.pre { continue; } let g = if s.db > -89.0 && t.audible { db2lin(s.db) } else { 0.0 }; if let Some(d) = self.tracks.iter_mut().flatten().find(|q| q.id == s.dest) { s.link.add(&l, &r, &mut d.inl, &mut d.inr, n, s.cur, g); } s.cur = g; }
            let th = (t.apan.unwrap_or(t.pan).clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4; let v = db2lin(vol) * on * std::f32::consts::SQRT_2; let (g1, g2) = (v * th.cos(), v * th.sin());
            if t.fresh { t.gl = g1; t.gr = g2; t.fresh = false; for s in &mut t.sends { s.cur = db2lin(s.db) * on; } }
            let (d1, d2) = ((g1 - t.gl) / n as f32, (g2 - t.gr) / n as f32);
            for k in 0..n { l[k] *= t.gl + d1 * k as f32; r[k] *= t.gr + d2 * k as f32; t.pk[0] = t.pk[0].max(l[k].abs()); t.pk[1] = t.pk[1].max(r[k].abs()); }
            t.gl = g1; t.gr = g2;
            for s in &mut t.sends { if s.pre { continue; } let g = if s.db > -89.0 { db2lin(s.db) } else { 0.0 }; if let Some(d) = self.tracks.iter_mut().flatten().find(|q| q.id == s.dest) { s.link.add(&l, &r, &mut d.inl, &mut d.inr, n, s.cur, g); } s.cur = g; }
            if t.kind != 3 { let o = t.out; let k = self.tracks.iter().position(|q| q.as_ref().map_or(false, |q| q.id == o)).or_else(|| self.tracks.iter().position(|q| q.as_ref().map_or(false, |q| q.id == 0))); if let Some(k) = k { let d = self.tracks[k].as_mut().unwrap(); t.link.add(&l, &r, &mut d.inl, &mut d.inr, n, 1.0, 1.0); } }
            if t.id == self.scope_id { for k in 0..n { self.scope[self.sw] = l[k]; self.scope[self.sw + 1] = r[k]; self.sw = (self.sw + 2) & 8191; } }
            if t.kind == 3 { outl.copy_from_slice(&l[..n]); outr.copy_from_slice(&r[..n]); }
            t.ol = l; t.or = r; self.tracks[i] = Some(t);
        }
        if self.playing || self.offline { self.loud.feed(outl, outr); }
        // things that are heard but never exported
        if self.playing && self.metro > 0.0 || self.pos < self.audible_from && self.playing {
            let u = 4.0 / self.sig.1; let per = bpm / 60.0 / sr as f64 / u; let b = beat / u; let nx = (b - 1e-7).ceil(); let o = ((nx - b) / per).max(0.0) as usize;
            for k in 0..n { if k == o { let acc = (nx.rem_euclid(self.sig.0)) < 0.5; self.click = (0.0, if acc { 1760.0 } else { 1175.0 }, 0.0); } if self.click.0 < 0.06 { self.click.0 += 1.0 / sr; let y = (self.click.0 * self.click.1 * TAU).sin() * (-self.click.0 / 0.012).exp() * self.metro.max(0.25); outl[k] += y; outr[k] += y; } }
        }
        if let Some((b, p, g)) = &mut self.prev { let last = b.l.len() as f64 - 3.0; let br = b.right(); let st = b.sr as f64 / sr as f64;
            for k in 0..n { if *p >= last { break; } let i = (*p as usize).max(1); let f = (*p - i as f64).max(0.0) as f32; outl[k] += hermite(b.l[i - 1], b.l[i], b.l[i + 1], b.l[i + 2], f) * *g; outr[k] += hermite(br[i - 1], br[i], br[i + 1], br[i + 2], f) * *g; *p += st; }
            if *p >= last { self.prev = None; } }
    }
}

#[inline(always)] fn curve(k: u8, x: f32) -> f32 { match k { 0 => x, 1 => (x * std::f32::consts::FRAC_PI_2).sin(), 2 => x * x, _ => x * x * (3.0 - 2.0 * x) } }
fn render_clip(c: &Clip, b: &Buf, sr: f32, pos: i64, n: usize, l: &mut B, r: &mut B) {
    let k0 = (c.start - pos).max(0) as usize; let k1 = ((c.start + c.len - pos).min(n as i64)) as usize; let step = c.rate * b.sr as f64 / sr as f64;
    let (bl, br) = (&b.l[..], b.right()); let last = bl.len() as i64 - 1; if last < 3 { return; }
    let (pl, pr) = (c.gain * (1.0 - c.pan).min(1.0), c.gain * (1.0 + c.pan).min(1.0));
    let exact = step == 1.0 && c.off.fract() == 0.0;
    for k in k0..k1 {
        let t = pos + k as i64 - c.start; let mut p = t as f64 * step;
        if c.lp > 1.0 { p %= c.lp; }
        let mut g = 1.0; if t < c.fin { g *= curve(c.cin, t as f32 / c.fin as f32); } let e = c.len - t; if e < c.fout { g *= curve(c.cout, e as f32 / c.fout as f32); }
        let q = if c.rev { c.off + (if c.lp > 1.0 { c.lp } else { c.len as f64 * step }) - 1.0 - p } else { c.off + p };
        if q < 0.0 || q > last as f64 { continue; }
        let i = q as i64;
        let (x, y) = if exact { (bl[i as usize], br[i as usize]) } else { let f = (q - i as f64) as f32; let at = |x: &[f32], o: i64| x[(i + o).clamp(0, last) as usize];
            (hermite(at(bl, -1), at(bl, 0), at(bl, 1), at(bl, 2), f), hermite(at(br, -1), at(br, 0), at(br, 1), at(br, 2), f)) };
        l[k] += x * g * pl; r[k] += y * g * pr;
    }
}
