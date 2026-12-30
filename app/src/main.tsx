import * as lib from './library';
import { render, options } from 'preact';
import { S, toast } from './store';
import './speech';
import './craft';
import { App } from './ui/App';
import { openLocal } from './files';
import * as cmds from './commands';
import * as engine from './engine';
import * as ai from './ai';
import { media } from './media';
import { FX, INST } from './catalog';
// Preact 11 no longer appends px to numeric styles
const UNIT = /^(flex|opacity|zIndex|order|fontWeight|lineHeight|--)/; const pv = options.vnode; options.vnode = v => { const s = typeof v.type === 'string' && (v.props as any)?.style; if (s && typeof s === 'object') { const o: any = {}; for (const k in s) o[k] = typeof s[k] === 'number' && !UNIT.test(k) ? s[k] + 'px' : s[k]; (v.props as any).style = o; } pv?.(v); };
(window as any).soniq = { S, run: cmds.run, CMDS: cmds.CMDS, engine, ai, media, FX, INST, lib };
render(<App />, document.getElementById('app')!);
const last = (() => { try { return localStorage.getItem('soniq.last'); } catch { return null; } })();
if (last) openLocal(last).catch(() => { });
addEventListener('beforeunload', e => { if (S.dirty || engine.live.recording) e.preventDefault(); });
addEventListener('unhandledrejection', e => { if (e.reason?.name !== 'AbortError') { console.error(e.reason); toast(e.reason?.message || 'שגיאה לא צפויה', 'err'); } });
const host = (window as any).__SONIQ_HOST__; if (host) { const ping = () => fetch('/api/ping', { headers: { 'x-soniq-token': host.token } }).catch(() => { }); ping(); setInterval(ping, 5000); addEventListener('pagehide', () => navigator.sendBeacon('/api/bye?' + host.token)); addEventListener('pageshow', ping); }
