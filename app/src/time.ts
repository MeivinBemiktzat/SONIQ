import type { Project, Clip, TempoPt } from './types';
import { S } from './store';
/** beats (quarter notes) → seconds through the tempo map */
export function b2s(b: number, t: TempoPt[] = S.p.tempo) { let s = 0; for (let i = 0; i < t.length; i++) { const e = i + 1 < t.length ? t[i + 1].beat : Infinity; if (b <= e) return s + (b - t[i].beat) * 60 / t[i].bpm; s += (e - t[i].beat) * 60 / t[i].bpm; } return s; }
export function s2b(s: number, t: TempoPt[] = S.p.tempo) { let a = 0; for (let i = 0; i < t.length; i++) { const e = i + 1 < t.length ? (t[i + 1].beat - t[i].beat) * 60 / t[i].bpm : Infinity; if (s - a <= e) return t[i].beat + (s - a) * t[i].bpm / 60; a += e; } return 0; }
export const bpmAt = (b: number, p = S.p) => { let r = p.tempo[0].bpm; for (const t of p.tempo) if (t.beat <= b) r = t.bpm; return r; };
export const barLen = (p: Project = S.p) => p.num * 4 / p.den;
export const clipEnd = (c: Clip, p: Project = S.p) => c.kind === 'midi' ? c.start + c.dur : s2b(b2s(c.start, p.tempo) + c.dur, p.tempo);
export const clipBeats = (c: Clip, p: Project = S.p) => clipEnd(c, p) - c.start;
export const songEnd = (p: Project = S.p) => Math.max(0, ...p.tracks.flatMap(t => t.clips.map(c => clipEnd(c, p))));
export const snap = (b: number, on = true) => { const g = S.ui.snap; return on && g > 0 ? Math.round(b / g) * g : b; };
export function fmtBar(b: number, p = S.p) { const L = barLen(p), u = 4 / p.den; const n = Math.floor(b / L + 1e-6), r = Math.max(0, b - n * L); const q = Math.floor(r / u + 1e-6); return `${n + 1}.${q + 1}.${String(Math.floor((r - q * u) / u * 100 + 1e-4)).padStart(2, '0')}`; }
export function fmtTime(s: number, ms = true) { const n = s < 0; s = Math.abs(s); const h = Math.floor(s / 3600), m = Math.floor(s / 60) % 60, x = s % 60; return (n ? '-' : '') + (h ? h + ':' : '') + String(m).padStart(2, '0') + ':' + (ms ? x.toFixed(3).padStart(6, '0') : String(Math.floor(x)).padStart(2, '0')); }
/** bar number (1-based, fractional allowed) → beat */
export const bar2b = (bar: number, p = S.p) => (bar - 1) * barLen(p);
