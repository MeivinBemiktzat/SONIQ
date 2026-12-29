import type { Id, BufMeta } from './types';
export const SR = 48000;
export interface Media { ch: Float32Array[]; sr: number; peaks: Float32Array[]; }
export const media = new Map<Id, Media>();
export const newBufId = () => Math.floor(Math.random() * 0x3fffffff) + 1000;
export const P0 = 128;
/** min/max pyramid: level 0 = 128 samples per pair, each level 4x coarser */
function peaks(ch: Float32Array[]): Float32Array[] {
  const n = Math.ceil(ch[0].length / P0), l0 = new Float32Array(n * 2), R = ch[1];
  for (let i = 0; i < n; i++) { let a = 0, b = 0; const s = i * P0, e = Math.min(s + P0, ch[0].length); for (let k = s; k < e; k++) { const v = ch[0][k]; if (v < a) a = v; else if (v > b) b = v; if (R) { const w = R[k]; if (w < a) a = w; else if (w > b) b = w; } } l0[i * 2] = a; l0[i * 2 + 1] = b; }
  const o = [l0]; while (o[o.length - 1].length > 64) { const p = o[o.length - 1], m = Math.ceil(p.length / 8), q = new Float32Array(m * 2); for (let i = 0; i < m; i++) { let a = 0, b = 0; for (let k = i * 8; k < Math.min(i * 8 + 8, p.length); k += 2) { if (p[k] < a) a = p[k]; if (p[k + 1] > b) b = p[k + 1]; } q[i * 2] = a; q[i * 2 + 1] = b; } o.push(q); }
  return o;
}
export const onMedia: ((id: Id) => void)[] = [];
export function addMedia(ch: Float32Array[], name: string, sr = SR, id = newBufId()): BufMeta {
  if (!ch[0].length) ch = [new Float32Array(1)];
  media.set(id, { ch, sr, peaks: peaks(ch) }); for (const f of onMedia) f(id); return { id, name, sr, len: ch[0].length, ch: ch.length };
}
/** Draw helper: min/max over a sample window */
export function peakRange(m: Media, s0: number, s1: number): [number, number] {
  const n = m.ch[0].length; s0 = Math.max(0, s0); s1 = Math.min(n, s1); if (s1 <= s0) return [0, 0];
  const w = s1 - s0; let a = 0, b = 0;
  if (w < P0 * 2) { for (const c of m.ch) for (let i = Math.floor(s0); i < Math.max(s1, Math.floor(s0) + 1); i++) { const v = c[i]; if (v < a) a = v; if (v > b) b = v; } return [a, b]; }
  let lv = 0, sz = P0; while (lv + 1 < m.peaks.length && sz * 4 <= w) { lv++; sz *= 4; }
  const p = m.peaks[lv]; for (let i = Math.floor(s0 / sz); i < Math.ceil(s1 / sz); i++) { if (p[i * 2] < a) a = p[i * 2]; if (p[i * 2 + 1] > b) b = p[i * 2 + 1]; } return [a, b];
}
