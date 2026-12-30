import { WasmHost } from './wasmhost';
declare const registerProcessor: any, sampleRate: number, currentTime: number; declare class AudioWorkletProcessor { port: MessagePort; constructor(o?: any) }
class Soniq extends AudioWorkletProcessor {
  h: WasmHost; rec = false; n = 0; recL = new Float32Array(2048); recR = new Float32Array(2048); rn = 0; rpos = 0; inPk = 0; load = 0; alive = true;
  constructor(o: any) {
    super(); this.h = new WasmHost(o.processorOptions.wasm, sampleRate);
    this.port.onmessage = e => { const m = e.data;
      if (m.calls) for (const c of m.calls) this.h.call(c);
      else if (m.begin) this.h.x[m.pcm ? 'pcm_begin' : 'buf_begin'](m.begin, m.n, m.ch, m.sr);
      else if (m.pcm && !m.end) this.h.chunk16(m.c, m.pcm);
      else if (m.chunk) this.h.chunk(m.c, m.chunk);
      else if (m.end) { this.h.x[m.pcm ? 'pcm_end' : 'buf_end'](); this.port.postMessage({ loaded: m.end }); }
      else if ('rec' in m) { if (this.rec && !m.rec) this.flush(); this.rec = m.rec; if (!m.rec) this.port.postMessage({ recEnd: 1 }); }
      else if (m.quit) this.alive = false;
    };
    this.port.postMessage({ ready: 1 });
  }
  flush() { if (this.rn) this.port.postMessage({ recd: [this.recL.slice(0, this.rn), this.recR.slice(0, this.rn)], pos: this.rpos }); this.rn = 0; }
  process(ins: Float32Array[][], outs: Float32Array[][]) {
    const x = this.h.x, o = outs[0], n = o[0].length, t0 = (globalThis as any).Date.now();
    const p = x.io_ptr(), io = new Float32Array(this.h.mem.buffer, p, 512); const i = ins[0]; const has = i && i.length > 0;
    if (has) { io.set(i[0], 0); io.set(i[1] || i[0], 128); for (let k = 0; k < n; k++) { const a = Math.abs(i[0][k]); if (a > this.inPk) this.inPk = a; } }
    const pos = x.pos();
    if (this.rec && has) {
      // a loop wrap or seek starts a new chunk
      if (this.rn && this.rpos + this.rn !== pos) this.flush();
      if (!this.rn) this.rpos = pos;
      this.recL.set(i[0], this.rn); this.recR.set(i[1] || i[0], this.rn); this.rn += n; if (this.rn >= 2048) this.flush();
    }
    x.process(n, has ? 1 : 0);
    const io2 = new Float32Array(this.h.mem.buffer, x.io_ptr(), 512);
    o[0].set(io2.subarray(256, 256 + n)); if (o[1]) o[1].set(io2.subarray(384, 384 + n));
    this.load += (globalThis as any).Date.now() - t0;
    this.n += n;
    if (this.n >= 1024) {
      const m = this.h.ret(x.meters()); this.port.postMessage({ m, pos: x.pos(), t: currentTime, inPk: this.inPk, load: this.load / (this.n / sampleRate * 1000), sc: this.h.ret(x.scope_read()) });
      this.n = 0; this.inPk = 0; this.load = 0;
    }
    return this.alive;
  }
}
registerProcessor('soniq', Soniq);
