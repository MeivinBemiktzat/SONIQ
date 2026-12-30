// Live audio: AudioContext, worklet, project→engine synchronisation, recording and MIDI input.
import { FX, INST, wasmBytes, pval } from './catalog';
import { media, onMedia, SR, addMedia } from './media';
import { S, track, nid, toast, toasts } from './store';
import { b2s, s2b, barLen, clipEnd } from './time';
import { zonesOf, padsOf, partsOf, partBytes, libInst, libBuf, isLibBuf, onLib, inUse, wanted, pcmOf, loadPart, ensureLib, loading, failed, PCM_CAP, type Pcm } from './library';
import type { Call, Project, Track, Id, Clip, Take } from './types';
declare const __WORKLET__: string;

export const live = { pos: 0, posAt: 0, playing: false, recording: false, m: -70, s: -70, i: -70, tp: -90, lra: 0, pk: new Map<Id, [number, number]>(), gr: new Map<Id, number>(), scope: new Float32Array(8192), inPk: 0, load: 0, scopeId: 0, cursor: 0 };
let ctx: AudioContext | null = null, node: AudioWorkletNode | null = null, starting: Promise<void> | null = null; const sent = new Set<Id>();
const smp = (beat: number, p: Project) => Math.round(b2s(beat, p.tempo) * SR);
const F = (a: number[]) => Float64Array.from(a);

// ── project → calls ──
const ekind = (t: Track) => t.kind === 'master' ? 3 : t.kind === 'bus' ? 2 : t.kind === 'inst' && !t.frozen ? 1 : 0;
export function audibleSet(p: Project) {
  const ok = new Set<Id>(); const solo = p.tracks.filter(t => t.solo && t.kind !== 'master'); const get = (i: Id) => p.tracks.find(t => t.id === i);
  if (!solo.length) p.tracks.forEach(t => { if (!t.mute) ok.add(t.id); });
  else { const down = (t: Track | undefined, s = 0) => { if (!t || s > 16) return; ok.add(t.id); down(get(t.out), s + 1); t.sends.forEach(x => down(get(x.dest), s + 1)); }; const up = (id: Id, s = 0) => { if (id !== 0 && s < 16) p.tracks.forEach(t => { if (t.out === id && t.kind !== 'master' && !t.mute) { ok.add(t.id); up(t.id, s + 1); } }); }; solo.forEach(t => { down(t); up(t.id); }); }
  ok.add(0); if (get(0)?.mute) ok.delete(0); return ok;
}
function clipsData(t: Track, p: Project) {
  if (t.frozen) { const m = media.get(t.frozen.buf); return m ? [smp(t.frozen.start, p), m.ch[0].length, t.frozen.buf, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0] : []; }
  const cs = t.clips.filter(c => c.kind === 'audio' && !c.mute && media.has(c.buf)).sort((a, b) => a.start - b.start); const o: number[] = [];
  const t0 = cs.map(c => b2s(c.start, p.tempo)), t1 = cs.map((c, i) => t0[i] + c.dur);
  cs.forEach((c, i) => { let { fin, fout, cin, cout } = c;
    // overlapping neighbours crossfade automatically with equal power
    const pv = i > 0 ? t1[i - 1] - t0[i] : 0, nx = i + 1 < cs.length ? t1[i] - t0[i + 1] : 0; if (pv > 0 && pv < c.dur && pv > fin) { fin = pv; cin = 1; } if (nx > 0 && nx < c.dur && nx > fout) { fout = nx; cout = 1; }
    const sr = media.get(c.buf)!.sr; o.push(Math.round(t0[i] * SR), Math.round(c.dur * SR), c.buf, Math.round(c.off * sr), c.rate, Math.pow(10, c.gain / 20), Math.round(fin * SR), Math.round(fout * SR), cin, cout, c.rev ? 1 : 0, c.loop ? Math.round(c.loop * sr) : 0, c.pan); });
  return o;
}
export function clipNotes(c: Clip) { const o: { s: number; e: number; p: number; v: number }[] = []; const L = c.loopLen && c.loopLen > 0 ? c.loopLen : Infinity; for (let r = 0; r < (L === Infinity ? 1 : Math.ceil(c.dur / L)); r++) for (const n of c.notes) { if (L !== Infinity && n.s >= L) continue; const s = n.s + (r ? r * L : 0); if (s >= c.dur || s < 0) continue; o.push({ s, e: Math.min(s + n.d, c.dur), p: n.p, v: n.v }); } return o; }
const notesData = (t: Track, p: Project) => t.clips.filter(c => c.kind === 'midi' && !c.mute).flatMap(c => clipNotes(c).flatMap(n => [smp(c.start + n.s, p), smp(c.start + n.e, p) - 1, n.p, n.v]));
function autoCalls(t: Track, p: Project): Call[] { const o: Call[] = [['auto_clear', [t.id], null, 1]]; for (const a of t.autos) { if (!a.pts.length) continue; const [k, x, y] = a.target.split(':'); let kind = 0, uid = 0, prm = 0;
  if (k === 'pan') kind = 1; else if (k === 'send') { kind = 2; prm = t.sends.findIndex(s => s.dest === +x); if (prm < 0) continue; } else if (k === 'fx') { if (t.frozen) continue; kind = 3; uid = +x; const f = t.fx.find(f => f.uid === uid); prm = f ? FX.find(q => q.id === f.type)!.params.findIndex(q => q.id === y) : -1; if (prm < 0) continue; } else if (k === 'inst') { kind = 4; prm = t.inst ? INST.find(q => q.id === t.inst!.type)!.params.findIndex(q => q.id === x) : -1; if (prm < 0) continue; }
  o.push(['auto_add', [t.id, kind, uid, prm, null], F([...a.pts].sort((m, n) => m.b - n.b).flatMap(q => [smp(q.b, p), q.v])), 2]); } return o; }
const mixCall = (t: Track, on: boolean): Call => ['track_mix', [t.id, t.vol, t.pan, on ? 1 : 0, t.mon && t.kind === 'audio' ? { stereo: 1, left: 2, right: 3 }[t.input] : 0], null, 1];
const routeCall = (t: Track): Call => ['track_route', [t.id, t.out, null], F(t.sends.flatMap(s => [s.dest, s.db, s.pre ? 1 : 0])), 3];
const fxOf = (t: Track) => t.frozen ? [] : t.fx;
const fxSync = (t: Track): Call => ['fx_sync', [t.id, null], F(fxOf(t).flatMap(f => [f.uid, FX.findIndex(k => k.id === f.type), f.on ? 1 : 0, f.sc])), 4];
const fxPrm = (t: Track, f: Track['fx'][0]): Call => ['fx_params', [t.id, f.uid, null], F(FX.find(k => k.id === f.type)!.params.map(d => pval(d, f.params))), 1];
function srcCalls(t: Track): Call[] { const i = t.inst!; if (i.type === 'sampler') return [['inst_sample', [t.id, i.sample || 0], null, 1]]; if (i.type !== 'multi') return []; const { bufs, zones } = zonesOf(i); return [['inst_sample', [t.id, 0], null, 1], ...bufs.map((b, k) => ['inst_part', [t.id, k, b], null, 1] as Call), ['inst_zones', [t.id, null], F(zones), 17]]; }
const instPrm = (t: Track): Call => ['inst_params', [t.id, null], F(INST.find(k => k.id === t.inst!.type)!.params.map(d => pval(d, t.inst!.params))), 1];
const instBufs = (t: Track): Id[] => t.inst ? [...(t.inst.sample ? [t.inst.sample] : []), ...Object.values(t.inst.pads || {}).filter((x): x is number => typeof x === 'number')] : [];
const instCalls = (t: Track): Call[] => t.inst && !t.frozen ? [['track_inst', [t.id, INST.findIndex(k => k.id === t.inst!.type)], null, 1], instPrm(t), ...srcCalls(t)] : [];
const tempoCall = (p: Project): Call => ['tempo_map', [null, p.num, p.den], F(p.tempo.flatMap(t => [smp(t.beat, p), t.beat, t.bpm])), 3];
const loopCall = (p: Project): Call => ['set_loop', [p.loop.on ? 1 : 0, smp(p.loop.start, p), smp(p.loop.end, p)], null, 1];
export function allCalls(p: Project): Call[] {
  const au = audibleSet(p); const o: Call[] = [tempoCall(p), loopCall(p)];
  for (const t of p.tracks) if (t.id) o.push(['track_add', [t.id, ekind(t)], null, 1]);
  for (const t of p.tracks) { o.push(mixCall(t, au.has(t.id)), ...instCalls(t), fxSync(t), ...fxOf(t).map(f => fxPrm(t, f)), ['track_clips', [t.id, null], F(clipsData(t, p)), 13], ['track_notes', [t.id, null], F(t.frozen ? [] : notesData(t, p)), 4]); if (t.id) o.push(routeCall(t)); o.push(...autoCalls(t, p)); }
  return o;
}
export const usedBufs = (p: Project) => [...new Set(p.tracks.flatMap(t => [...t.clips.filter(c => c.kind === 'audio').flatMap(c => [c.buf, ...(c.takes || []).map(k => k.buf)]), ...instBufs(t), ...(t.frozen ? [t.frozen.buf] : [])]))];
export const heardBufs = (p: Project) => [...new Set(p.tracks.flatMap(t => t.frozen ? [t.frozen.buf] : [...t.clips.filter(c => c.kind === 'audio').map(c => c.buf), ...instBufs(t), ...padsOf(t.inst).map(libBuf)]))];
function diff(a: Project, b: Project): Call[] {
  if (a.id !== b.id) return [...a.tracks.filter(t => t.id).map(t => ['track_del', [t.id], null, 1] as Call), ...allCalls(b)];
  const o: Call[] = []; const tm = a.tempo !== b.tempo || a.num !== b.num || a.den !== b.den; if (tm) o.push(tempoCall(b)); if (tm || a.loop !== b.loop) o.push(loopCall(b));
  if (a.tracks === b.tracks && !tm) return o;
  const A = new Map(a.tracks.map(t => [t.id, t])), B = new Map(b.tracks.map(t => [t.id, t])); const fresh = new Set<Id>();
  for (const t of a.tracks) { const n = B.get(t.id); if (!n || ekind(n) !== ekind(t)) { if (t.id) o.push(['track_del', [t.id], null, 1]); A.delete(t.id); } }
  for (const t of b.tracks) if (!A.has(t.id)) { o.push(['track_add', [t.id, ekind(t)], null, 1]); fresh.add(t.id); }
  const u1 = audibleSet(a), u2 = audibleSet(b);
  for (const t of b.tracks) { const x = fresh.has(t.id) ? null : A.get(t.id)!; if (x === t && !tm && u1.has(t.id) === u2.has(t.id)) continue; const fz = !x || x.frozen !== t.frozen;
    if (!x || x.vol !== t.vol || x.pan !== t.pan || x.mon !== t.mon || x.input !== t.input || x.autos !== t.autos || u1.has(t.id) !== u2.has(t.id)) o.push(mixCall(t, u2.has(t.id)));
    if (t.inst && (fz || x!.inst !== t.inst || x!.autos !== t.autos)) { const I = t.inst, X = x?.inst; const same = !fz && X && X.type === I.type && X.sample === I.sample && X.lib === I.lib && X.zones === I.zones && X.pads === I.pads; o.push(...(same ? [instPrm(t)] : instCalls(t))); }
    if (fz || x!.fx !== t.fx || x!.autos !== t.autos) { const X = new Map((x?.fx || []).map(f => [f.uid, f])); const shape = (z: Track) => fxOf(z).map(f => [f.uid, f.type, f.on, f.sc].join()).join('|'); if (fz || shape(x!) !== shape(t)) o.push(fxSync(t)); for (const f of fxOf(t)) if (fz || X.get(f.uid) !== f || x!.autos !== t.autos) o.push(fxPrm(t, f)); }
    if (fz || tm || x!.clips !== t.clips) { o.push(['track_clips', [t.id, null], F(clipsData(t, b)), 13]); if (t.kind === 'inst') o.push(['track_notes', [t.id, null], F(t.frozen ? [] : notesData(t, b)), 4]); }
    if (t.id && (!x || x.out !== t.out || x.sends !== t.sends || x.autos !== t.autos)) o.push(routeCall(t));
    if (fz || tm || x!.autos !== t.autos || x!.sends !== t.sends || x!.fx !== t.fx) o.push(...autoCalls(t, b)); }
  // tracks routed to a track that was just (re)created need their delay links rebuilt; relink() in the engine covers it
  return o;
}
const send = (calls: Call[]) => { if (node && calls.length) node.port.postMessage({ calls }); };
export const call = (f: string, ...args: number[]) => send([[f, args, null, 1]]);
function sendBuf(id: Id) { const m = media.get(id); if (!node || !m || sent.has(id)) return; sent.add(id); node.port.postMessage({ begin: id, n: m.ch[0].length, ch: m.ch.length, sr: m.sr }); const C = 1 << 18; m.ch.forEach((c, i) => { for (let k = 0; k < c.length; k += C) node!.port.postMessage({ chunk: c.slice(k, k + C), c: i }); }); node.port.postMessage({ end: id }); }
function sendPart(ref: string, m: Pcm) { const id = libBuf(ref); if (!node || sent.has(id)) return; sent.add(id); node.port.postMessage({ begin: id, n: m.ch[0].length, ch: m.ch.length, sr: m.sr, pcm: 1 }); const C = 1 << 18; m.ch.forEach((c, i) => { for (let k = 0; k < c.length; k += C) node!.port.postMessage({ pcm: c.slice(k, k + C), c: i }); }); node.port.postMessage({ end: id, pcm: 1 }); }
/** every recording the project's instruments may use, whether or not it is loaded */
const owned = (p: Project) => p.tracks.flatMap(t => { const l = !t.frozen && libInst(t.inst?.lib); return l ? partsOf(l).map(libBuf) : []; });
S.onProject.push((a, b) => { if (!node) return; for (const id of heardBufs(b)) sendBuf(id); for (const r of wants(b)) { const m = !sent.has(libBuf(r)) && pcmOf(r); if (m) sendPart(r, m); } send(diff(a, b)); const heard = new Set([...heardBufs(b), ...owned(b)]), keep = a.id !== b.id ? new Set([...usedBufs(b), ...heard]) : null; if (keep || a.tracks !== b.tracks) for (const id of [...sent]) if (keep ? !keep.has(id) : isLibBuf(id) && !heard.has(id) && id !== previewing) { sent.delete(id); call('buf_free', id); } });
// Recordings are fetched as soon as a track needs them and handed to the engine when they arrive, also in the middle of
// playback. What the song plays comes first, then the rest of the instrument on the selected track, within a memory budget.
let previewing: Id = 0; inUse.f = () => new Set([...heardBufs(S.p), previewing]);
const LIVE = 900e6; const wants = (p: Project) => { const o = [...new Set(p.tracks.flatMap(t => wanted(t)))]; const t = p.tracks.find(t => t.id === S.ui.track); if (t) { let n = o.reduce((a, r) => a + partBytes(r), 0); const has = new Set(o); for (const r of wanted(t, true)) if (!has.has(r) && (n += partBytes(r)) < LIVE) o.push(r); } return o; };
const pull = () => { for (const id of new Set(S.p.tracks.filter(t => !t.frozen).flatMap(t => padsOf(t.inst)))) if (!media.has(libBuf(id)) && !loading.has(id) && !failed.has(id)) ensureLib(id).catch(e => toast(e.message, 'err'));
  let n = 0; for (const r of wants(S.p)) { n += partBytes(r); if (!node && n > PCM_CAP) break; if (sent.has(libBuf(r)) || loading.has(r) || failed.has(r)) continue; const m = pcmOf(r); if (m) { if (node) { sendPart(r, m); attach(r); } } else loadPart(r).catch(e => { if (!toasts.some(t => t.msg === e.message)) toast(e.message, 'err'); }); } };
/** connects a recording that has just reached the engine to the instruments that use it */
const attach = (ref: string) => { const id = libBuf(ref); send(S.p.tracks.filter(t => !t.frozen && t.inst?.type === 'multi').flatMap(t => { const l = libInst(t.inst!.lib), o: Call[] = []; if (l && ref.split('/')[0] === l.id) o.push(['inst_part', [t.id, partsOf(l).indexOf(ref), id], null, 1]); if (padsOf(t.inst).includes(ref)) zonesOf(t.inst!).bufs.forEach((b, k) => { if (b === id) o.push(['inst_part', [t.id, k, id], null, 1]); }); return o; })); };
S.onProject.push((a, b) => { if (a.id !== b.id) failed.clear(); if (a.tracks !== b.tracks) pull(); }); setTimeout(pull); let lastTrack: Id = -1; S.subs.add(() => { if (S.ui.track !== lastTrack) { lastTrack = S.ui.track; pull(); } });
export const retryLibs = () => { failed.clear(); pull(); S.notify(); };
onLib.push((buf, id) => { if (node) { const m = pcmOf(id); if (m) { if (wants(S.p).includes(id)) { sendPart(id, m); attach(id); } } else if (media.has(buf) && heardBufs(S.p).includes(buf)) { sendBuf(buf); attach(id); } } S.notify(); });

// ── context ──
export function ensure(): Promise<void> {
  if (node) { if (ctx!.state !== 'running') return ctx!.resume(); return Promise.resolve(); }
  return starting ||= (async () => {
    ctx = new AudioContext({ sampleRate: SR, latencyHint: 'interactive' }); await ctx.audioWorklet.addModule(URL.createObjectURL(new Blob([__WORKLET__], { type: 'text/javascript' })));
    const n = new AudioWorkletNode(ctx, 'soniq', { numberOfInputs: 1, numberOfOutputs: 1, outputChannelCount: [2], channelCount: 2, channelCountMode: 'explicit', channelInterpretation: 'speakers', processorOptions: { wasm: wasmBytes } });
    n.port.onmessage = e => onMsg(e.data); n.onprocessorerror = () => { toast('מנוע האודיו נעצר בלתי צפוי ומופעל מחדש', 'err'); node = null; starting = null; sent.clear(); live.playing = false; ensure(); }; n.connect(ctx.destination); node = n;
    const sink = localStorage.getItem('soniq.out'); if (sink && (ctx as any).setSinkId) (ctx as any).setSinkId(sink).catch(() => { });
    for (const id of heardBufs(S.p)) sendBuf(id); for (const r of wants(S.p)) { const m = pcmOf(r); if (m) sendPart(r, m); } send(allCalls(S.p)); pull(); call('set_metro', S.ui.metro ? 0.5 : 0); if (live.cursor) call('seek', live.cursor * SR); await ctx.resume(); initMidi();
  })();
}
export const setOutput = async (id: string) => { localStorage.setItem('soniq.out', id); await ensure(); await (ctx as any).setSinkId?.(id); };
export const engineInfo = () => ({ running: !!node && ctx?.state === 'running', sampleRate: SR, latencyMs: ctx ? Math.round(((ctx.baseLatency || 0) + ((ctx as any).outputLatency || 0)) * 1000) : 0 });
function onMsg(m: any) {
  if (m.m) { const v: Float32Array = m.m; live.pos = m.pos / SR; live.posAt = performance.now(); live.playing = v[1] > 0.5; live.m = v[2]; live.s = v[3]; live.i = v[4]; live.tp = v[5]; live.lra = v[6]; live.inPk = m.inPk; live.load = live.load * 0.9 + m.load * 0.1; live.scope = m.sc;
    let k = 9; for (let i = 0; i < v[8]; i++, k += 3) { const o = live.pk.get(v[k]); if (o) { o[0] = Math.max(v[k + 1], o[0] * 0.86); o[1] = Math.max(v[k + 2], o[1] * 0.86); } else live.pk.set(v[k], [v[k + 1], v[k + 2]]); } const nf = v[k++]; for (let i = 0; i < nf; i++, k += 2) live.gr.set(v[k], v[k + 1]); }
  else if (m.recd) rec?.chunks.push({ pos: m.pos, d: m.recd }); else if (m.recEnd) rec?.done?.();
}
/** smooth play position in seconds */
export const now = () => live.playing ? live.pos + Math.min(0.1, (performance.now() - live.posAt) / 1000) : live.cursor;
export const nowBeat = () => s2b(Math.max(0, now()));

// ── transport ──
export async function play(fromBeat?: number) { await ensure(); const p = S.p; let b = fromBeat ?? s2b(live.cursor); if (p.loop.on && p.loop.end > p.loop.start && (b < p.loop.start || b >= p.loop.end)) b = p.loop.start; call('loud_reset'); call('play', smp(b, p), 0); live.pos = b2s(b); live.posAt = performance.now(); live.playing = true; S.notify(); }
export async function stop(rewind = false) { if (rec) return finishRec(); const at = now(); call('stop'); live.playing = false; live.cursor = rewind ? 0 : Math.max(0, S.ui.follow && !rewind ? at : live.cursor); S.notify(); }
export function seek(beat: number) { live.cursor = Math.max(0, b2s(Math.max(0, beat))); if (rec) return; if (live.playing) play(beat); else { live.pos = live.cursor; call('seek', live.cursor * SR); } S.notify(); }
export const setMetro = (on: boolean) => { S.set({ metro: on }); call('set_metro', on ? 0.5 : 0); };
export async function preview(id: Id, off = 0, gain = 0.8) { await ensure(); if (previewing && previewing !== id && isLibBuf(previewing) && sent.has(previewing) && !heardBufs(S.p).includes(previewing)) { sent.delete(previewing); call('buf_free', previewing); } previewing = id; sendBuf(id); call('preview', id, off, gain); }
export const stopPreview = () => call('preview', 0, 0, 0);
export function setScope(id: Id) { if (live.scopeId !== id) { live.scopeId = id; call('set_scope', id); } }
export async function liveNote(tid: Id, n: number, v: number) { if (v > 0) await ensure(); call('live_note', tid, n, v); if (v > 0) midiRec?.on(tid, n, v); else midiRec?.off(tid, n); }

// ── recording ──
interface Rec { chunks: { pos: number; d: Float32Array[] }[]; from: number; tracks: Id[]; done?: () => void; inst: Id[]; punch: boolean }
let rec: Rec | null = null, stream: MediaStream | null = null, srcNode: MediaStreamAudioSourceNode | null = null;
let midiRec: { on(t: Id, n: number, v: number): void; off(t: Id, n: number): void; notes: { t: Id; n: number; v: number; s: number; e: number }[] } | null = null;
export const inputDevice = () => localStorage.getItem('soniq.in') || '';
export async function openInput(dev = inputDevice()) {
  await ensure(); if (stream && (stream as any).dev === dev && stream.active) return; closeInput();
  if (!navigator.mediaDevices?.getUserMedia) throw new Error('הדפדפן אינו מאפשר גישה למיקרופון בסביבה זו');
  try { stream = await navigator.mediaDevices.getUserMedia({ audio: { deviceId: dev ? { exact: dev } : undefined, echoCancellation: false, noiseSuppression: false, autoGainControl: false, channelCount: { ideal: 2 }, sampleRate: SR } as any }); }
  catch (e: any) { throw new Error(e.name === 'NotAllowedError' ? 'הגישה למיקרופון נחסמה. יש לאשר אותה בהגדרות הדפדפן' : e.name === 'NotFoundError' ? 'לא נמצא מיקרופון מחובר' : 'פתיחת המיקרופון נכשלה: ' + e.message); }
  (stream as any).dev = dev; srcNode = ctx!.createMediaStreamSource(stream); srcNode.connect(node!);
}
export function closeInput() { srcNode?.disconnect(); srcNode = null; stream?.getTracks().forEach(t => t.stop()); stream = null; }
export const inputOpen = () => !!stream?.active;
export async function record() {
  if (rec) return finishRec(); let arm = S.p.tracks.filter(t => t.arm); if (!arm.length) { const s = track(S.ui.track); if (s && (s.kind === 'audio' || s.kind === 'inst')) arm = [s]; }
  if (!arm.length) throw new Error('יש לדרוך רצועה להקלטה (כפתור ההקלטה בכותרת הרצועה)');
  const au = arm.filter(t => t.kind === 'audio').map(t => t.id), ins = arm.filter(t => t.kind === 'inst').map(t => t.id); await ensure(); if (au.length) await openInput();
  const p = S.p; let b = s2b(live.cursor); const punch = p.loop.on && p.loop.end > p.loop.start; if (punch && (b < p.loop.start || b >= p.loop.end)) b = p.loop.start; const pre = S.ui.countIn * barLen(p);
  rec = { chunks: [], from: b2s(b), tracks: au, inst: ins, punch }; live.recording = true; const open = new Map<string, number>(), notes: any[] = [];
  if (ins.length) midiRec = { notes, on(t, n, v) { if (ins.includes(t)) { open.set(t + ':' + n, notes.length); notes.push({ t, n, v, s: nowBeat(), e: -1 }); } }, off(t, n) { const i = open.get(t + ':' + n); if (i !== undefined) { notes[i].e = nowBeat(); open.delete(t + ':' + n); } } };
  if (au.length) node!.port.postMessage({ rec: true }); call('loud_reset'); call('play', smp(b, p), Math.round(pre * 60 / p.tempo[0].bpm * SR)); live.playing = true; S.notify();
}
async function finishRec() {
  const r = rec!; if (r.done) return; const endB = nowBeat(); if (r.tracks.length) await new Promise<void>(ok => { r.done = ok; node!.port.postMessage({ rec: false }); setTimeout(ok, 1500); }); call('stop'); live.playing = false; live.recording = false; rec = null; const mr = midiRec; midiRec = null;
  const lat = Math.round(((ctx!.baseLatency || 0) + ((ctx as any).outputLatency || 0) + (+(localStorage.getItem('soniq.inlat') || 0)) / 1000) * SR);
  // split into passes: a jump backwards in position means a new loop pass
  const passes: { pos: number; d: Float32Array[][] }[] = []; let want = -1; for (const c of r.chunks) { const cur = passes[passes.length - 1]; if (!cur || c.pos !== want) passes.push({ pos: c.pos, d: [c.d] }); else cur.d.push(c.d); want = c.pos + c.d[0].length; }
  const joined = passes.map(q => { const n = q.d.reduce((a, d) => a + d[0].length, 0), L = new Float32Array(n), R = new Float32Array(n); let k = 0; for (const d of q.d) { L.set(d[0], k); R.set(d[1], k); k += d[0].length; } return { pos: q.pos, L, R }; });
  const startS = Math.round(r.from * SR); const good = joined.filter(q => q.pos + q.L.length - lat > startS + SR * 0.05);
  const made: Id[] = []; S.begin('הקלטה');
  try {
    if (good.length) for (const tid of r.tracks) { const t = track(tid)!; const takes = good.map((q, i) => { const mono = t.input !== 'stereo' || q.L.every((v, i) => v === q.R[i]); const ch = mono ? [t.input === 'right' ? q.R : q.L] : [q.L, q.R]; const meta = addMedia(ch.map(c => c.slice()), `${t.name} · טייק ${i + 1}`); return { meta, q }; });
      S.edit('הקלטה', d => { const T = d.tracks.find(x => x.id === tid)!; for (const k of takes) d.buffers[k.meta.id] = k.meta; const mk = (k: typeof takes[0]): Clip => { const s0 = Math.max(startS, k.q.pos); const off = (s0 - k.q.pos + lat) / SR; const id = nid(d); made.push(id); return { id, kind: 'audio', name: k.meta.name, start: s2b(s0 / SR, d.tempo), dur: Math.max(0.05, k.meta.len / SR - off), buf: k.meta.id, off, rate: 1, gain: 0, pan: 0, fin: 0.004, fout: 0.004, cin: 0, cout: 0, notes: [] }; };
        if (r.punch && takes.length > 1) { const full = takes.filter((k, i) => i === 0 || k.meta.len > SR * 0.3); const c = mk(full[full.length - 1]); c.takes = full.map(k => ({ buf: k.meta.id, off: (Math.max(startS, k.q.pos) - k.q.pos + lat) / SR })) as Take[]; c.take = c.takes.length - 1; c.name = `${T.name} (${c.takes.length} טייקים)`; T.clips.push(c); } else takes.forEach(k => T.clips.push(mk(k))); }); }
    if (mr?.notes.length) for (const tid of r.inst) { const ns = mr.notes.filter(n => n.t === tid); if (!ns.length) continue; const L = barLen(); const s = Math.floor(ns[0].s / L) * L; S.edit('הקלטת MIDI', d => { const T = d.tracks.find(x => x.id === tid)!; const e = Math.ceil(Math.max(endB, ...ns.map(n => n.e)) / L) * L; const id = nid(d); made.push(id); T.clips.push({ ...blankMidi(), id, name: T.name, start: s, dur: Math.max(L, e - s), notes: ns.map(n => ({ id: nid(d), p: n.n, s: n.s - s, d: Math.max(0.05, (n.e < 0 ? endB : n.e) - n.s), v: n.v })) }); }); }
  } finally { S.end(); }
  if (made.length) { S.set({ clips: made }); toast('ההקלטה נשמרה ברצועה', 'ok'); } else toast('לא התקבל אות להקלטה', 'err'); live.cursor = r.from; live.pos = r.from; call('seek', live.cursor * SR); S.notify();
}
export const blankMidi = (): Clip => ({ id: 0, kind: 'midi', name: 'MIDI', start: 0, dur: 4, buf: 0, off: 0, rate: 1, gain: 0, pan: 0, fin: 0, fout: 0, cin: 0, cout: 0, notes: [] });

// ── MIDI input ──
export const midi = { inputs: [] as string[], on: false };
export async function initMidi() { if (midi.on || !(navigator as any).requestMIDIAccess) return; try { const a = await (navigator as any).requestMIDIAccess(); midi.on = true; const bind = () => { midi.inputs = []; a.inputs.forEach((i: any) => { midi.inputs.push(i.name); i.onmidimessage = (e: any) => { const [s, n, v] = e.data; const t = S.p.tracks.find(t => t.arm && t.kind === 'inst') || track(S.ui.track); if (!t || t.kind !== 'inst') return; if ((s & 0xf0) === 0x90 && v > 0) liveNote(t.id, n, v / 127); else if ((s & 0xf0) === 0x80 || (s & 0xf0) === 0x90) liveNote(t.id, n, 0); }; }); S.notify(); }; a.onstatechange = bind; bind(); } catch { } }
export { clipEnd };
