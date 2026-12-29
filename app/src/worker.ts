// Background worker: offline rendering and heavy analysis with the same engine as live playback.
import { WasmHost } from './wasmhost';
let wasm: ArrayBuffer;
const T = (a: ArrayBufferView[]) => a.map(x => x.buffer) as Transferable[];
self.onmessage = e => {
  const m = e.data; if (m.wasm) { wasm = m.wasm; return; }
  try { const [r, tr] = run(m); (self as any).postMessage({ id: m.id, r }, tr); } catch (err: any) { (self as any).postMessage({ id: m.id, err: String(err?.message || err) }); }
};
function run(m: any): [any, Transferable[]] {
  const h = new WasmHost(wasm, m.sr), x = h.x;
  for (const b of m.bufs || []) h.buffer(b.id, b.ch, b.sr || m.sr);
  if (m.op === 'render') {
    x.set_offline(1); for (const c of m.calls) h.call(c);
    const lat = x.latency(), n = Math.max(1, Math.round(m.len)), tail = lat, L = new Float32Array(n), R = new Float32Array(n); x.play(m.start, 0); let w = -tail, last = 0;
    while (w < n) { x.process(128, 0); const io = new Float32Array(h.mem.buffer, x.io_ptr() + 1024, 256); const a = Math.max(0, -w), k = Math.min(128, n - w); if (k > a) { L.set(io.subarray(a, k), w + a); R.set(io.subarray(128 + a, 128 + k), w + a); } w += 128;
      const p = Math.floor(Math.max(0, w) / n * 50); if (p !== last) { last = p; (self as any).postMessage({ id: m.id, progress: p / 50 }); } }
    return [[L, R], T([L, R])];
  }
  const f = m.args || [];
  switch (m.op) {
    case 'stats': case 'tempo': case 'key': case 'notes': case 'onsets': case 'regions': case 'spectrogram': { const o = h.ret(x['op_' + m.op](1, ...f)); return [o, T([o])]; }
    case 'stretch': case 'denoise': case 'resample': { x['op_' + m.op](1, 2, ...f); const o = h.read(2); return [o, T(o)]; }
    case 'flac': { const o = h.bytes(x.op_flac(1, ...f)); return [o, T([o])]; }
  }
  throw new Error('unknown op ' + m.op);
}
