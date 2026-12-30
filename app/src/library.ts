// The recorded sound library: catalogue, on-demand download, caching, and the map from an instrument to engine zones.
import { media, addMedia, SR } from './media';
import type { Id, InstT, Project, Track } from './types';
declare const __LIBRARY__: string, __LIBREF__: string;
export interface LibInst { id: string; name: string; cat: string; src: string; file: string; size: number; dur: number; ch: number; zones: number[][]; params: Record<string, number>; drum: number; /** seconds of audio in each file, when there are several */ parts?: number[] }
export interface LibSound { id: string; name: string; en: string; cat: string; sub: string; src: string; dur: number; loop: boolean; bpm: number; key: number; file: string }
export interface Groove { id: string; name: string; style: string; bpm: number; beats: number; num: number; den: number; fill: number; n: number[] }
export interface LibSrc { name: string; author: string; license: string; url: string }
const raw = JSON.parse(__LIBRARY__);
export const SOURCES: Record<string, LibSrc> = raw.sources;
export const RINST: LibInst[] = raw.instruments;
export const SOUNDS: LibSound[] = raw.sounds.map(([id, name, en, cat, sub, src, dur, loop, bpm, key]: any[]) => ({ id, name, en, cat, sub, src, dur, loop: !!loop, bpm, key, file: `s/${id[0]}/${id}.opus` }));
export const GROOVES: Groove[] = raw.grooves;
const byInst = new Map(RINST.map(i => [i.id, i])), bySound = new Map(SOUNDS.map(s => [s.id, s]));
export const libInst = (id?: string | null) => id ? byInst.get(id) : undefined;
export const libSound = (id?: string | null) => id ? bySound.get(id) : undefined;
export const CATS = [...new Set(RINST.map(i => i.cat))];
export const SUBS: [string, string[]][] = [...new Set(SOUNDS.map(s => s.cat))].map(c => [c, [...new Set(SOUNDS.filter(s => s.cat === c).map(s => s.sub))]]);
export const STYLES = [...new Set(GROOVES.map(g => g.style))];
const words = (q: string) => q.toLowerCase().replace(/[״"',.]/g, '').split(/\s+/).filter(Boolean);
/** every word must appear; a leading Hebrew "ה" is optional */
const hit = (hay: string, q: string[]) => { const h = hay.toLowerCase().replace(/[״"',.]/g, ''); return q.every(w => h.includes(w) || (w.length > 3 && w[0] === 'ה' && h.includes(w.slice(1)))); };
export const findInsts = (q: string, cat?: string) => { const w = words(q); return RINST.filter(i => (!cat || i.cat === cat) && hit(`${i.name} ${i.cat} ${i.id}`, w)); };
export const findSounds = (q: string, cat?: string, sub?: string) => { const w = words(q); return SOUNDS.filter(s => (!cat || s.cat === cat) && (!sub || s.sub === sub) && hit(`${s.name} ${s.sub} ${s.cat} ${s.en}${s.loop ? ' לופ' : ''}`, w)); };
export const findGrooves = (q: string) => { const w = words(q); return GROOVES.filter(g => hit(`${g.name} ${g.style} ${g.bpm}`, w)); };

// ── loading ──
/** deterministic buffer id, outside the range used for project audio */
export const libBuf = (id: string): Id => { let h = 2166136261; for (let i = 0; i < id.length; i++) h = Math.imul(h ^ id.charCodeAt(i), 16777619); return 0x40000000 + ((h >>> 0) % 0x3fffffff); };
export const isLibBuf = (id: Id) => id >= 0x40000000;
export const loading = new Map<string, Promise<Id>>(), failed = new Map<string, string>();
/** called when a recording arrives or fails */ export const onLib: ((buf: Id, id: string) => void)[] = [];
const host = () => (globalThis as any).__SONIQ_HOST__; const REMOTE = `https://raw.githubusercontent.com/MeivinBemiktzat/SONIQ/${__LIBREF__}/library/`;
const bases = () => [...(host() ? [location.origin + '/lib/'] : /^https?:$/.test(location.protocol) ? [new URL('library/', location.href).href] : []), REMOTE];
let base: string | null = null;
async function fetchFile(file: string): Promise<ArrayBuffer> {
  const cache = await globalThis.caches?.open('soniq-library').catch(() => null); const key = REMOTE + file; const c = await cache?.match(key).catch(() => null); if (c) return c.arrayBuffer();
  let err: any = null; for (const b of base ? [base, ...bases().filter(x => x !== base)] : bases()) { try { const r = await fetch(b + file); if (!r.ok || /text\/html/.test(r.headers.get('content-type') || '')) throw new Error('HTTP ' + r.status); const d = await r.arrayBuffer(); base = b; if (b === REMOTE) cache?.put(key, new Response(d.slice(0))).catch(() => { }); return d; } catch (e) { err = e; } }
  throw new Error('ההקלטה לא ירדה. יש לבדוק את החיבור לאינטרנט' + (err?.message ? ` (${err.message})` : ''));
}
const recent: Id[] = []; const CAP = 400e6 / 4; export const inUse: { f: () => Set<Id> } = { f: () => new Set() };
function touch(id: Id) { const i = recent.indexOf(id); if (i >= 0) recent.splice(i, 1); recent.push(id); let n = recent.reduce((a, x) => a + (media.get(x)?.ch.reduce((q, c) => q + c.length, 0) || 0), 0); const keep = inUse.f(); for (const x of [...recent]) { if (n <= CAP) break; if (x === id || keep.has(x)) continue; n -= media.get(x)?.ch.reduce((q, c) => q + c.length, 0) || 0; media.delete(x); recent.splice(recent.indexOf(x), 1); } }
const decodeLib = async (file: string) => { const a = await new OfflineAudioContext(2, 1, SR).decodeAudioData(await fetchFile(file)); return Array.from({ length: Math.min(2, a.numberOfChannels) }, (_, c) => a.getChannelData(c)); };

// A recorded instrument is one file, or many when every key was recorded at several strengths. Each file ("part") is
// addressed as "id" or "id/number" and kept as 16-bit audio; only the parts a song really plays are needed to render it.
export interface Pcm { ch: Int16Array[]; sr: number }
const pcms = new Map<string, Pcm>(); let pcmBytes = 0; export const PCM_CAP = 320e6; const sizeOf = (p: Pcm) => p.ch.reduce((a, c) => a + c.byteLength, 0);
export const pcmOf = (ref: string) => { const p = pcms.get(ref); if (p) { pcms.delete(ref); pcms.set(ref, p); } return p; };
export const partsOf = (l: LibInst): string[] => l.parts ? l.parts.map((_, k) => `${l.id}/${k}`) : [l.id];
/** decoded size of a part in bytes */ export const partBytes = (ref: string) => { const [a, k] = ref.split('/'), l = libInst(a); return l ? (k ? l.parts![+k] : l.dur) * SR * 2 * l.ch : 0; };
let slots = 4; const queue: (() => void)[] = []; const slot = async <T,>(f: () => Promise<T>) => { if (slots > 0) slots--; else await new Promise<void>(r => queue.push(r)); try { return await f(); } finally { const n = queue.shift(); n ? n() : slots++; } };
const coming = new Map<string, Promise<Pcm>>();
export function loadPart(ref: string): Promise<Pcm> {
  const h = pcmOf(ref); if (h) return Promise.resolve(h); const w = coming.get(ref); if (w) return w; const [id, k] = ref.split('/'), l = libInst(id); if (!l) return Promise.reject(new Error('הכלי אינו קיים בספרייה: ' + id));
  const p = slot(async () => { try {
    const ch = (await decodeLib(k ? `i/${id}/${k}.opus` : l.file)).map(c => { const o = new Int16Array(c.length); for (let i = 0; i < o.length; i++) { const v = c[i] * 32768; o[i] = v > 32767 ? 32767 : v < -32768 ? -32768 : Math.round(v); } return o; });
    const r = { ch, sr: SR }; pcms.set(ref, r); pcmBytes += sizeOf(r); for (const [x, q] of pcms) { if (pcmBytes <= PCM_CAP || x === ref) break; pcmBytes -= sizeOf(q); pcms.delete(x); } failed.delete(ref); return r;
  } catch (e: any) { failed.set(ref, e.message); throw e; } finally { coming.delete(ref); loading.delete(ref); for (const f of onLib) f(libBuf(ref), ref); } });
  coming.set(ref, p); loading.set(ref, p.then(() => libBuf(ref))); loading.get(ref)!.catch(() => { }); return p;
}
type Hit = { p: number; v: number };
const memo = new WeakMap<object, Map<string, string[]>>();
/** parts a list of notes touches, by the same rule the engine uses to choose a zone */
function touched(l: LibInst, notes: Hit[]): string[] { const s = new Set<number>(), seen = new Set<number>(); for (const n of notes) { const vm = Math.max(0, Math.min(1, n.v)) * 127, key = n.p * 1000 + Math.round(vm * 4); if (seen.has(key)) continue; seen.add(key); for (const z of l.zones) if (n.p >= z[0] && n.p <= z[1] && ((vm >= z[2] - 0.5 && vm < z[3] + 0.5) || z[16])) s.add(z[15]); } return [...s].map(k => `${l.id}/${k}`); }
/** exactly what a track needs to be rendered */
export function needed(t: Track): string[] { const l = !t.frozen && t.inst?.type === 'multi' ? libInst(t.inst.lib) : undefined; if (!l) return []; if (!l.parts) return [l.id]; let m = memo.get(t.clips); if (!m) memo.set(t.clips, m = new Map()); let r = m.get(l.id); if (!r) m.set(l.id, r = touched(l, t.clips.flatMap(c => c.kind === 'midi' ? c.notes : []))); return r; }
/** a middle layer over the whole keyboard: enough to play at once */
const basics = new Map<string, string[]>(); export const basic = (l: LibInst) => { let b = basics.get(l.id); if (!b) basics.set(l.id, b = !l.parts ? [l.id] : [...new Set(l.zones.filter(z => z[2] <= 88 && z[3] >= 88 && !z[16]).map(z => z[15]))].map(k => `${l.id}/${k}`)); return b; };
/** what a track wants in memory, most urgent first; the track being played gets the whole instrument */
export function wanted(t: Track, live = false): string[] { const l = !t.frozen && t.inst?.type === 'multi' ? libInst(t.inst.lib) : undefined; return l ? [...new Set([...needed(t), ...basic(l), ...(live ? partsOf(l) : [])])] : []; }
/** loading state of a track's recordings, for display */
export function recState(t: Track) { const w = [...wanted(t, false), ...padsOf(t.inst)]; const err = w.find(x => failed.has(x)); return { err: err ? failed.get(err)! : null, wait: w.filter(x => loading.has(x)).length, all: w.length }; }
export const padsOf = (i?: InstT | null): string[] => Object.values(i?.pads || {}).filter((x): x is string => typeof x === 'string');
export const isLoading = (id: string) => loading.has(id) || [...loading.keys()].some(k => k.startsWith(id + '/'));

/** Loads a library sound into memory and returns its buffer id. For an instrument, waits until it can be played. */
export function ensureLib(id: string): Promise<Id> {
  const buf = libBuf(id); const li = libInst(id); if (li) return Promise.all(basic(li).map(loadPart)).then(() => buf); if (media.has(buf)) { touch(buf); return Promise.resolve(buf); } const w = loading.get(id); if (w) return w; const it = libSound(id); if (!it) return Promise.reject(new Error('הצליל אינו קיים בספרייה: ' + id));
  const p = (async () => { try { addMedia((await decodeLib(it.file)).map(c => c.slice()), it.name, SR, buf); touch(buf); failed.delete(id); return buf; } catch (e: any) { failed.set(id, e.message); throw e; } finally { loading.delete(id); for (const f of onLib) f(buf, id); } })();
  loading.set(id, p); return p;
}
/** everything a project needs in order to be rendered, held for the caller even if the cache moves on */
export async function ensureProject(p: Project): Promise<Map<Id, Pcm>> { const ts = p.tracks.filter(t => !t.frozen); await Promise.all([...new Set(ts.flatMap(t => padsOf(t.inst)))].map(ensureLib)); const refs = [...new Set(ts.flatMap(needed))]; return new Map(await Promise.all(refs.map(async r => [libBuf(r), await loadPart(r)] as [Id, Pcm]))); }

// ── instruments ──
export const isDrum = (i?: InstT | null) => !!i && (i.type === 'drums' || (i.type === 'multi' && (i.lib ? !!libInst(i.lib)?.drum : !i.zones && !!i.pads)));
export const newRec = (id: string): InstT => { const l = libInst(id)!; const layers = new Set(l.zones.map(z => z[2])).size; return { type: 'multi', lib: id, params: { ...l.params, ...(l.drum ? {} : { bright: layers > 1 ? 0 : 30 }) } }; };
/** buffer ids used by an instrument, and its zones with the buffer's index in column 16 and "sounds on release" in column 17 */
export function zonesOf(i: InstT): { bufs: Id[]; zones: number[] } {
  const l = i.lib ? libInst(i.lib) : undefined, bufs: Id[] = l ? partsOf(l).map(libBuf) : i.sample ? [i.sample] : [], z: number[] = []; const pads = i.pads || {}; const src = l ? l.zones : i.zones;
  if (bufs.length && src) for (const r of src) if (pads[r[0]] === undefined || r[0] !== r[1]) { for (let k = 0; k < 15; k++) z.push(r[k]); z.push(r[15] || 0, r[16] || 0); }
  for (const k in pads) { const b = typeof pads[k] === 'string' ? libBuf(pads[k] as string) : pads[k] as number; z.push(+k, +k, 0, 127, +k, 0, 0.7, 0, 1e12, 0, 0, 0, 1, +k === 42 || +k === 44 || +k === 46 ? 1 : 0, 1, bufs.push(b) - 1, 0); }
  return { bufs, zones: z };
}
/** General MIDI program → recorded instrument */
const GMAP = 'grand studiogrand cp80 knight wurli fmpiano harpsi clavi | newage glock crystal vibesdeep marimbayarn xylowood tubular2 dantranh | drawbar drawbar rockorgan pipe pipesoft accordion harmonica accordion | nylondeep steelguitar jazzguitar greenguitar greenmute distguitar distguitar2 greenguitar | bassplk bassfinger basspick uprightbass growlybass growlybass synthbass latelybass | violinsolo violasolo cellosolo bassarco violintrem violinpizz orchharp orchperc | violins violins synthstr synthstr bowedpad soundtrack bowedpad brass | trumpetsolo trombonesolo tubasolo trumpetmute hornsolo horn synthbrass synthbrass | sopranosax altosax tenorsax barisax oboesolo oboesolo bassoonsolo clarinetsolo | piccolo flutesolo recorder recordertenor ocarina recorder recorder ocarina | squarelead squarelead calliope squarelead distguitar bowedpad squarelead synthbass | newage sweeppad synthstr bowedpad bowedpad wineglass bowedpad sweeppad | crystal soundtrack crystal crystal wineglass sweeppad soundtrack crystal | dantranh strumstick dantranh dantranh kalimba harmonica violin oboe | chimes balafon hang balafon hang hang hang wineglass'.split(/[\s|]+/).map(x => x === 'brass' ? 'horn' : x);
export const gmInst = (prog = 0) => libInst(GMAP[prog]) ? GMAP[prog] : 'grand';
/** recorded kit and band that fit each drum style: [kit, bass, keys, pad, lead] */
export const BAND: Record<string, [string, string, string, string, string]> = { pop: ['deepstudio', 'bassfinger', 'grand', 'newage', 'greenguitar'], rock: ['heavy', 'basspick', 'rockorgan', 'distguitar', 'distguitar2'], ballad: ['deepstudio', 'softbass', 'livegrand', 'violins', 'flutesolo'], hora: ['deepstudio', 'bassfinger', 'accordion', 'violins', 'clarinetsolo'], freilach: ['deepstudio', 'tubashort', 'accordion', 'violins', 'clarinetsolo'], march: ['orchperc', 'tubasolo', 'trombonesolo', 'horn', 'trumpetsolo'], waltz: ['jazzbrush', 'bassplk', 'grand', 'violins', 'violinsolo'], house: ['x0x', 'latelybass', 'fmpiano', 'sweeppad', 'squarelead'], trance: ['x0x', 'synthbass', 'fmpiano', 'sweeppad', 'squarelead'], psy: ['x0x', 'synthbass', 'fmpiano', 'sweeppad', 'squarelead'], hiphop: ['bounce', 'synthbass', 'rhodesdeep', 'soundtrack', 'vibesdeep'], lofi: ['dusty', 'bassplk', 'rhodesdeep', 'bowedpad', 'vibes'], bossa: ['jazzbrush', 'bassplk', 'nylondeep', 'violins', 'flutesolo'], oriental: ['world', 'bassfinger', 'dantranh', 'violins', 'violinsolo'], reggae: ['indie', 'warmbass', 'rockorgan', 'newage', 'jazzguitar'] };
