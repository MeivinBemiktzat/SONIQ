// What the agent remembers: lasting notes, the conversation of every project, and the projects themselves.
import { register as def, setGroup, summary } from './commands';
import { S } from './store';
import { listLocal, openLocal, saveLocal } from './files';
import type { Msg, Turn } from './ai';
import type { Project } from './types';

export interface Note { id: number; text: string; /** 'user' = always, otherwise a project id */ scope: string; t: number }
const read = (): Note[] => { try { const l = JSON.parse(localStorage.getItem('soniq.memory') || '[]'); return Array.isArray(l) ? l : []; } catch { return []; } };
export const notes = { list: read() };
const keep = () => { try { localStorage.setItem('soniq.memory', JSON.stringify(notes.list)); } catch { } S.notify(); };
export const addNote = (text: string, scope: string) => { const same = notes.list.find(x => x.text === text && x.scope === scope); if (same) return same; const n = { id: Math.max(0, ...notes.list.map(x => x.id)) + 1, text: text.slice(0, 600), scope, t: Date.now() }; notes.list = [...notes.list, n].slice(-300); keep(); return n; };
export const dropNote = (id: number) => { const n = notes.list.length; notes.list = notes.list.filter(x => x.id !== id); keep(); return notes.list.length < n; };

export interface Plan { text: string; done: boolean }
export interface Talk { id: string; name: string; t: number; msgs: Msg[]; turns: Turn[]; plan: Plan[] }
let dbp: Promise<IDBDatabase> | null = null;
const db = () => dbp ||= new Promise((ok, no) => { const r = indexedDB.open('soniq-mind', 1); r.onupgradeneeded = () => { r.result.createObjectStore('talks', { keyPath: 'id' }); }; r.onsuccess = () => ok(r.result); r.onerror = () => { dbp = null; no(r.error); }; });
const tx = async <T,>(mode: IDBTransactionMode, f: (s: IDBObjectStore) => IDBRequest<T>): Promise<T> => { const d = await db(); return new Promise((ok, no) => { const t = d.transaction('talks', mode), r = f(t.objectStore('talks')); t.oncomplete = () => ok(r.result); t.onerror = t.onabort = () => no(t.error || r.error); }); };
export const saveTalk = (t: Talk) => tx('readwrite', s => s.put(JSON.parse(JSON.stringify(t)))).catch(() => { });
export const loadTalk = (id: string) => tx<Talk | undefined>('readonly', s => s.get(id)).catch(() => undefined);
export const dropTalk = (id: string) => tx('readwrite', s => s.delete(id)).catch(() => { });
const talks = () => tx<Talk[]>('readonly', s => s.getAll()).catch(() => [] as Talk[]);

/** what is put in front of the agent with every request */
export async function recall() { const l = (await listLocal()).filter(x => x.id !== S.p.id).slice(0, 12); const show = (x: Note) => `#${x.id} ${x.text}`; return { aboutUser: notes.list.filter(x => x.scope === 'user').slice(-80).map(show), aboutThisProject: [...notes.list.filter(x => x.scope === S.p.id).slice(-60).map(show), ...(S.p.notes ? ['פנקס הפרויקט: ' + S.p.notes.slice(0, 2000)] : [])], otherProjects: l.map(x => ({ id: x.id, name: x.name, saved: new Date(x.saved).toISOString().slice(0, 16), tracks: x.tracks, seconds: Math.round(x.secs) })) }; }

const s = (d: string, req = false, e?: string[]) => ({ t: 'str' as const, d, req, e });
const find = async (q: string) => { const l = await listLocal(); const w = String(q).trim().toLowerCase(); const r = l.find(x => x.id === q) || l.find(x => x.name.toLowerCase() === w) || l.find(x => x.name.toLowerCase().includes(w)); if (!r) throw new Error(`לא נמצא פרויקט ״${q}״. קיימים: ${l.map(x => x.name).slice(0, 20).join(', ') || 'אין'}`); return r; };
setGroup('זיכרון ופרויקטים');
def('memory.save', 'שמירה בזיכרון', 'זוכר עובדה או העדפה קבועה של המשתמש (user) או החלטה בפרויקט הנוכחי (project). משפט אחד, ברור גם בלי ההקשר', { text: s('מה לזכור', true), scope: s('user = תמיד, project = רק בפרויקט זה', true, ['user', 'project']) }, a => ({ id: addNote(String(a.text).trim(), a.scope === 'user' ? 'user' : S.p.id).id }), { ro: true });
def('memory.forget', 'מחיקה מהזיכרון', 'מוחק פריט שהתיישן או שהמשתמש ביטל', { id: { t: 'int', d: 'מספר הפריט', req: true } }, a => { if (!dropNote(+a.id)) throw new Error('פריט לא קיים'); }, { ro: true });
def('memory.search', 'חיפוש בשיחות קודמות', 'מחפש בכל השיחות בכל הפרויקטים ובזיכרון. להשתמש כשהמשתמש מזכיר משהו מהעבר', { query: s('מילים לחיפוש. ריק = ההודעות האחרונות') }, async a => { const w = String(a.query || '').toLowerCase().split(/\s+/).filter(x => x.length > 1); const o: any[] = []; for (const t of (await talks()).sort((x, y) => y.t - x.t)) for (const m of t.msgs) { if (m.who === 'err' || !m.text) continue; const n = w.filter(x => m.text.toLowerCase().includes(x)).length; if (!w.length || n) o.push({ n, t: m.t, project: t.name, who: m.who === 'me' ? 'user' : 'agent', text: m.text.slice(0, 700) }); } return { found: o.sort((x, y) => y.n - x.n || y.t - x.t).slice(0, 25).map(({ n, t, ...x }) => ({ ...x, when: new Date(t).toISOString().slice(0, 16) })), notes: notes.list.filter(x => w.some(q => x.text.toLowerCase().includes(q))).map(x => x.text) }; }, { ro: true });
def('project.list', 'רשימת הפרויקטים', 'כל הפרויקטים השמורים במחשב', {}, async () => (await listLocal()).map(x => ({ id: x.id, name: x.name, saved: new Date(x.saved).toISOString().slice(0, 16), tracks: x.tracks, seconds: Math.round(x.secs), ...(x.id === S.p.id ? { open: true } : {}) })), { ro: true });
def('project.peek', 'הצצה לפרויקט אחר', 'קורא רצועות, כלים, אפקטים ומבנה של פרויקט שמור בלי לפתוח אותו', { project: s('שם או מזהה', true) }, async a => summary(false, (await find(a.project)).p as Project), { ro: true });
def('project.open', 'פתיחת פרויקט שמור', 'שומר את הנוכחי ופותח פרויקט אחר. רק כשהמשתמש ביקש', { project: s('שם או מזהה', true) }, async a => { const r = await find(a.project); if (S.dirty) await saveLocal(); await openLocal(r.id); return { name: r.name }; });
try { navigator.storage?.persist?.(); } catch { }
