"""Merge the per-item metadata into index.json and CREDITS.md."""
import glob
from common import *
from instruments import INST, KITS
def main():
    m = lambda p: json.load(open(p)); want = [*INST, *KITS]
    ins = [m(f'{CACHE}/meta/i-{i}.json') for i in want if os.path.exists(f'{CACHE}/meta/i-{i}.json')]
    # loudness match, measured through the engine with app/test/levels.mjs
    lv = m(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'levels.json'))
    for i in ins: i['params']['gain'] = lv.get(i['id'], -3)
    # the more recorded layers, the more the player's touch decides the level; differences between single notes are halved
    for i in ins:
        n = len({z[2] for z in i['zones'] if len(z) < 17 or not z[16]})
        if i['drum'] or n < 3: continue
        i['params']['dyn'] = 92 if n > 3 else 82; b = .5 / .7
        for z in i['zones']:
            if len(z) < 17 or not z[16]: z[6] = round(b * (z[6] / b) ** .5, 4)
    sn = sorted((m(p) for p in glob.glob(f'{CACHE}/meta/s-*.json')), key=lambda s: s['ord']); gr = m(f'{CACHE}/meta/grooves.json')
    used = {x['src'] for x in ins} | {x['src'] for x in sn} | {'groove'}
    src = {k: dict(name=v[0], author=v[1], license=v[2], url=v[3]) for k, v in SOURCES.items() if k in used}
    # tags in the metadata are sometimes cut short: keep only whole words
    for s in sn:
        if s['src'] == 'freesound': w = s['en'].split(); s['en'] = ' '.join(x for x in w if len(x) > 2 and x != 'anal' and not any(y != x and y.startswith(x) for y in w))
    snd = [[s['id'], s['name'], s['en'], s['cat'], s['sub'], s['src'], s['dur'], s['loop'], s['bpm'], s['key']] for s in sn]
    json.dump(dict(v=1, sources=src, instruments=ins, sounds=snd, grooves=gr), open(f'{OUT}/index.json', 'w'), ensure_ascii=False, separators=(',', ':'))
    keep = {x['file'] for x in ins if not x.get('parts')} | {f'i/{x["id"]}/{k}.opus' for x in ins for k in range(len(x.get('parts', [])))} | {f's/{s["id"][:1]}/{s["id"]}.opus' for s in sn}; stray = [f for f in glob.glob(f'{OUT}/[is]/**/*.opus', recursive=True) if os.path.relpath(f, OUT) not in keep]
    lic = lambda l: {'CC0-1.0': '[CC0 1.0](https://creativecommons.org/publicdomain/zero/1.0/)', 'CC-BY-4.0': '[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)', 'CC-BY-3.0': '[CC BY 3.0](https://creativecommons.org/licenses/by/3.0/)', 'Unrestricted': '[שימוש חופשי בלי הגבלה](https://theremin.music.uiowa.edu/MIS.html)'}[l]
    open(f'{OUT}/CREDITS.md', 'w').write('# מקורות ורישיונות של ספריית הצלילים\n\nההקלטות נחתכו, נורמלו, הומרו ל-Opus, ובמידת הצורך נבנו בהן לופים וכיוון עדין.\n\n| מקור | יוצרים | רישיון |\n|---|---|---|\n' + ''.join(f'| [{v["name"]}]({v["url"]}) | {v["author"]} | {lic(v["license"])} |\n' for v in src.values()))
    print(len(ins), 'instruments', len(sn), 'sounds', len(gr), 'grooves; missing', [i for i in want if i not in {x['id'] for x in ins}], 'stray', len(stray), 'MB', round(sum(x['size'] for x in ins) / 1e6), round(sum(x['size'] for x in sn) / 1e6), 'index KB', os.path.getsize(f'{OUT}/index.json') // 1024)
if __name__ == '__main__': main()
