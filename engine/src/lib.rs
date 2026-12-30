//! C-ABI surface used by the AudioWorklet (real-time) and the background worker (offline).
pub mod dsp; pub mod engine; pub mod fx; pub mod inst; pub mod offline; pub mod params;
use engine::*; use inst::{Buf, Pcm, Take}; use std::rc::Rc;

pub struct Host { pub e: Engine, scratch: Vec<f64>, out: Vec<f32>, bytes: Vec<u8>, io: Vec<f32>, load: Option<(u32, Buf)>, load16: Option<(u32, Pcm)>, pcm: std::collections::HashMap<u32, Rc<Pcm>> }
static mut H: Option<Host> = None;
#[allow(static_mut_refs)]
fn h() -> &'static mut Host { unsafe { H.as_mut().expect("init") } }
fn arr(n: usize) -> &'static [f64] { &h().scratch[..n] }
fn ret(v: Vec<f32>) -> usize { h().out = v; h().out.len() }

macro_rules! api { ($($(#[$m:meta])* fn $n:ident($($a:ident:$t:ty),*) $(-> $r:ty)? $b:block)*) => { $($(#[$m])* #[no_mangle] pub extern "C" fn $n($($a:$t),*) $(-> $r)? $b)* } }
api! {
    fn init(sr: f32) { unsafe { H = Some(Host { e: Engine::new(sr), scratch: vec![0.0; 4096], out: vec![], bytes: vec![], io: vec![0.0; 128 * 4], load: None, load16: None, pcm: Default::default() }); } }
    fn scratch(n: usize) -> *mut f64 { let s = &mut h().scratch; if s.len() < n { s.resize(n, 0.0); } s.as_mut_ptr() }
    fn out_ptr() -> *const f32 { h().out.as_ptr() }
    fn bytes_ptr() -> *const u8 { h().bytes.as_ptr() }
    fn io_ptr() -> *mut f32 { h().io.as_mut_ptr() }
    fn catalog(w: u32) -> usize { let k = if w == 0 { &h().e.fxk } else { &h().e.ink }; h().bytes = params::to_json(k).into_bytes(); h().bytes.len() }
    // audio buffers, filled in chunks so the audio thread never stalls
    fn buf_begin(id: u32, n: usize, ch: u32, sr: f32) { h().load = Some((id, Buf { l: Vec::with_capacity(n), r: Vec::with_capacity(if ch > 1 { n } else { 0 }), sr })); }
    fn buf_chunk(ch: u32, n: usize) -> *mut f32 { let b = &mut h().load.as_mut().unwrap().1; let v = if ch == 0 { &mut b.l } else { &mut b.r }; let s = v.len(); v.resize(s + n, 0.0); unsafe { v.as_mut_ptr().add(s) } }
    fn buf_end() { if let Some((id, b)) = h().load.take() { h().e.bufs.insert(id, Rc::new(b)); } }
    fn pcm_begin(id: u32, n: usize, ch: u32, sr: f32) { h().load16 = Some((id, Pcm { l: Vec::with_capacity(n), r: Vec::with_capacity(if ch > 1 { n } else { 0 }), sr })); }
    fn pcm_chunk(ch: u32, n: usize) -> *mut i16 { let b = &mut h().load16.as_mut().unwrap().1; let v = if ch == 0 { &mut b.l } else { &mut b.r }; let s = v.len(); v.resize(s + n, 0); unsafe { v.as_mut_ptr().add(s) } }
    fn pcm_end() { if let Some((id, b)) = h().load16.take() { h().pcm.insert(id, Rc::new(b)); } }
    fn buf_free(id: u32) { h().e.bufs.remove(&id); h().pcm.remove(&id); }
    fn buf_len(id: u32) -> usize { h().e.bufs.get(&id).map_or(0, |b| b.l.len()) }
    fn buf_ptr(id: u32, ch: u32) -> *const f32 { h().e.bufs.get(&id).map_or(std::ptr::null(), |b| if ch == 0 { b.l.as_ptr() } else { b.right().as_ptr() }) }
    fn buf_stereo(id: u32) -> u32 { h().e.bufs.get(&id).map_or(0, |b| !b.r.is_empty() as u32) }
    // graph
    fn track_add(id: u32, kind: u32) { h().e.add_track(id, kind as u8); }
    fn track_del(id: u32) { h().e.del_track(id); }
    fn track_mix(id: u32, vol: f32, pan: f32, audible: u32, mon: u32) { if let Some(t) = h().e.tr(id) { t.vol = vol; t.pan = pan; t.audible = audible > 0; t.mon = mon as u8; } }
    fn track_route(id: u32, out: u32, n: usize) { let a = arr(n * 3); if let Some(t) = h().e.tr(id) { t.out = out; let mut old = std::mem::take(&mut t.sends);
        for c in a.chunks(3) { let d = c[0] as u32; let mut s = match old.iter().position(|s| s.dest == d) { Some(i) => old.swap_remove(i), None => mk_send(d) }; s.db = c[1] as f32; s.pre = c[2] > 0.5; t.sends.push(s); } } h().e.relink(); }
    fn track_clips(id: u32, n: usize) { let a = arr(n * 13); if let Some(t) = h().e.tr(id) { t.clips = a.chunks(13).map(|c| Clip { start: c[0] as i64, len: c[1] as i64, buf: c[2] as u32, off: c[3], rate: c[4], gain: c[5] as f32, fin: c[6] as i64, fout: c[7] as i64, cin: c[8] as u8, cout: c[9] as u8, rev: c[10] > 0.5, lp: c[11], pan: c[12] as f32 }).collect(); } }
    fn track_notes(id: u32, n: usize) { let a = arr(n * 4); if let Some(t) = h().e.tr(id) { let mut v: Vec<Ev> = Vec::with_capacity(n * 2); for c in a.chunks(4) { v.push(Ev { t: c[0] as i64, n: c[2] as i32, v: (c[3] as f32).max(0.004) }); v.push(Ev { t: (c[1] as i64).max(c[0] as i64 + 1), n: c[2] as i32, v: 0.0 }); }
        v.sort_by(|a, b| a.t.cmp(&b.t).then((a.v > 0.0).cmp(&(b.v > 0.0)))); t.evs = v; if let Some(i) = &mut t.inst { if !h().e.playing { for n in 0..128 { i.off(n); } } } } }
    fn track_inst(id: u32, kind: i32) { let e = &mut h().e; let sr = e.sr; let k = e.ink.get(kind.max(0) as usize).map(|k| (k.id, k.params.iter().map(|p| p.def).collect::<Vec<_>>())); if let (Some(t), Some((k, d))) = (e.tr(id), k) { if t.ik != kind { t.ik = kind; t.inst = inst::make(k, sr); t.ip = d; } } }
    fn inst_params(id: u32, n: usize) { let a = arr(n); if let Some(t) = h().e.tr(id) { for (d, s) in t.ip.iter_mut().zip(a) { *d = *s as f32; } } }
    fn inst_sample(id: u32, buf: u32) { let e = &mut h().e; let b = e.bufs.get(&buf).cloned(); if let Some(i) = e.tr(id).and_then(|t| t.inst.as_mut()) { i.sample(b); } }
    fn inst_part(id: u32, i: usize, buf: u32) { let b = match (h().pcm.get(&buf), h().e.bufs.get(&buf)) { (Some(b), _) => Take::I(b.clone()), (_, Some(b)) => Take::F(b.clone()), _ => Take::None }; if let Some(t) = h().e.tr(id).and_then(|t| t.inst.as_mut()) { t.part(i, b); } }
    fn inst_zones(id: u32, n: usize) { let a = arr(n * inst::ZONE).to_vec(); if let Some(i) = h().e.tr(id).and_then(|t| t.inst.as_mut()) { i.zones(&a); } }
    fn live_note(id: u32, n: i32, v: f32) { if let Some(t) = h().e.tr(id) { let p = t.ip.clone(); if let Some(i) = &mut t.inst { if v > 0.0 { i.on(n, v, &p) } else { i.off(n) } t_wake(t); } } }
    fn fx_sync(id: u32, n: usize) { let a = arr(n * 4).to_vec(); h().e.fx_sync(id, &a); }
    fn fx_params(id: u32, uid: u32, n: usize) { let a = arr(n); if let Some(s) = h().e.tr(id).and_then(|t| t.fx.iter_mut().find(|s| s.uid == uid)) { for (d, s) in s.tgt.iter_mut().zip(a) { *d = *s as f32; } } }
    fn auto_clear(id: u32) { if let Some(t) = h().e.tr(id) { t.autos.clear(); } }
    fn auto_add(id: u32, kind: u32, uid: u32, param: usize, n: usize) { let a = arr(n * 2); if let Some(t) = h().e.tr(id) { t.autos.push(Auto { kind: kind as u8, uid, param, pts: a.chunks(2).map(|c| (c[0] as i64, c[1] as f32)).collect() }); } }
    // transport
    fn tempo_map(n: usize, num: f64, den: f64) { let e = &mut h().e; e.tempo = arr(n * 3).chunks(3).map(|c| (c[0] as i64, c[1], c[2])).collect(); e.sig = (num, den); }
    fn play(from: f64, pre: f64) { h().e.play(from as i64, pre as i64); }
    fn stop() { h().e.stop(); }
    fn seek(p: f64) { let e = &mut h().e; e.silence(); e.pos = p as i64; e.audible_from = i64::MIN; }
    fn set_loop(on: u32, a: f64, b: f64) { let e = &mut h().e; e.loop_on = on > 0; e.ls = a as i64; e.le = b as i64; }
    fn set_metro(g: f32) { h().e.metro = g; }
    fn preview(buf: u32, off: f64, g: f32) { let e = &mut h().e; e.prev = e.bufs.get(&buf).map(|b| (b.clone(), off, g)); }
    fn set_scope(id: u32) { h().e.scope_id = id; }
    fn set_offline(on: u32) { h().e.offline = on > 0; }
    fn loud_reset() { let e = &mut h().e; e.loud = dsp::Loudness::new(e.sr); }
    fn latency() -> usize { h().e.latency() }
    fn pos() -> f64 { h().e.pos as f64 }
    fn passes() -> u32 { h().e.passes }
    /// io layout: inL | inR | outL | outR (128 each)
    fn process(n: usize, input: u32) { let h = h(); let (i, o) = h.io.split_at_mut(256); let (a, b) = i.split_at(128); let (l, r) = o.split_at_mut(128); let k = if input > 0 { n } else { 0 }; h.e.process(&a[..k], &b[..k], &mut l[..n], &mut r[..n]); }
    /// [pos, playing, momentary, short, integrated, truepeak, lra, passes, nTracks, (id, pkL, pkR)*, nFx, (uid, gr)*]
    fn meters() -> usize { let e = &mut h().e; let mut v = vec![0.0, e.playing as u8 as f32, e.loud.momentary, e.loud.short, e.loud.integrated, dsp::lin2db(e.loud.tp), e.loud.lra, e.passes as f32, e.tracks.len() as f32];
        for t in e.tracks.iter_mut().flatten() { v.extend([t.id as f32, t.pk[0], t.pk[1]]); t.pk = [0.0; 2]; } let c = v.len(); v.push(0.0); for t in e.tracks.iter().flatten() { for s in &t.fx { v.extend([s.uid as f32, s.gr_()]); v[c] += 1.0; } } ret(v) }
    fn scope_read() -> usize { let e = &h().e; let mut v = Vec::with_capacity(8192); v.extend_from_slice(&e.scope[e.sw..]); v.extend_from_slice(&e.scope[..e.sw]); ret(v) }
    // offline tools
    fn op_stats(b: u32) -> usize { let b = bf(b); ret(offline::stats(&b)) }
    fn op_tempo(b: u32) -> usize { let b = bf(b); ret(offline::tempo(&b)) }
    fn op_key(b: u32) -> usize { let b = bf(b); ret(offline::key(&b)) }
    fn op_onsets(b: u32, s: f32) -> usize { let b = bf(b); ret(offline::onsets(&b, s)) }
    fn op_regions(b: u32, thr: f32, sil: f32, pad: f32, min: f32) -> usize { let b = bf(b); ret(offline::regions(&b, thr, sil, pad, min)) }
    fn op_notes(b: u32) -> usize { let b = bf(b); ret(offline::notes(&b)) }
    fn op_spectrogram(b: u32, s: usize, n: usize, c: usize, r: usize) -> usize { let b = bf(b); ret(offline::spectrogram(&b, s, n, c, r)) }
    fn op_stretch(b: u32, to: u32, ratio: f64, semi: f64, mode: u32) { let r = offline::stretch(&bf(b), ratio, semi, mode); h().e.bufs.insert(to, Rc::new(r)); }
    fn op_denoise(b: u32, to: u32, s: usize, e: usize, amt: f32, sens: f32) { let r = offline::denoise(&bf(b), s, e, amt, sens); h().e.bufs.insert(to, Rc::new(r)); }
    fn op_resample(b: u32, to: u32, sr: f32) { let b = bf(b); let k = (b.sr / sr) as f64; let r = Buf { l: offline::resample(&b.l, k), r: if b.r.is_empty() { vec![] } else { offline::resample(&b.r, k) }, sr }; h().e.bufs.insert(to, Rc::new(r)); }
    fn op_flac(b: u32, bits: u32) -> usize { h().bytes = offline::flac(&bf(b), bits); h().bytes.len() }
}
fn bf(id: u32) -> Rc<Buf> { h().e.bufs.get(&id).cloned().unwrap_or_else(|| Rc::new(Buf { l: vec![0.0; 8], r: vec![], sr: 48000.0 })) }
