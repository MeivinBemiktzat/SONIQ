"""Shared helpers for building the SONIQ sound library from pinned, freely licensed upstreams."""
import threading, os, re, subprocess, json, hashlib, urllib.parse, concurrent.futures as cf
import numpy as np
SR = 48000
OUT = os.path.abspath(os.path.join(os.path.dirname(__file__), '..'))
CACHE = os.environ.get('SONIQ_CACHE') or os.path.expanduser('~/.cache/soniq-library')
CC0 = 'CC0-1.0'; BY3 = 'CC-BY-3.0'; BY4 = 'CC-BY-4.0'; FREE = 'Unrestricted'
KA = lambda n, title: (title, 'Karoryfer Lecolds', CC0, 'https://github.com/sfzinstruments/karoryfer.' + n, 'git', 'sfzinstruments/karoryfer.' + n)
# id: (title, author, licence, page, kind, location)
SOURCES = {
    'vcsl': ('Versilian Community Sample Library', 'Versilian Studios', CC0, 'https://github.com/sgossner/VCSL', 'git', 'sgossner/VCSL@7f9e4b50cf48d03092cbcb8091c77bc67cd81409'),
    'vsco': ('VSCO 2 Community Edition', 'Versilian Studios', CC0, 'https://github.com/sgossner/VSCO-2-CE', 'git', 'sgossner/VSCO-2-CE@52ceb8232052f43e60090dbdccc6eff7d0252ac2'),
    'virtuosity': ('Virtuosity Drums', 'Versilian Studios, Karoryfer', CC0, 'https://github.com/sfzinstruments/virtuosity_drums', 'git', 'sfzinstruments/virtuosity_drums@9f04cf9a734527edfbb0a4eee1f674e45bbf71bc'),
    'rusty': ('Big Rusty Drums', 'Karoryfer Lecolds', CC0, 'https://github.com/sfzinstruments/karoryfer.big-rusty-drums', 'git', 'sfzinstruments/karoryfer.big-rusty-drums'),
    'swirly': ('Swirly Drums', 'Karoryfer Lecolds', CC0, 'https://github.com/sfzinstruments/karoryfer.swirly-drums', 'git', 'sfzinstruments/karoryfer.swirly-drums'),
    'meat': ('Meatbass', 'Karoryfer Lecolds', CC0, 'https://github.com/sfzinstruments/karoryfer.meatbass', 'git', 'sfzinstruments/karoryfer.meatbass@ac9e859564bda286ab5ec672d00ff1aa2fef2895'),
    'growly': ('Growlybass', 'Karoryfer Lecolds', CC0, 'https://github.com/sfzinstruments/karoryfer.growlybass', 'git', 'sfzinstruments/karoryfer.growlybass@4f483268fc66b5a6d5781d421c0d11b8d08d3fc6'),
    'emily': ('Emilyguitar', 'Karoryfer Lecolds', CC0, 'https://github.com/sfzinstruments/karoryfer.emilyguitar', 'git', 'sfzinstruments/karoryfer.emilyguitar'),
    'dbass': ('Rubner Double Bass', 'D. Smolken', CC0, 'https://github.com/sfzinstruments/dsmolken.double-bass', 'git', 'sfzinstruments/dsmolken.double-bass@c2985eb647109d2a8f30a70071e3e163339d7396'),
    'rhodes': ('jRhodes3d', 'Jeff Learman', 'CC-BY-4.0', 'https://github.com/sfzinstruments/jlearman.jRhodes3d', 'git', 'sfzinstruments/jlearman.jRhodes3d'),
    'tr808': ('TR-808 Sample Set', 'Michael Fischer', CC0, 'https://github.com/tidalcycles/sounds-tr808-fischer', 'git', 'tidalcycles/sounds-tr808-fischer'),
    'sonicpi': ('Sonic Pi Samples', 'Freesound contributors, Uwe Zahn', CC0, 'https://github.com/sonic-pi-net/sonic-pi/tree/dev/etc/samples', 'git', 'sonic-pi-net/sonic-pi'),
    'sfx': ('Free SFX Library', 'Kenney, Stargate, microlag, Fugue State Audio, Karoryfer and others', CC0, 'https://github.com/Robj1925/free-sfx-library', 'git', 'Robj1925/free-sfx-library'),
    'beats': ('Free Drum Samples', 'Boochi44, Michael Fischer', CC0, 'https://github.com/Boochi44/free-drum-samples', 'git', 'Boochi44/free-drum-samples'),
    'ambience': ('Mangarr Sounds', 'Freesound contributors, Kenney', CC0, 'https://github.com/Asion001/mangarr-sounds', 'zip', 'https://github.com/Asion001/mangarr-sounds/releases/latest/download/mangarr-{}.zip'),
    'freepats': ('FreePats', 'FreePats project and contributors', CC0, 'https://freepats.zenvoid.org', 'archive', ''),
    'salamander': ('Salamander Grand Piano V3', 'Alexander Holm', BY3, 'https://github.com/sfzinstruments/SalamanderGrandPiano', 'git', 'sfzinstruments/SalamanderGrandPiano'),
    'derek': ('Piano do Derek', 'Derek Nux', BY4, 'https://github.com/dereknux/piano-do-derek', 'git', 'dereknux/piano-do-derek'),
    'metaopen': ('Meta Open Sound', 'Meta', CC0, 'https://github.com/facebookincubator/Meta-open-sound', 'git', 'facebookincubator/Meta-open-sound'),
    'epianos': ('E-Pianos', 'Greg Sullivan', BY3, 'https://github.com/sfzinstruments/GregSullivan.E-Pianos', 'git', 'sfzinstruments/GregSullivan.E-Pianos'),
    'rhodes3c': ('jRhodes3c', 'Jeff Learman', BY4, 'https://github.com/sfzinstruments/jlearman.jRhodes3c', 'git', 'sfzinstruments/jlearman.jRhodes3c'),
    'shiny': KA('shinyguitar', 'Shinyguitar'), 'gtrs': KA('black-and-green-guitars', 'Black And Green Guitars'), 'basses': KA('black-and-blue-basses', 'Black And Blue Basses'),
    'pasta': KA('pastabass', 'Pastabass'), 'swag': KA('swagbass', 'Swagbass'), 'weresax': KA('weresax', 'Weresax'), 'bearsax': KA('bear-sax', 'Bear Sax'), 'wartuba': KA('war-tuba', 'War Tuba'),
    'unruly': KA('unruly-drums', 'Unruly Drums'), 'frankensnare': KA('frankensnare', 'Frankensnare'),
    'drs': ('DRSKit', 'DrumGizmo team, Jes Eiler', BY4, 'https://github.com/sfzinstruments/DrumGizmo.DRSKit', 'git', 'sfzinstruments/DrumGizmo.DRSKit'),
    'muldjord': ('MuldjordKit', 'DrumGizmo team, Lars Muldjord', BY4, 'https://github.com/sfzinstruments/DrumGizmo.MuldjordKit', 'git', 'sfzinstruments/DrumGizmo.MuldjordKit'),
    'iowa': ('Musical Instrument Samples', 'University of Iowa Electronic Music Studios (Lawrence Fritts)', FREE, 'https://theremin.music.uiowa.edu/MIS.html', 'pages', 'https://theremin.music.uiowa.edu/'),
    'freesound': ('Freesound (הקלטות CC0 בלבד)', 'משתתפי Freesound', CC0, 'https://huggingface.co/datasets/benjamin-paine/freesound-laion-640k', 'rows', ''),
    'groove': ('Groove MIDI Dataset', 'Google Magenta (Gillick et al.)', 'CC-BY-4.0', 'https://magenta.tensorflow.org/datasets/groove', 'zip', 'https://storage.googleapis.com/magentadata/datasets/groove/groove-v1.0.0-midionly.zip'),
}
def sh(*a, **k): return subprocess.run(a, check=True, capture_output=True, **k).stdout
def curl(url, dst):
    if os.path.exists(dst) and os.path.getsize(dst): return dst
    os.makedirs(os.path.dirname(dst), exist_ok=True); tmp = f'{dst}.{os.getpid()}.{threading.get_ident()}.part'
    sh('curl', '-fsSL', '--retry', '4', '--retry-all-errors', '-m', '600', '-o', tmp, url); os.replace(tmp, dst); return dst
_ls = {}
def repo(src):
    """(owner/name, commit, file list) - the tree is read from a blobless clone"""
    if src in _ls: return _ls[src]
    name, _, pin = SOURCES[src][5].partition('@'); d = f'{CACHE}/git/{src}'; meta = f'{CACHE}/git/{src}.json'
    if not os.path.exists(meta):
        os.makedirs(f'{CACHE}/git', exist_ok=True); env = {**os.environ, 'GIT_TERMINAL_PROMPT': '0'}
        if not os.path.exists(d): sh('git', 'clone', '-q', '--depth', '1', '--filter=blob:none', '--no-checkout', f'https://github.com/{name}', d, env=env)
        c = pin or sh('git', '-C', d, 'rev-parse', 'HEAD').decode().strip()
        fs = sh('git', '-C', d, '-c', 'core.quotepath=off', 'ls-tree', '-r', '--name-only', c, env=env).decode().split('\n')
        json.dump([name, c, [f for f in fs if f]], open(meta, 'w'))
    _ls[src] = tuple(json.load(open(meta))); return _ls[src]
_io = {}
def iowa():
    """Sound files linked from the instrument pages of the University of Iowa collection: path -> url"""
    if _io: return _io
    base = SOURCES['iowa'][5]; page = lambda n: open(curl(base + n, f'{CACHE}/iowa/{n.replace("/", "_")}'), errors='replace').read()
    for n in sorted(set(re.findall(r'href="(M[Ii][Ss][^"/]*\.html|MIS-Pitches-2012/[^"]*\.html)"', page('MIS.html')))):
        for u in re.findall(r'href="([^"]*\.aiff?)"', page(n), re.I):
            u = urllib.parse.urljoin(base + n, u.replace(' ', '%20'))
            if '/sound%20files/' in u and '.mono.' not in u: _io[urllib.parse.unquote(u.split('/sound%20files/')[1])] = u
    return _io
def files(src): return list(iowa()) if src == 'iowa' else repo(src)[2]
def get(src, paths):
    if src == 'iowa':
        with cf.ThreadPoolExecutor(6) as ex: return list(ex.map(lambda p: curl(iowa()[p], f'{CACHE}/raw/iowa/{p}'), paths))
    name, c, _ = repo(src); url = lambda p: f'https://raw.githubusercontent.com/{name}/{c}/{urllib.parse.quote(p)}'
    with cf.ThreadPoolExecutor(12) as ex: list(ex.map(lambda p: curl(url(p), f'{CACHE}/raw/{src}/{p}'), dict.fromkeys(paths)))
    return [f'{CACHE}/raw/{src}/{p}' for p in paths]
def archive(url):
    """Download and unpack an archive into its own directory."""
    k = hashlib.sha1(url.encode()).hexdigest()[:10]; d = f'{CACHE}/arc/{k}'
    if not os.path.exists(d + '/.ok'):
        f = curl(url, f'{CACHE}/dl/{k}-{os.path.basename(url)}'); os.makedirs(d, exist_ok=True)
        if '.tar.' in f: sh('tar', 'xf', f, '-C', d, '--no-same-owner')
        else: sh('7z', 'x', '-y', f'-o{d}', f)
        open(d + '/.ok', 'w').close()
    return d
def load(path, mono=False):
    b = subprocess.run(['ffmpeg', '-v', 'error', '-i', path, '-f', 'f32le', '-ar', str(SR), '-ac', '1' if mono else '2', '-'], check=True, capture_output=True).stdout
    x = np.frombuffer(b, np.float32).reshape(-1, 1 if mono else 2).copy(); return np.nan_to_num(x)
def pmap(f, xs, n=4):
    with cf.ThreadPoolExecutor(n) as ex: return list(ex.map(f, xs))
def encode(x, dst, kbps):
    os.makedirs(os.path.dirname(dst), exist_ok=True)
    subprocess.run(['ffmpeg', '-v', 'error', '-y', '-f', 'f32le', '-ar', str(SR), '-ac', str(x.shape[1]), '-i', '-', '-c:a', 'libopus', '-b:a', f'{kbps}k', '-vbr', 'on', '-application', 'audio', '-map_metadata', '-1', '-fflags', '+bitexact', '-flags', '+bitexact', dst], input=np.clip(x, -1, 1).astype(np.float32).tobytes(), check=True, capture_output=True)
    return os.path.getsize(dst)
def is_mono(x): return x.shape[1] == 1 or float(np.abs(x[:, 0] - x[:, 1]).max()) < 1e-3 * float(np.abs(x).max() + 1e-9)
def trim(x, head_db=-50, tail_db=-62, pre=0.002):
    a = np.abs(x).max(1); pk = a.max() + 1e-12; h = np.nonzero(a > pk * 10 ** (head_db / 20))[0]; t = np.nonzero(a > pk * 10 ** (tail_db / 20))[0]
    if not len(h): return x[:16]
    s = max(0, h[0] - int(pre * SR)); x = x[s:t[-1] + 1].copy(); n = min(int(pre * SR), h[0] - s) if h[0] > s else 0
    if n > 1: x[:n] *= np.linspace(0, 1, n)[:, None]
    return x
def fade(x, sec):
    n = min(len(x), int(sec * SR)); x[len(x) - n:] *= (np.cos(np.linspace(0, np.pi, n)) * .5 + .5)[:, None]; return x
def pitch(x):
    """Fundamental in MIDI units by normalised autocorrelation; None if unpitched."""
    m = x.mean(1); a = np.abs(m); s = int(np.argmax(a)) + int(.06 * SR); w = m[s:s + 24000]
    if len(w) < 6000: w = m[max(0, len(m) - 24000):]
    if len(w) < 4000: return None
    w = w - w.mean(); n = len(w); f = np.fft.rfft(w * np.hanning(n), 2 * n); r = np.fft.irfft(np.abs(f) ** 2)[:n]; r /= r[0] + 1e-12
    win = np.hanning(n); q = np.fft.irfft(np.abs(np.fft.rfft(win, 2 * n)) ** 2)[:n]; r = r / np.maximum(q / q[0], .05)
    lo = SR // 4400; hi = min(n // 2, SR // 24); i = lo
    while i < hi and r[i] > 0: i += 1
    if i >= hi: return None
    best = r[i:hi].max()
    if best < .5: return None
    for k in range(max(i, 1), hi - 1):
        if r[k] > best * .9 and r[k] >= r[k - 1] and r[k] >= r[k + 1]:
            d = r[k - 1] - 2 * r[k] + r[k + 1]; p = k + (.5 * (r[k - 1] - r[k + 1]) / d if d else 0); return 69 + 12 * np.log2(SR / p / 440)
NOTE = {'C': 0, 'D': 2, 'E': 4, 'F': 5, 'G': 7, 'A': 9, 'B': 11}
def note(s):
    m = re.fullmatch(r'([A-Ga-g])([#b]?)(-?\d)', s); return NOTE[m[1].upper()] + {'#': 1, 'b': -1, '': 0}[m[2]] + 12 * (int(m[3]) + 1)

def rumble(x, hz):
    """Removes everything below a frequency (stand noise and rumble of the recording room)"""
    n = 1 << int(np.ceil(np.log2(len(x) + SR // 4))); f = np.fft.rfft(x, n, axis=0); q = np.fft.rfftfreq(n, 1 / SR); f *= np.clip((q / hz - .7) / .3, 0, 1)[:, None] ** 2; return np.fft.irfft(f, n, axis=0)[:len(x)].astype(np.float32)
def split_run(x, roots):
    """Cut a recording of consecutive notes into {root: note}. Pauses find the cuts, and the measured pitch names each note."""
    m = x.mean(1); w = 480; e = np.sqrt(np.add.reduceat(m ** 2, np.arange(0, len(m), w)) / w) + 1e-9; db = 20 * np.log10(e / e.max()); best = {}
    for thr in (-34, -40, -28, -46, -52, -24, -20):
        on = db > thr; ed = np.flatnonzero(np.diff(np.r_[0, on.astype(int), 0])).reshape(-1, 2).tolist(); seg = []
        for a, b in ed:
            if seg and a - seg[-1][1] < 14: seg[-1][1] = b
            else: seg.append([a, b])
        seg = [q for q in seg if q[1] - q[0] >= 12]; out = {}; cut = [q[0] for q in seg] + [len(e)]; take = lambda i: x[max(0, cut[i] * w - 960):max(0, cut[i + 1] * w - 960) if i + 1 < len(seg) else len(x)]
        ps = [pitch(take(i)) for i in range(len(seg))]
        if len(seg) == len(roots):
            d = [p - r for p, r in zip(ps, roots) if p is not None]; good = sum(abs(v - 12 * round(v / 12)) < .8 for v in d)
            if good >= .6 * max(1, len(d)): return {r: take(i) for i, r in enumerate(roots)}
        last = -1
        for i, p in enumerate(ps):
            if p is None: continue
            c = [r for r in roots if abs((p - r) - 12 * round((p - r) / 12)) < .5 and r > last and abs(p - r) < 13]
            if c: out[c[0]] = take(i); last = c[0]
        if len(out) > len(best): best = out
    return best
_ir = {}
def room(x, wet):
    """Places a recording made in an anechoic chamber in a small, natural room. Returns stereo."""
    if not _ir:
        r = np.random.default_rng(5); n = int(.7 * SR); t = np.arange(n) / SR; ir = r.standard_normal((n, 2)) * np.exp(-t / .11)[:, None]; k = np.exp(-np.arange(64) / 7.); k /= k.sum(); ir = np.stack([np.convolve(ir[:, c], k)[:n] for c in (0, 1)], 1); ir[:int(.006 * SR)] = 0
        for d, a, c in ((.009, 7, 0), (.013, 7, 1), (.019, 5, 1), (.024, 5, 0), (.031, 4, 0), (.037, 4, 1)): ir[int(d * SR), c] += a * np.abs(ir).max()
        _ir['x'] = ir / np.sqrt((ir ** 2).sum(0))
    x = np.repeat(x, 2, 1) if x.shape[1] == 1 else x; m = x.mean(1); n = 1 << int(np.ceil(np.log2(len(m) + len(_ir['x'])))); f = np.fft.rfft(m, n); L = len(m) + len(_ir['x']); y = np.stack([np.fft.irfft(f * np.fft.rfft(_ir['x'][:, c], n), n)[:L] for c in (0, 1)], 1); y[:len(x)] += x / max(wet, 1e-6)
    return (y * wet).astype(np.float32)
