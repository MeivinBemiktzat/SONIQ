// node test/run.mjs - builds nothing; run `node build.mjs` first
import { spawn } from 'node:child_process'; import { fileURLToPath } from 'node:url';
const jobs = [['studio'], ['ai'], ['ui'], ['library', { SHARD: '0/2' }], ['library', { SHARD: '1/2', ONLY: 'songs' }]]; let bad = 0, i = 0;
const work = async () => { while (i < jobs.length) { const [n, e] = jobs[i++]; await new Promise(ok => { let o = ''; const c = spawn(process.execPath, [fileURLToPath(new URL(n + '.mjs', import.meta.url))], { env: { ...process.env, ...e } }); c.stdout.on('data', d => o += d); c.stderr.on('data', d => o += d); c.on('close', r => { console.log(`── ${n} ${Object.values(e || {}).join(' ')}\n${o}`); if (r) bad++; ok(); }); }); } };
await Promise.all([work(), work()]); process.exit(bad ? 1 : 0);
