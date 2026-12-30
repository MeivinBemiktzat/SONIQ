// The agent's ears: the rendered music is measured here, and played to a model that can hear.
import { register as def, setGroup, r2 } from './commands';
import { S } from './store';
import { cfg, chat, conf, http, hdr, models, PROVIDERS } from './ai';
import { isolate, mp3, render } from './files';
import { stats } from './offline';
import { SR } from './media';
import { b2s, s2b, barLen, songEnd, clipEnd } from './time';
import type { Id } from './types';

const mmss = (x: number) => `${Math.floor(x / 60)}:${String(Math.floor(x % 60)).padStart(2, '0')}`;
export const canHear = (id: string) => conf(id).ready && (id === 'gemini' || id === 'openai' || id === 'openrouter' || id === 'mistral');
/** provider used for listening, or '' */
export const earOf = (): string => cfg.ear === 'off' ? '' : cfg.ear ? (canHear(cfg.ear) ? cfg.ear : '') : canHear(cfg.active) ? cfg.active : PROVIDERS.map(p => p.id).find(canHear) || '';
async function earModel(id: string): Promise<string> { const c = conf(id); if (id === 'gemini') return /tts|image|embed/.test(c.model) ? 'gemini-flash-latest' : c.model; if (id === 'openrouter') { const l: string[] = ((await (await http(c.base + '/models?input_modalities=audio', { method: 'GET', headers: hdr(id, false) })).json()).data || []).map((m: any) => m.id); const m = l.includes(c.model) ? c.model : l.find(x => /gemini.*flash(?!.*lite)/.test(x)) || l[0]; if (!m) throw new Error('אין מודל ששומע אודיו'); return m; }
  const l = (await models(id)).all.filter(x => id === 'openai' ? /audio/.test(x) && !/realtime|transcri|tts/.test(x) : /voxtral/.test(x) && !/transcri|tts|realtime/.test(x)); const m = l.filter(x => !/mini/.test(x)).sort().at(-1) || l.at(-1); if (!m) throw new Error('בחשבון אין מודל ששומע אודיו'); return m; }
const b64 = async (b: Blob) => { const u = new Uint8Array(await b.arrayBuffer()); let o = ''; for (let i = 0; i < u.length; i += 32768) o += String.fromCharCode(...u.subarray(i, i + 32768)); return btoa(o); };
async function ask(id: string, model: string, audio: string, text: string): Promise<string> { const c = conf(id), signal = chat.ctl?.signal, tries = 5;
  if (id === 'gemini') { const j = await (await http(`${c.base}/models/${model}:generateContent`, { headers: hdr(id), signal, tries, body: JSON.stringify({ contents: [{ role: 'user', parts: [{ inlineData: { mimeType: 'audio/mp3', data: audio } }, { text }] }] }) })).json(); return (j.candidates?.[0]?.content?.parts || []).filter((q: any) => q.text && !q.thought).map((q: any) => q.text).join(''); }
  const j = await (await http(c.base + '/chat/completions', { headers: hdr(id), signal, tries, body: JSON.stringify({ model, ...(id === 'openai' ? { modalities: ['text'] } : {}), messages: [{ role: 'user', content: [{ type: 'input_audio', input_audio: id === 'mistral' ? audio : { data: audio, format: 'mp3' } }, { type: 'text', text }] }] }) })).json(); const m = j.choices?.[0]?.message?.content; return typeof m === 'string' ? m : (m || []).map((q: any) => q.text || '').join(''); }

interface Sec { name: string; from: number; to: number }
/** markers divide the song; without them every 8 bars is a section */
const sections = (a: number, e: number): Sec[] => { const L = barLen(), m = S.p.markers.filter(x => x.beat > a - 1e-6 && x.beat < e - 1e-6).sort((x, y) => x.beat - y.beat); if (m.length > 1) return [...(m[0].beat > a + L ? [{ name: 'לפני ' + m[0].name, from: a, to: m[0].beat }] : []), ...m.map((x, i) => ({ name: x.name, from: x.beat, to: m[i + 1]?.beat ?? e }))]; const o: Sec[] = []; for (let b = a; b < e - 1e-6; b += L * 8) o.push({ name: `תיבות ${Math.round(b / L) + 1}–${Math.round(Math.min(e, b + L * 8) / L)}`, from: b, to: Math.min(e, b + L * 8) }); return o; };
/** groups of four bars whose content is exactly the same */
export function repeats(a = 0, e = songEnd()) { const L = barLen() * 4, m = new Map<string, number[]>(); let n = 0; for (let b = a; b < e - 1e-6; b += L) { const k = S.p.tracks.filter(t => !t.mute).map(t => t.clips.filter(c => !c.mute && c.start < b + L - 1e-6 && clipEnd(c) > b + 1e-6).map(c => c.kind === 'audio' ? `a${c.buf}:${r2(c.start - b)}:${r2(c.off)}:${c.rate}` : c.notes.flatMap(x => { const o: string[] = [], P = c.loopLen && c.loopLen > 0 ? c.loopLen : 0; for (let s = c.start + x.s; s < Math.min(b + L, clipEnd(c)) - 1e-6; s += P || 1e9) if (s >= b - 1e-6) o.push(`${x.p}:${r2(s - b)}`); return o; }).sort().join()).filter(Boolean).join('/')).filter(Boolean).join('|'); if (!k) continue; n++; m.set(k, [...(m.get(k) || []), Math.round(b / barLen()) + 1]); } return { blocks: n, different: m.size, identical: [...m.values()].filter(x => x.length > 1).map(x => 'תיבות ' + x.join(', ')) }; }
export async function measure(ch: Float32Array[], a: number, e: number) { const t0 = b2s(a), at = (b: number) => Math.min(ch[0].length, Math.round((b2s(b) - t0) * SR)); const L = barLen(); const whole = await stats(ch);
  const secs = await Promise.all(sections(a, e).filter(x => at(x.to) - at(x.from) > SR / 2).map(async x => { const v = await stats(ch.map(c => c.slice(at(x.from), at(x.to)))); return { section: x.name, bars: `${Math.round(x.from / L) + 1}–${Math.round(x.to / L)}`, time: mmss(b2s(x.from) - t0), lufs: v.lufs, peak: v.peak, low: v.low, mid: v.mid, high: v.high }; }));
  const holes: string[] = []; for (let b = a; b < e - 1e-6; b += L) { const i0 = at(b), i1 = at(b + L); let q = 0; for (let i = i0; i < i1; i += 5) q += ch[0][i] ** 2 + ch[1][i] ** 2; if (i1 - i0 > SR / 4 && q / ((i1 - i0) / 5) < 2e-6) holes.push(String(Math.round(b / L) + 1)); }
  const warn: string[] = []; if (whole.truePeak > 0) warn.push(`עיוות: שיא אמיתי ${whole.truePeak} dBTP`); if (holes.length) warn.push('תיבות שקטות לגמרי: ' + holes.join(', ')); const ls = secs.map(x => x.lufs); if (secs.length > 2 && Math.max(...ls) - Math.min(...ls) < 2.5) warn.push('כמעט אין הבדל עוצמה בין הקטעים, השיר נשמע שטוח'); return { seconds: r2(ch[0].length / SR), lufs: whole.lufs, truePeak: whole.truePeak, dynamicRange: whole.lra, balance: { low: whole.low, mid: whole.mid, high: whole.high }, sections: secs, warnings: warn }; }

const LISTEN = (what: string, map: string, req: string, q: string) => `You are a demanding music producer with excellent ears. The attached audio is ${what}. Listen to all of it and judge only what you really hear, not what the plan says.
${map ? 'Planned sections (time in the attached audio):\n' + map + '\n' : ''}${req ? 'What the user asked for:\n"""' + req + '"""\n' : ''}${q ? 'Question to answer first: ' + q + '\n' : ''}
Answer in Hebrew, short and concrete, with timestamps (m:ss):
1. מה נשמע בפועל, קטע אחר קטע (קצב, כלים, מלודיה, אנרגיה, מילים שנאמרות והאם הן מובנות).
2. מה לא תואם לבקשת המשתמש.
3. בעיות: זיופים, תווים שמתנגשים, חוסר קצב, חזרתיות משעממת, חורים, צליל חלש או מעוות, קול שנבלע, מעברים חלשים.
4. עד 8 תיקונים לפי חשיבות. בכל אחד: זמן, מה לשנות, ואיך.
5. ציון 1-10 לכמה זה עונה לבקשה ונשמע מקצועי. היה כן, אל תחמיא.
If no audio reached you, answer only: NO_AUDIO`;
setGroup('האזנה');
def('mix.listen', 'האזנה למוזיקה', 'מנגן לסוכן את מה שנבנה: מחזיר מה באמת נשמע, בעיות עם זמנים, תיקונים וציון, יחד עם מדידות וזיהוי חזרות. חובה אחרי בנייה או שינוי מוזיקלי משמעותי ולפני סיום', { bar: { t: 'num', d: 'תיבת התחלה, ברירת מחדל 1' }, bars: { t: 'num', d: 'כמה תיבות, ברירת מחדל עד הסוף' }, track: { t: 'str', d: 'רק רצועה אחת, לבדה' }, question: { t: 'str', d: 'מה לבדוק במיוחד' }, measureOnly: { t: 'bool', d: 'רק מדידות, מהיר וללא שליחה לספק' } }, async a => {
  const end = songEnd(), L = barLen(); if (!end) throw new Error('הפרויקט ריק, אין למה להקשיב'); const from = Math.max(0, ((+a.bar || 1) - 1) * L); if (from >= end) throw new Error('הטווח אחרי סוף הפרויקט'); const to = Math.min(end, a.bars ? from + a.bars * L : end, s2b(b2s(from) + 600));
  const t = a.track != null && a.track !== '' ? S.p.tracks.find(x => String(x.id) === String(a.track) || x.name === a.track) : null; if (a.track && !t) throw new Error('רצועה לא קיימת: ' + a.track);
  try { S.set({ busy: { label: 'מאזין למוזיקה', p: -1 } }); const ch = await render({ start: from, end: to, tail: 0.3, label: 'מאזין למוזיקה', p: t && t.kind !== 'master' ? isolate(S.p, t.id as Id, true) : S.p }); const m = await measure(ch, from, to); const out: any = { range: `תיבות ${Math.round(from / L) + 1}–${Math.round(to / L)}`, measured: m, repetition: repeats(from, to) }; const id = a.measureOnly ? '' : earOf();
    if (!id) { if (!a.measureOnly) out.heard = 'אין ספק מחובר ששומע אודיו, ולכן אלה מדידות בלבד. אל תטען ששמעת את השיר.'; return out; }
    S.set({ busy: { label: 'מאזין למוזיקה', p: -1 } }); try { const model = await earModel(id); const mono = ch[0].map((v, i) => (v + ch[1][i]) / 2); const audio = await b64(await mp3([mono], 96, 'SONIQ')); const req = chat.turns.filter(x => x.role === 'user' && !x.auto).slice(-3).map(x => x.text).join('\n---\n').slice(-6000); const map = sections(from, to).map(x => `${mmss(b2s(x.from) - b2s(from))} ${x.name}`).join('\n'); S.set({ busy: { label: 'מאזין למוזיקה', p: -1 } });
      const heard = await ask(id, model, audio, LISTEN(t ? `the track "${t.name}" alone` : 'the current mix', map, req, a.question || '')); if (!heard || /^\W*NO_AUDIO/.test(heard)) out.heard = 'המודל לא קיבל את האודיו. אלה מדידות בלבד.'; else { out.heard = heard; out.by = `${conf(id).name} · ${model}`; } } catch (e: any) { if (e.name === 'AbortError') throw e; out.heard = 'ההאזנה נכשלה (' + e.message + '). אלה מדידות בלבד, אל תטען ששמעת.'; }
    return out; } finally { S.set({ busy: null }); } }, { ro: true });
