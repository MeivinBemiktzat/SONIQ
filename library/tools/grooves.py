"""Real drummers' grooves (Groove MIDI Dataset) cut into tempo-independent loops on the SONIQ kit map."""
import csv, struct
from common import *
MAP = {22: 42, 26: 46, 43: 41, 47: 45, 50: 48, 58: 41, 52: 49, 57: 49, 55: 49, 59: 51, 53: 51, 40: 38}
ST = {'rock': 'רוק', 'funk': 'פאנק', 'jazz': "ג'ז", 'hiphop': 'היפ-הופ', 'latin': 'לטיני', 'soul': 'סול', 'afrobeat': 'אפרוביט', 'afrocuban': 'אפרו-קובני', 'pop': 'פופ', 'reggae': 'רגאיי', 'punk': 'מהיר ואנרגטי', 'blues': 'בלוז', 'dance': 'ריקוד', 'country': 'קאנטרי', 'neworleans': 'ניו אורלינס', 'highlife': 'הייליף', 'middleeastern': 'מזרח-תיכוני'}
def midi(b):
    div = struct.unpack('>H', b[12:14])[0]; p = 14; ev = []
    while p < len(b):
        n = struct.unpack('>I', b[p + 4:p + 8])[0]; q = p + 8; end = q + n; t = 0; st = 0
        while q < end:
            d = 0
            while True:
                c = b[q]; q += 1; d = d << 7 | c & 127
                if c < 128: break
            t += d
            if b[q] & 128: st = b[q]; q += 1
            if st in (0xff, 0xf0, 0xf7):
                if st == 0xff: q += 1
                ln = 0
                while True:
                    c = b[q]; q += 1; ln = ln << 7 | c & 127
                    if c < 128: break
                q += ln
            else:
                k = st >> 4; a = b[q]; v = b[q + 1] if k not in (12, 13) else 0; q += 1 if k in (12, 13) else 2
                if k == 9 and v: ev.append((t / div, a, v))
        p = end
    return sorted(ev)
def main():
    d = archive(SOURCES['groove'][5]) + '/groove'; out = []; per = {}; seen = set()
    for r in csv.DictReader(open(d + '/info.csv')):
        g = r['style'].split('/')[0]; num, den = map(int, r['time_signature'].split('-'))
        if g not in ST or r['beat_type'] not in ('beat', 'fill'): continue
        ev = midi(open(f"{d}/{r['midi_filename']}", 'rb').read()); L = num * 4 / den; fill = r['beat_type'] == 'fill'; bars = 1 if fill else 4
        if not ev: continue
        best = None
        for s in range(0 if fill else 4, max(1, int(ev[-1][0] / L) - bars + 1), bars):
            w = [(t - s * L, n, v) for t, n, v in ev if s * L - .06 <= t < (s + bars) * L - .06]; q = len(w) - 3 * len([1 for t, n, v in w if n in (49, 57, 55, 52)])
            if w and (best is None or q > best[0]): best = (q, w)
            if s > 60: break
        if not best or len(best[1]) < (4 if fill else 16): continue
        k = (g, fill); lim = 30 if fill else (60 if g in ('rock', 'funk', 'jazz', 'hiphop', 'latin') else 30)
        if per.get(k, 0) >= lim or (r['session'], r['style'], fill, tuple(best[1][:12])) in seen: continue
        seen.add((r['session'], r['style'], fill, tuple(best[1][:12]))); per[k] = per.get(k, 0) + 1
        ns = [x for t, n, v in best[1] for x in (max(0, round(t * 96)), MAP.get(n, n), v)]
        out.append(dict(id=f"g{r['id'].replace('/', '-')}", name=f"{ST[g]}{' מעבר' if fill else ''} {per[k]}", style=ST[g], bpm=int(r['bpm']), beats=bars * L, num=num, den=den, fill=int(fill), n=ns))
    json.dump(out, open(f'{CACHE}/meta/grooves.json', 'w'), ensure_ascii=False); print(len(out), 'grooves', per)
if __name__ == '__main__': main()
