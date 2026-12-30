"""Builds the sounds listed in freesound.json (CC0 rows of the Freesound mirror on Hugging Face). Usage: freesound.py [shard shards]"""
import sys, time, urllib.parse, threading
from common import *
DS = 'benjamin-paine/freesound-laion-640k'; LIST = os.path.join(os.path.dirname(os.path.abspath(__file__)), 'freesound.json'); AM = 'אווירה'; LP = 'לופים'
hold = [0.0]; lock = threading.Lock()
def fetch(row, dst):
    """One row of the data set as FLAC; every worker pauses when the server asks for it"""
    for t in range(7):
        w = hold[0] - time.time()
        if w > 0: time.sleep(w)
        r = subprocess.run(['curl', '-sS', '-m', '60', '-w', '\n%{http_code} %header{retry-after}', f'https://datasets-server.huggingface.co/rows?dataset={urllib.parse.quote(DS, safe="")}&config=default&split=train&offset={row}&length=1'], capture_output=True, text=True); body, _, st = r.stdout.rpartition('\n'); st = st.split()
        if st and st[0] == '200':
            d = json.loads(body)['rows'][0]['row']
            if d['license'] != 0: raise ValueError('not CC0')
            if subprocess.run(['curl', '-sSf', '-m', '90', '-o', dst + '.part', d['audio'][0]['src']], capture_output=True).returncode == 0: os.replace(dst + '.part', dst); return d
        elif st and st[0] == '429':
            with lock: hold[0] = max(hold[0], time.time() + (int(st[1]) if len(st) > 1 and st[1].isdigit() else 20))
        time.sleep(1 + 2 * t)
    raise RuntimeError('download failed')
def bars(x, bpm):
    """Cuts a loop to whole beats of its stated tempo; None when its length does not agree with it"""
    beat = 60 * SR / bpm; n = len(x); k = round(n / beat); q = np.abs(x).max(1); last = int(np.nonzero(q > q.max() * 10 ** (-45 / 20))[0][-1]) + 1
    if k >= 4 and k % 2 == 0 and abs(n - k * beat) < .06 * beat: m = k
    elif round(last / beat) >= 4 and round(last / beat) % 4 == 0 and abs(last - round(last / beat) * beat) < .35 * beat: m = round(last / beat)   # ends with a tail or a short silence
    elif n >= 16 * beat: m = int(n / beat) // 16 * 16   # a longer take: whole four-bar phrases
    else: return None
    m = min(m, 32 if 32 * beat <= 16.6 * SR else 16); e = round(m * beat); y = np.zeros((e, x.shape[1]), np.float32); y[:min(e, n)] = x[:e]; f = 96; y[-f:] *= np.linspace(1, 0, f)[:, None]; return y
def one(a):
    i, s = a; id = hashlib.sha1(f'freesound:{s["fs"]}'.encode()).hexdigest()[:10]; m = f'{CACHE}/meta/s-{id}.json'; fn = f's/{id[:1]}/{id}.opus'; no = f'{CACHE}/fs/{id}.no'; p = f'{CACHE}/fs/{id}.flac'
    if os.path.exists(no) or os.path.exists(m) and os.path.exists(f'{OUT}/{fn}'): return None
    def reject(w): open(no, 'w').write(w); os.path.exists(p) and os.remove(p); return w
    try:
        if not os.path.exists(p): fetch(s['row'], p)
        x = load(p); pk = float(np.abs(x).max()) if len(x) else 0; loop = s['cat'] == LP
        if is_mono(x): x = x[:, :1]
        if pk < .01: return reject('silent')
        if float((np.abs(x) > pk * .999).mean()) > .02: return reject('clipped')
        if loop:
            x = bars(x, s['bpm'])
            if x is None: return reject('tempo')
        else:
            x = trim(x, -46, -56)
            if len(x) < .02 * SR: return reject('empty')
            if len(x) > s['max'] * SR:
                if s['cat'] in ('תופים', 'בסים'): return reject('long')
                x = fade(x[:int(s['max'] * SR)].copy(), min(1.5, s['max'] * .2))
            else: x = fade(x, .005)
        if loop and float(np.sqrt((x ** 2).mean())) < .004: return reject('faint')
        x = x * (.89 / np.abs(x).max()); size = encode(x, f'{OUT}/{fn}', 80 if loop else 56 if s['cat'] == AM else 64)
        json.dump({'ord': 100000 + i, 'id': id, 'name': s['name'], 'en': s['en'], 'cat': s['cat'], 'sub': s['sub'], 'src': 'freesound', 'dur': round(len(x) / SR, 3), 'size': size, 'loop': int(loop or s['cat'] == AM), 'bpm': s.get('bpm', 0), 'key': s.get('key', -1)}, open(m, 'w'), ensure_ascii=False); os.remove(p)
    except Exception as e: return f'{s["fs"]}: {e!r}'[:160]
if __name__ == '__main__':
    a, n = (int(sys.argv[1]), int(sys.argv[2])) if len(sys.argv) > 2 else (0, 1); os.makedirs(f'{CACHE}/fs', exist_ok=True); os.makedirs(f'{CACHE}/meta', exist_ok=True); T = list(enumerate(json.load(open(LIST))))[a::n]; c = {}; t = time.time()
    with cf.ThreadPoolExecutor(10) as ex:
        for k, r in enumerate(ex.map(one, T)):
            w = (r or 'ok').split(':')[-1][:60]; c[w] = c.get(w, 0) + 1
            if k % 200 == 199: print(k + 1, round(time.time() - t), c, flush=True)
    print('done', len(T), c)
