import { produce, setAutoFreeze } from 'immer';
import { useEffect, useReducer } from 'preact/hooks';
import type { Project, Track, Clip, Id } from './types';
import { SCALES } from './music';
setAutoFreeze(false);

export const COLORS = ['#e4826a', '#e0a458', '#c9b94f', '#8fb35a', '#4fae86', '#45a9b5', '#5b93d6', '#8584dc', '#b277c9', '#d1719c', '#9a8f80', '#7c98a8'];
export const mkMaster = (): Track => ({ id: 0, name: 'מאסטר', kind: 'master', color: '#a7adb3', vol: 0, pan: 0, mute: false, solo: false, arm: false, mon: false, input: 'stereo', out: -1, sends: [], fx: [], inst: null, clips: [], autos: [], h: 64, lane: null });
export const newProject = (name = 'פרויקט חדש'): Project => ({ v: 1, id: Date.now().toString(36) + Math.floor(Math.random() * 1e6).toString(36), name, created: Date.now(), tempo: [{ beat: 0, bpm: 120 }], num: 4, den: 4, key: 0, scale: 1, tracks: [mkMaster()], markers: [], loop: { on: false, start: 0, end: 16 }, notes: '', buffers: {}, transcripts: {}, nextId: 1 });

export interface UndoStep { label: string; p: Project; by: 'user' | 'ai'; t: number }
export type Dock = 'mixer' | 'editor' | 'devices' | 'master';
export type Side = 'ai' | 'browser' | 'clip' | 'transcript' | 'history';
export interface UI {
  theme: 'dark' | 'light'; dock: Dock; dockOpen: boolean; dockH: number; side: Side; sideOpen: boolean; sideW: number; headRight: boolean;
  tool: 'select' | 'split' | 'draw' | 'erase'; snap: number; ripple: boolean; follow: boolean; pxb: number; x: number; y: number; metro: boolean; countIn: number;
  track: Id; clips: Id[]; range: [number, number] | null; edit: Id | null; dialog: null | { k: string; [x: string]: any }; busy: { label: string; p: number } | null; palette: boolean;
}
const saved = (() => { try { return JSON.parse(localStorage.getItem('soniq.ui') || '{}'); } catch { return {}; } })();
const KEEP = ['theme', 'dockH', 'sideW', 'headRight', 'snap', 'follow', 'countIn'] as const;

class Store {
  p: Project = newProject(); past: UndoStep[] = []; future: UndoStep[] = []; dirty = false;
  ui: UI = { theme: 'dark', dock: 'mixer', dockOpen: true, dockH: 300, side: 'ai', sideOpen: true, sideW: 340, headRight: true, tool: 'select', snap: 0.25, ripple: false, follow: true, pxb: 24, x: 0, y: 0, metro: false, countIn: 1, track: 0, clips: [], range: null, edit: null, dialog: null, busy: null, palette: false, ...saved };
  subs = new Set<() => void>(); onProject: ((a: Project, b: Project) => void)[] = []; private grp: UndoStep | null = null; private depth = 0; by: 'user' | 'ai' = 'user'; private q = false;
  notify() { if (this.q) return; this.q = true; queueMicrotask(() => { this.q = false; for (const f of [...this.subs]) f(); }); }
  private swap(b: Project) { const a = this.p; if (a === b) return; this.p = b; this.dirty = true; this.fixSel(); for (const f of this.onProject) f(a, b); this.notify(); }
  private fixSel() { const u = this.ui; if (!this.p.tracks.some(t => t.id === u.track)) u.track = this.p.tracks[0].id; const all = new Set(this.p.tracks.flatMap(t => t.clips.map(c => c.id))); if (u.clips.some(c => !all.has(c))) u.clips = u.clips.filter(c => all.has(c)); if (u.edit !== null && !all.has(u.edit)) u.edit = null; }
  /** Every project change goes through here, which is what makes undo, autosave and engine sync universal. */
  edit<T>(label: string, fn: (d: Project) => T): T {
    let r!: T; const before = this.p; const after = produce(before, d => { r = fn(d as Project); });
    if (after !== before) { if (!this.grp) { this.past.push({ label, p: before, by: this.by, t: Date.now() }); if (this.past.length > 300) this.past.shift(); } this.future = []; this.swap(after); }
    return r;
  }
  /** Group many edits (a drag, an AI run) into one undo step. */
  begin(label: string) { if (this.depth++ === 0) this.grp = { label, p: this.p, by: this.by, t: Date.now() }; }
  idle() { return this.depth === 0; }
  end() { if (--this.depth > 0) return; this.depth = 0; const g = this.grp; this.grp = null; if (g && g.p !== this.p) this.past.push(g); this.notify(); }
  cancel() { if (this.grp) { const p = this.grp.p; this.grp = null; this.depth = 0; this.swap(p); } }
  undo() { const s = this.past.pop(); if (!s) return null; this.future.push({ ...s, p: this.p }); this.swap(s.p); return s.label; }
  redo() { const s = this.future.pop(); if (!s) return null; this.past.push({ ...s, p: this.p }); this.swap(s.p); return s.label; }
  load(p: Project) { this.past = []; this.future = []; this.grp = null; this.depth = 0; const a = this.p; this.p = p; Object.assign(this.ui, { clips: [], range: null, edit: null, track: p.tracks.find(t => t.kind !== 'master')?.id ?? 0, x: 0, y: 0 }); for (const f of this.onProject) f(a, p); this.dirty = false; this.notify(); }
  set(u: Partial<UI>) { Object.assign(this.ui, u); if (KEEP.some(k => k in u)) try { localStorage.setItem('soniq.ui', JSON.stringify(Object.fromEntries(KEEP.map(k => [k, this.ui[k]])))); } catch { } this.notify(); }
}
export const S = new Store();
export function useS() { const [, f] = useReducer((x: number) => x + 1, 0); useEffect(() => { const g = () => f(0); S.subs.add(g); return () => { S.subs.delete(g); }; }, []); return S; }

// lookups
export const track = (id: Id, p = S.p) => p.tracks.find(t => t.id === id);
export const findClip = (id: Id, p = S.p): [Track, Clip] | null => { for (const t of p.tracks) { const c = t.clips.find(c => c.id === id); if (c) return [t, c]; } return null; };
export const nid = (d: Project) => d.nextId++;
export const scaleName = (p = S.p) => SCALES[p.scale][0];

// toasts and logs
export interface Toast { id: number; msg: string; kind: 'info' | 'err' | 'ok' }
export const toasts: Toast[] = []; let tid = 0;
export function toast(msg: string, kind: Toast['kind'] = 'info') { const t = { id: ++tid, msg, kind }; toasts.push(t); S.notify(); setTimeout(() => { const i = toasts.indexOf(t); if (i >= 0) { toasts.splice(i, 1); S.notify(); } }, kind === 'err' ? 8000 : 3500); }
