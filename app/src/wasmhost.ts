// Thin wrapper around the Rust engine; shared by the AudioWorklet, the background worker and the main thread.
import type { Call } from './types';
export class WasmHost {
  x: any; mem: WebAssembly.Memory;
  constructor(bytes: BufferSource, sr: number) {
    const inst = new WebAssembly.Instance(new WebAssembly.Module(bytes), {});
    this.x = inst.exports; this.mem = this.x.memory; this.x.init(sr);
  }
  call([f, args, data, stride]: Call) {
    let n = 0;
    if (data) { const p = this.x.scratch(data.length); new Float64Array(this.mem.buffer, p, data.length).set(data); n = data.length / stride; }
    return this.x[f](...args.map(a => a === null ? n : a));
  }
  buffer(id: number, chs: Float32Array[] | Int16Array[], sr: number) {
    if (chs[0] instanceof Int16Array) { this.x.pcm_begin(id, chs[0].length, chs.length, sr); chs.forEach((c, i) => this.chunk16(i, c as Int16Array)); this.x.pcm_end(); return; }
    this.x.buf_begin(id, chs[0].length, chs.length, sr);
    chs.forEach((c, i) => this.chunk(i, c as Float32Array)); this.x.buf_end();
  }
  chunk(ch: number, d: Float32Array) { const p = this.x.buf_chunk(ch, d.length); new Float32Array(this.mem.buffer, p, d.length).set(d); }
  chunk16(ch: number, d: Int16Array) { const p = this.x.pcm_chunk(ch, d.length); new Int16Array(this.mem.buffer, p, d.length).set(d); }
  read(id: number): Float32Array[] {
    const n = this.x.buf_len(id), o = [new Float32Array(this.mem.buffer, this.x.buf_ptr(id, 0), n).slice()];
    if (this.x.buf_stereo(id)) o.push(new Float32Array(this.mem.buffer, this.x.buf_ptr(id, 1), n).slice());
    return o;
  }
  ret(n: number) { return new Float32Array(this.mem.buffer, this.x.out_ptr(), n).slice(); }
  bytes(n: number) { return new Uint8Array(this.mem.buffer, this.x.bytes_ptr(), n).slice(); }
}
