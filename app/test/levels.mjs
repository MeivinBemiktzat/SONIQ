// Measures every recorded instrument through the engine and evens out their loudness: node test/levels.mjs <shard/shards> <out.json>
// Without an output file it only checks that no instrument is far from the others.
import { writeFileSync } from 'node:fs'; import { open } from './lib.mjs';
const [k, n] = (process.argv[2] || '0/1').split('/').map(Number), out = process.argv[3]; const { p, run, fresh, close } = await open(); const only = process.env.ONLY?.split(',');
const all = await p.evaluate(() => window.soniq.lib.RINST.map(i => { const r = [...new Set(i.zones.filter(z => !z[16]).map(z => z[4]))].sort((a, b) => a - b); return { id: i.id, drum: !!i.drum, lo: r[0], hi: r[r.length - 1], gain: i.params.gain }; })); const res = {}, bad = [];
for (const i of all.filter((x, j) => only ? only.includes(x.id) : j % n === k)) {
  try {
    await fresh(); const { track } = await run('track.add', { kind: 'inst', instrument: i.id });
    if (i.drum) await run('gen.drums', { style: 'pop', track, bars: 2 }); else { const at = [.3, .45, .6, .5, .7, .55, .4, .5].map(q => Math.round(i.lo + (i.hi - i.lo) * q)); await run('clip.addMidi', { track, bar: 1, bars: 2, notes: at.map((p, s) => ({ s, d: .95, p, v: .8 })) }); }
    const m = (await run('mix.analyze', { track }))[0]; const tp = m.tp ?? m.truePeak ?? m.peak; const g = Math.round((i.gain + Math.max(-12, Math.min(12, -19 - m.lufs, -2 - tp))) * 10) / 10; res[i.id] = g; if (!(m.lufs > -34)) bad.push(`${i.id} ${m.lufs}`); if (process.env.V) console.log(i.id, m.lufs, tp, i.gain, g);
  } catch (e) { bad.push(`${i.id} ${String(e).slice(0, 120)}`); }
}
if (out) writeFileSync(out, JSON.stringify(res)); console.log(Object.keys(res).length, 'measured;', bad.length ? 'far or failing: ' + bad.join(' | ') : 'all in range'); await close(); process.exit(bad.length && !out ? 1 : 0);
