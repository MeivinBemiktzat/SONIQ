import http from 'node:http'; import { readFileSync, existsSync } from 'node:fs'; import { createRequire } from 'node:module'; import { fileURLToPath } from 'node:url';
const R = fileURLToPath(new URL('../../', import.meta.url)); let pw; try { pw = createRequire(import.meta.url)('playwright'); } catch { pw = createRequire('/')('playwright'); }
export const root = R;
/** serves the built app and the library; `routes` adds mock endpoints */
export async function open(routes = {}, ctx = {}) {
  const hits = []; const s = http.createServer(async (q, r) => {
    const u = decodeURIComponent(q.url.split('?')[0]); const h = Object.entries(routes).find(([k]) => u.startsWith(k));
    if (h) { const b = []; for await (const c of q) b.push(c); const body = Buffer.concat(b); let j; try { j = JSON.parse(body); } catch { } const rec = { u, method: q.method, headers: q.headers, body, j }; hits.push(rec); const o = await h[1](rec, hits); r.writeHead(o.status || 200, { 'content-type': o.type || 'application/json' }); return r.end(o.raw || JSON.stringify(o.json ?? {})); }
    const f = u === '/' ? R + 'app/dist/index.html' : /^\/library\/[is]\/[a-z0-9/]+\.opus$/.test(u) ? R + u.slice(1) : null; if (!f || !existsSync(f)) { r.writeHead(404); return r.end(); } r.writeHead(200, { 'content-type': f.endsWith('html') ? 'text/html; charset=utf-8' : 'audio/ogg' }); r.end(readFileSync(f));
  }); await new Promise(ok => s.listen(0, '127.0.0.1', ok)); const url = `http://127.0.0.1:${s.address().port}`;
  const b = await pw.chromium.launch({ env: { ...process.env, LANG: 'C.UTF-8', LC_ALL: 'C.UTF-8' }, args: ['--autoplay-policy=no-user-gesture-required', '--use-fake-ui-for-media-stream', '--use-fake-device-for-media-stream'] }); const c = await b.newContext({ viewport: { width: 1500, height: 900 }, acceptDownloads: true, ...ctx });
  // recordings come from this checkout, never from the network
  await c.route('https://raw.githubusercontent.com/**', x => { const m = /\/library\/(.+)$/.exec(x.request().url()); const f = R + 'library/' + m?.[1]; return m && existsSync(f) ? x.fulfill({ body: readFileSync(f), contentType: 'audio/ogg', headers: { 'access-control-allow-origin': '*' } }) : x.fulfill({ status: 404 }); });
  await c.addInitScript(() => { delete window.showSaveFilePicker; }); const p = await c.newPage(); const log = []; p.on('pageerror', e => log.push(e.stack || String(e))); p.on('console', m => m.type() === 'error' && !/status of (4|5)/.test(m.text()) && log.push(m.text())); await p.goto(url); await p.waitForSelector('.app');
  const run = (id, a = {}) => p.evaluate(([i, x]) => window.soniq.run(i, x), [id, a]); const st = f => p.evaluate(`(() => { const S = window.soniq.S, p = S.p; return (${f}); })()`);
  return { p, c, url, hits, log, run, st, fresh: (a = {}) => run('project.new', { template: 'empty', ...a }), close: async () => { await b.close(); s.close(); } };
}
let ok = 0; const bad = []; const only = process.env.ONLY;
export async function test(name, f) { if (only && !name.includes(only)) return; const t = Date.now(); try { await f(); ok++; console.log(`  ok   ${name} (${Date.now() - t}ms)`); } catch (e) { bad.push(name); console.log(`  FAIL ${name}\n       ${String(e.stack || e).split('\n').slice(0, 5).join('\n       ')}`); } }
export const is = (c, m = 'assertion') => { if (!c) throw new Error(m); };
export const eq = (a, b, m = '') => { if (JSON.stringify(a) !== JSON.stringify(b)) throw new Error(`${m} expected ${JSON.stringify(b)}, got ${JSON.stringify(a)}`); };
export const near = (a, b, d, m = '') => { if (!(Math.abs(a - b) <= d)) throw new Error(`${m} expected ${b}±${d}, got ${a}`); };
export const rejects = async (f, m = 'should be refused') => { try { await f(); } catch { return; } throw new Error(m); };
export const done = () => { console.log(`${ok} passed, ${bad.length} failed${bad.length ? ': ' + bad.join(' | ') : ''}`); process.exit(bad.length ? 1 : 0); };
/** 16 bit mono WAV */
export const wav = (secs, fn, sr = 48000) => { const n = Math.round(secs * sr), b = Buffer.alloc(44 + n * 2); b.write('RIFF', 0); b.writeUInt32LE(36 + n * 2, 4); b.write('WAVEfmt ', 8); b.writeUInt32LE(16, 16); b.writeUInt16LE(1, 20); b.writeUInt16LE(1, 22); b.writeUInt32LE(sr, 24); b.writeUInt32LE(sr * 2, 28); b.writeUInt16LE(2, 32); b.writeUInt16LE(16, 34); b.write('data', 36); b.writeUInt32LE(n * 2, 40); for (let i = 0; i < n; i++) b.writeInt16LE(Math.round(Math.max(-1, Math.min(1, fn(i / sr))) * 32767), 44 + i * 2); return b; };
