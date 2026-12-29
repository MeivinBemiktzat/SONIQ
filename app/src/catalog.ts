import { WasmHost } from './wasmhost';
import type { Kind, PDef } from './types';
declare const __WASM__: string;
export const wasmBytes: ArrayBuffer = (() => { const s = atob(__WASM__), a = new Uint8Array(s.length); for (let i = 0; i < s.length; i++) a[i] = s.charCodeAt(i); return a.buffer; })();
const h = new WasmHost(wasmBytes, 48000); const td = new TextDecoder();
export const FX: Kind[] = JSON.parse(td.decode(h.bytes(h.x.catalog(0))));
export const INST: Kind[] = JSON.parse(td.decode(h.bytes(h.x.catalog(1))));
export const fxK = (id: string) => FX.find(k => k.id === id)!;
export const inK = (id: string) => INST.find(k => k.id === id)!;
export const pval = (d: PDef, ps: Record<string, number>) => ps[d.id] ?? d.def;
export const clampP = (d: PDef, v: number) => { v = Math.min(d.max, Math.max(d.min, v)); return d.choices.length || d.unit === 'sw' || d.unit === 'st' || d.unit === 'n' ? Math.round(v) : v; };
export const norm = (d: PDef, v: number) => d.log ? Math.log(v / d.min) / Math.log(d.max / d.min) : (v - d.min) / (d.max - d.min || 1);
export const denorm = (d: PDef, x: number) => { x = Math.min(1, Math.max(0, x)); return clampP(d, d.log ? d.min * Math.pow(d.max / d.min, x) : d.min + x * (d.max - d.min)); };
export function fmtP(d: PDef, v: number) {
  if (d.choices.length) return d.choices[Math.round(v)] ?? ''; if (d.unit === 'sw') return v > 0.5 ? 'פעיל' : 'כבוי';
  if (d.unit === 'Hz' && v >= 1000) return (v / 1000).toFixed(v >= 10000 ? 1 : 2) + ' kHz'; if (d.unit === 'ms' && v >= 1000) return (v / 1000).toFixed(2) + ' s';
  const a = Math.abs(v), t = d.unit === 'st' || d.unit === 'n' ? Math.round(v) : a >= 100 ? v.toFixed(0) : a >= 10 ? v.toFixed(1) : v.toFixed(2); return `${t}${d.unit === 'n' || d.unit === 'st' ? '' : d.unit === ':1' ? ':1' : d.unit ? ' ' + d.unit : ''}`;
}
/** Resolve a parameter by id or Hebrew name (for AI and scripting). */
export function findParam(k: Kind, ref: string) { const r = String(ref).trim().toLowerCase(); return k.params.find(p => p.id.toLowerCase() === r) || k.params.find(p => p.name.toLowerCase() === r) || k.params.find(p => p.name.toLowerCase().includes(r)); }
