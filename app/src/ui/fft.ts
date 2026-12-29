// Display-only spectrum of the scope buffer (interleaving: consecutive mono samples), smoothed over time.
const N = 4096, re = new Float32Array(N), im = new Float32Array(N), win = Float32Array.from({ length: N }, (_, i) => 0.5 - 0.5 * Math.cos(2 * Math.PI * i / N)); const sm = new Float32Array(N / 2).fill(-120); let last: Float32Array | null = null;
export function spectrum(x: Float32Array): Float32Array | null {
  if (!x || x.length < N) return null; if (x === last) return sm; last = x; const o = x.length - N; for (let i = 0; i < N; i++) { re[i] = x[o + i] * win[i]; im[i] = 0; }
  for (let i = 1, j = 0; i < N; i++) { let b = N >> 1; for (; j & b; b >>= 1) j ^= b; j ^= b; if (i < j) { const t = re[i]; re[i] = re[j]; re[j] = t; } }
  for (let L = 2; L <= N; L <<= 1) { const a = -2 * Math.PI / L, wr = Math.cos(a), wi = Math.sin(a), H = L >> 1; for (let i = 0; i < N; i += L) { let c = 1, s = 0; for (let k = 0; k < H; k++) { const p = i + k, q = p + H, tr = re[q] * c - im[q] * s, ti = re[q] * s + im[q] * c; re[q] = re[p] - tr; im[q] = im[p] - ti; re[p] += tr; im[p] += ti; const nc = c * wr - s * wi; s = c * wi + s * wr; c = nc; } } }
  for (let i = 0; i < N / 2; i++) { const d = 10 * Math.log10((re[i] * re[i] + im[i] * im[i]) / (N * N / 16) + 1e-12); sm[i] = d > sm[i] ? sm[i] + (d - sm[i]) * 0.6 : sm[i] + (d - sm[i]) * 0.12; } return sm;
}
