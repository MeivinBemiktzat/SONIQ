// RPC to background workers (a small pool, so analysis never blocks an export)
import { wasmBytes } from './catalog';
import { media, SR } from './media';
import type { Call, Id } from './types';
declare const __WORKER__: string;
interface W { w: Worker; busy: number }
const pool: W[] = []; let seq = 0; const wait = new Map<number, { ok: (v: any) => void; no: (e: any) => void; w: W; prog?: (p: number) => void }>();
function get(): W { let f = pool.find(p => !p.busy); if (f || pool.length >= Math.min(4, navigator.hardwareConcurrency || 2)) return f || pool.reduce((a, b) => a.busy <= b.busy ? a : b);
  const w = new Worker(URL.createObjectURL(new Blob([__WORKER__], { type: 'text/javascript' }))); w.postMessage({ wasm: wasmBytes }); f = { w, busy: 0 }; pool.push(f);
  w.onmessage = e => { const m = e.data, q = wait.get(m.id); if (!q) return; if ('progress' in m) { q.prog?.(m.progress); return; } wait.delete(m.id); q.w.busy--; m.err ? q.no(new Error(m.err)) : q.ok(m.r); };
  w.onerror = e => { for (const [k, q] of wait) if (q.w.w === w) { wait.delete(k); q.no(new Error(e.message || 'worker')); } pool.splice(pool.indexOf(f!), 1); }; return f; }
function rpc<T>(m: any, prog?: (p: number) => void): Promise<T> { const w = get(), id = ++seq; w.busy++; return new Promise((ok, no) => { wait.set(id, { ok, no, w, prog }); w.w.postMessage({ sr: SR, ...m, id }); }); }
export type Src = Id | Float32Array[];
const bufOf = (s: Src) => { if (Array.isArray(s)) return { id: 1, ch: s, sr: SR }; const m = media.get(s); if (!m) throw new Error('קובץ האודיו לא נמצא בזיכרון'); return { id: 1, ch: m.ch, sr: m.sr }; };
export const op = <T = Float32Array>(name: string, s: Src, ...args: number[]) => rpc<T>({ op: name, args, bufs: [bufOf(s)] });
export const process = (name: 'stretch' | 'denoise' | 'resample', s: Src, ...args: number[]) => op<Float32Array[]>(name, s, ...args);
export function renderCalls(calls: Call[], ids: Id[], start: number, len: number, prog?: (p: number) => void, recs?: Map<Id, { ch: Int16Array[]; sr: number }>) { return rpc<[Float32Array, Float32Array]>({ op: 'render', calls, start, len, bufs: [...ids.filter(i => media.has(i)).map(i => ({ id: i, ch: media.get(i)!.ch as Float32Array[] | Int16Array[], sr: media.get(i)!.sr })), ...[...recs || []].map(([id, r]) => ({ id, ...r }))] }, prog); }
export interface Stats { lufs: number; shortMax: number; truePeak: number; peak: number; rms: number; noise: number; lra: number; dc: number; low: number; mid: number; high: number; corr: number; crest: number }
export async function stats(s: Src): Promise<Stats> { const v = await op('stats', s); const k = ['lufs', 'shortMax', 'truePeak', 'peak', 'rms', 'noise', 'lra', 'dc', 'low', 'mid', 'high', 'corr', 'crest']; return Object.fromEntries(k.map((n, i) => [n, Math.round(v[i] * 100) / 100])) as any; }
