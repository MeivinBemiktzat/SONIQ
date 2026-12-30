// The recorded sound library: catalogue, on-demand download, caching, and the map from an instrument to engine zones.
import { media, addMedia, SR } from './media';
import type { Id, InstT, Project } from './types';
declare const __LIBRARY__: string, __LIBREF__: string;
export interface LibInst { id: string; name: string; cat: string; src: string; file: string; size: number; dur: number; ch: number; zones: number[][]; params: Record<string, number>; drum: number }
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
const recent: Id[] = []; const CAP = 700e6 / 4; export const inUse: { f: () => Set<Id> } = { f: () => new Set() };
function touch(id: Id) { const i = recent.indexOf(id); if (i >= 0) recent.splice(i, 1); recent.push(id); let n = recent.reduce((a, x) => a + (media.get(x)?.ch.reduce((q, c) => q + c.length, 0) || 0), 0); const keep = inUse.f(); for (const x of [...recent]) { if (n <= CAP) break; if (x === id || keep.has(x)) continue; n -= media.get(x)?.ch.reduce((q, c) => q + c.length, 0) || 0; media.delete(x); recent.splice(recent.indexOf(x), 1); } }
/** Loads a library recording (instrument or sound) into memory and returns its buffer id. */
export function ensureLib(id: string): Promise<Id> {
  const buf = libBuf(id); if (media.has(buf)) { touch(buf); return Promise.resolve(buf); } const w = loading.get(id); if (w) return w; const it = libInst(id) || libSound(id); if (!it) return Promise.reject(new Error('הצליל אינו קיים בספרייה: ' + id));
  const p = (async () => { try { const d = await fetchFile(it.file); const a = await new OfflineAudioContext(2, 1, SR).decodeAudioData(d); addMedia(Array.from({ length: Math.min(2, a.numberOfChannels) }, (_, c) => a.getChannelData(c).slice()), it.name, SR, buf); touch(buf); failed.delete(id); return buf; } catch (e: any) { failed.set(id, e.message); throw e; } finally { loading.delete(id); for (const f of onLib) f(buf, id); } })();
  loading.set(id, p); return p;
}
export const libsOf = (i?: InstT | null): string[] => i ? [...(i.lib ? [i.lib] : []), ...Object.values(i.pads || {}).filter((x): x is string => typeof x === 'string')] : [];
export const projectLibs = (p: Project) => [...new Set(p.tracks.filter(t => !t.frozen).flatMap(t => libsOf(t.inst)))];
export const ensureProject = async (p: Project) => { await Promise.all(projectLibs(p).map(ensureLib)); };

// ── instruments ──
export const isDrum = (i?: InstT | null) => !!i && (i.type === 'drums' || (i.type === 'multi' && (i.lib ? !!libInst(i.lib)?.drum : !i.zones && !!i.pads)));
export const newRec = (id: string): InstT => { const l = libInst(id)!; const layers = new Set(l.zones.map(z => z[2])).size; return { type: 'multi', lib: id, params: { ...l.params, ...(l.drum ? {} : { bright: layers > 1 ? 0 : 30 }) } }; };
/** recordings used by an instrument, and its zones with the recording index in column 16 */
export function zonesOf(i: InstT): { bufs: Id[]; zones: number[] } {
  const bufs: Id[] = [], z: number[] = []; const add = (b: Id) => media.has(b) ? bufs.push(b) - 1 : -1; const pads = i.pads || {}; const main = i.lib ? add(libBuf(i.lib)) : i.sample ? add(i.sample) : -1; const src = i.lib ? libInst(i.lib)?.zones : i.zones;
  if (main >= 0 && src) for (const r of src) if (pads[r[0]] === undefined || r[0] !== r[1]) z.push(...r, main);
  for (const k in pads) { const b = typeof pads[k] === 'string' ? libBuf(pads[k] as string) : pads[k] as number; const n = add(b); if (n >= 0) z.push(+k, +k, 0, 127, +k, 0, 0.7, 0, media.get(b)!.ch[0].length, 0, 0, 0, 1, +k === 42 || +k === 44 || +k === 46 ? 1 : 0, 1, n); }
  return { bufs, zones: z };
}
/** General MIDI program → recorded instrument */
const GMAP = 'steinway steinway kawai yamaha rhodes fmpiano harpsi clavi | newage glock crystal vibes marimba xylophone tubular dantranh | drawbar drawbar rockorgan pipe pipesoft accordion harmonica accordion | nylon emily jazzguitar eguitar eguitar distguitar distguitar2 eguitar | uprightbass fingerbass pickbass uprightbass growlybass growlybass synthbass latelybass | violin violas celli contrabass violintrem violinpizz harp orchperc | violins violins synthstr synthstr bowedpad soundtrack bowedpad brass | trumpet trombone tuba trumpetmute horn horn synthbrass synthbrass | sopsax sopsax tenorsax tenorsax oboe oboe bassoon clarinet | flutest flute recorder recordertenor ocarina recorder recorder ocarina | squarelead squarelead calliope squarelead distguitar bowedpad squarelead synthbass | newage sweeppad synthstr bowedpad bowedpad wineglass bowedpad sweeppad | crystal soundtrack crystal crystal wineglass sweeppad soundtrack crystal | dantranh strumstick dantranh dantranh kalimba harmonica violin oboe | chimes balafon hang balafon hang hang hang wineglass'.split(/[\s|]+/).map(x => x === 'brass' ? 'horn' : x);
export const gmInst = (prog = 0) => libInst(GMAP[prog]) ? GMAP[prog] : 'steinway';
/** recorded kit and band that fit each drum style: [kit, bass, keys, pad, lead] */
export const BAND: Record<string, [string, string, string, string, string]> = { pop: ['studio', 'fingerbass', 'steinway', 'newage', 'eguitar'], rock: ['rock', 'pickbass', 'rockorgan', 'distguitar', 'distguitar2'], ballad: ['vintage', 'fingerbass', 'steinway', 'violins', 'flute'], hora: ['studio', 'fingerbass', 'accordion', 'violins', 'clarinet'], freilach: ['studio', 'tuba', 'accordion', 'violins', 'clarinet'], march: ['orchperc', 'tuba', 'trombone', 'horn', 'trumpet'], waltz: ['brushes', 'uprightbass', 'kawai', 'violins', 'violin'], house: ['x0x', 'latelybass', 'fmpiano', 'sweeppad', 'squarelead'], trance: ['x0x', 'synthbass', 'fmpiano', 'sweeppad', 'squarelead'], psy: ['x0x', 'synthbass', 'fmpiano', 'sweeppad', 'squarelead'], hiphop: ['bounce', 'synthbass', 'rhodes', 'soundtrack', 'vibes'], lofi: ['dusty', 'uprightbass', 'rhodes', 'bowedpad', 'vibes'], bossa: ['brushes', 'uprightbass', 'nylon', 'violins', 'flute'], oriental: ['world', 'fingerbass', 'dantranh', 'violins', 'violin'], reggae: ['indie', 'fingerbass', 'rockorgan', 'newage', 'jazzguitar'] };
