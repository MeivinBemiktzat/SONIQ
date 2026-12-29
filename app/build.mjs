import { execSync } from 'node:child_process'; import { build } from 'esbuild'; import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url'; process.chdir(fileURLToPath(new URL('.', import.meta.url)));
const wasm = readFileSync('../target/wasm32-unknown-unknown/release/soniq_engine.wasm').toString('base64');
const js = async (entry, define = {}) => (await build({ entryPoints: [entry], bundle: true, write: false, minify: true, format: 'iife', target: 'es2022', charset: 'utf8', jsx: 'automatic', jsxImportSource: 'preact', loader: { '.woff2': 'dataurl' }, define })).outputFiles[0].text;
const worklet = await js('src/worklet.ts'), worker = await js('src/worker.ts');
// recordings are fetched from the exact commit this catalogue was built from
const libref = execSync('git log -1 --format=%H -- ../library/index.json').toString().trim() || 'main';
const main = await js('src/main.tsx', { __LIBRARY__: JSON.stringify(readFileSync('../library/index.json', 'utf8')), __LIBREF__: JSON.stringify(libref), __WASM__: JSON.stringify(wasm), __WORKLET__: JSON.stringify(worklet), __WORKER__: JSON.stringify(worker) });
const F = (pkg, fam, sub, ws, range) => ws.map(w => `@font-face{font-family:"${fam}";font-weight:${w};font-display:swap;src:url(data:font/woff2;base64,${readFileSync(`node_modules/@fontsource/${pkg}/files/${pkg}-${sub}-${w}-normal.woff2`).toString('base64')}) format("woff2");unicode-range:${range}}`).join('');
const HE = 'U+0307-0308,U+0590-05FF,U+200C-2010,U+20AA,U+25CC,U+FB1D-FB4F', LA = 'U+0000-00FF,U+2000-200B,U+2011-206F,U+20AC,U+2122,U+2212';
const css = F('ibm-plex-sans-hebrew', 'IBM Plex Sans Hebrew', 'hebrew', [400, 600], HE) + F('ibm-plex-sans-hebrew', 'IBM Plex Sans Hebrew', 'latin', [400, 600], LA) + F('ibm-plex-mono', 'IBM Plex Mono', 'latin', [400, 500], LA) + readFileSync('src/ui/style.css', 'utf8');
const safe = s => s.replace(/<\/script/gi, '<\\/script').replace(/<!--/g, '<\\!--');
const icon = `data:image/svg+xml,${encodeURIComponent('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 22 22"><rect width="22" height="22" rx="5" fill="#141618"/><path d="M4 11v.01M7.500 8v6M11 4.500v13M14.500 8.500v5M18 7v8" stroke="#4fc3b7" stroke-width="2" stroke-linecap="round"/></svg>')}`;
const html = `<!DOCTYPE html>\n<html lang="he" dir="rtl" data-theme="dark">\n<head>\n<meta charset="utf-8">\n<meta name="viewport" content="width=device-width,initial-scale=1">\n<title>SONIQ</title>\n<meta name="description" content="אולפן אודיו מקצועי בעברית">\n<link rel="icon" href="${icon}">\n<meta name="soniq-library" content="${libref}">\n<!--HOST-->\n<style>${css}</style>\n</head>\n<body>\n<div id="app"></div>\n<script>${safe(main)}</script>\n</body>\n</html>\n`;
mkdirSync('dist', { recursive: true }); writeFileSync('dist/index.html', html); console.log('dist/index.html', (html.length / 1024).toFixed(0) + ' KB');
