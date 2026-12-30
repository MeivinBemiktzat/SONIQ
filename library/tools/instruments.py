"""Multisample instruments: selection rules + the zone builder."""
import sys, traceback, shutil
from common import *
FP = 'https://freepats.zenvoid.org/'; GH = 'https://github.com/freepats/'
C = 'Chordophones/'; Z = C + 'Zithers/'; E_ = 'Aerophones/Edge-blown Aerophones/'; F_ = 'Aerophones/Free Aerophones/'; ID = 'Idiophones/'; ST = ID + 'Struck Idiophones/'; PL = ID + 'Plucked Idiophones/'; MB = 'Membranophones/Struck Membranophones/'
def nm(src, rx, **k): return {'src': src, 'rx': rx, **k}
def sfz(src, path, **k): return {'src': src, 'sfz': path, **k}
def fp(url, **k): return {'src': 'freepats', 'arc': url if url.startswith('http') else FP + url, **k}
KEY = dict(step=4, maxlen=5, r=250); SUS = dict(loop=True, step=3, maxlen=4.5, a=8, r=220); SHORT = dict(step=3, maxlen=1.6, r=200, rr=2); PIZZ = dict(step=3, maxlen=2.2, r=500, rr=2); MAL = dict(step=4, maxlen=5, r=900)
# id: (Hebrew name, category, rule)
INST = {
    'steinway': ('פסנתר כנף סטיינוויי', 'פסנתרים וקלידים', nm('vcsl', Z + r'Grand Piano, Steinway B/Sus/', **KEY)),
    'kawai': ('פסנתר כנף קוואי', 'פסנתרים וקלידים', nm('vcsl', Z + r'Grand Piano, Kawai/Sustains/', **KEY)),
    'knight': ('פסנתר ביתי נייט', 'פסנתרים וקלידים', nm('vcsl', Z + r'Upright Piano, Knight/Sustains/', **KEY)),
    'yamaha': ('פסנתר ביתי ימאהה', 'פסנתרים וקלידים', nm('vcsl', Z + r'Upright Piano, Yamaha/Sustains/', **KEY)),
    'oldpiano': ('פסנתר ישן', 'פסנתרים וקלידים', fp(GH + 'old-piano-FB/releases/download/2020-04-01/PianoFB-small-SFZ+FLAC-20200401.7z', **KEY)),
    'rhodes': ('פסנתר חשמלי', 'פסנתרים וקלידים', sfz('rhodes', r'mono.*\.sfz$|\.sfz$', **KEY)),
    'fmpiano': ('פסנתר חשמלי FM', 'פסנתרים וקלידים', nm('vcsl', r'Electrophones/TX81Z/FM Piano/', **{**KEY, 'maxlen': 4, 'oct': 1})),
    'clavi': ('קלאביסינת', 'פסנתרים וקלידים', nm('vcsl', r'Electrophones/TX81Z/Clavisynth/', **{**KEY, 'maxlen': 3, 'oct': 1})),
    'harpsi': ("צ'מבלו פלמי", 'פסנתרים וקלידים', nm('vcsl', Z + r'Harpsichord, Flemish/Sustains/Low', **{**KEY, 'step': 3, 'maxlen': 4})),
    'harpsi2': ("צ'מבלו צרפתי", 'פסנתרים וקלידים', nm('vcsl', Z + r'Harpsichord, French/Sustains/', **{**KEY, 'step': 3, 'maxlen': 4})),
    'pipe': ('עוגב', 'אורגנים ואקורדיון', nm('vcsl', E_ + r'Pipe Organ/Loud/', **{**SUS, 'a': 15, 'r': 350, 'oct': 1})),
    'pipesoft': ('עוגב רך', 'אורגנים ואקורדיון', nm('vcsl', E_ + r'Pipe Organ/Quiet/', **{**SUS, 'a': 20, 'r': 350})),
    'renorgan': ('אורגן רנסנס', 'אורגנים ואקורדיון', nm('vcsl', E_ + r'Renaissance Organ/Full/', **SUS)),
    'drawbar': ('אורגן חשמלי', 'אורגנים ואקורדיון', fp('Organ/DrawbarOrganEmulation/DrawbarOrganEmulation-SFZ-20190712.tar.xz', **{**SUS, 'oct': 0, 'a': 2, 'r': 60})),
    'rockorgan': ('אורגן חשמלי מחוספס', 'אורגנים ואקורדיון', fp('Organ/RockOrganEmulation/RockOrganEmulation-SFZ-20190715.tar.xz', **{**SUS, 'oct': 0, 'a': 2, 'r': 60})),
    'accordion': ('אקורדיון', 'אורגנים ואקורדיון', fp(GH + 'button-accordion-HN/releases/download/2024-03-29/ButtonAccordionHN-SFZ+FLAC-20240329.7z', **{**SUS, 'a': 5, 'r': 90})),
    'harmonica': ('מפוחית', 'אורגנים ואקורדיון', nm('vcsl', F_ + r'Harmonica-Hohner-Super64/Sustains/Normal', **{**SUS, 'r': 100})),
    'harmonicavib': ('מפוחית עם ויברטו', 'אורגנים ואקורדיון', nm('vcsl', F_ + r'Harmonica-Hohner-Super64/Sustains/Vib', **{**SUS, 'r': 100, 'xf': .5})),
    'violins': ('כינורות (קבוצה)', 'כלי קשת', nm('vsco', r'Strings/Violin Section/susVib/', **{**SUS, 'a': 40, 'r': 350, 'xf': .5})),
    'violas': ('ויולות (קבוצה)', 'כלי קשת', nm('vsco', r'Strings/Viola Section/susvib/', **{**SUS, 'a': 40, 'r': 350, 'xf': .5})),
    'celli': ("צ'לי (קבוצה)", 'כלי קשת', nm('vsco', r'Strings/Cello Section/susvib/', **{**SUS, 'a': 40, 'r': 350, 'xf': .5, 'vels': 2})),
    'violin': ('כינור סולו', 'כלי קשת', nm('vsco', r'Strings/Solo Violin/Arco Vib/', **{**SUS, 'a': 25, 'r': 250, 'xf': .4})),
    'contrabass': ('קונטרבס בקשת', 'כלי קשת', nm('vsco', r'Strings/Solo Contrabass/SusVib/', **{**SUS, 'a': 30, 'r': 300, 'xf': .4, 'vels': 2})),
    'violinspic': ('כינורות ספיקטו', 'כלי קשת', nm('vsco', r'Strings/Violin Section/Spic/', **SHORT)),
    'violaspic': ('ויולות ספיקטו', 'כלי קשת', nm('vsco', r'Strings/Viola Section/spic/', **SHORT)),
    'cellospic': ("צ'לי ספיקטו", 'כלי קשת', nm('vsco', r'Strings/Cello Section/spic/', **SHORT)),
    'violinpizz': ('כינורות פיציקטו', 'כלי קשת', nm('vsco', r'Strings/Violin Section/Pizz/', **PIZZ)),
    'cellopizz': ("צ'לי פיציקטו", 'כלי קשת', nm('vsco', r'Strings/Cello Section/pizzT/', **PIZZ)),
    'violintrem': ('כינורות טרמולו', 'כלי קשת', nm('vsco', r'Strings/Violin Section/Trem/', **{**SUS, 'a': 40, 'r': 300, 'xf': .4})),
    'cellotrem': ("צ'לי טרמולו", 'כלי קשת', nm('vsco', r'Strings/Cello Section/trem/', **{**SUS, 'a': 40, 'r': 300, 'xf': .4})),
    'trumpet': ('חצוצרה', 'כלי נשיפה', nm('vsco', r'Brass/Trumpet/sus/', **SUS)),
    'trumpetst': ('חצוצרה סטקטו', 'כלי נשיפה', nm('vsco', r'Brass/Trumpet/stac/', **SHORT)),
    'trumpetmute': ('חצוצרה עם עמעם', 'כלי נשיפה', nm('vsco', r'Brass/Trumpet/harmonM-sus/', **SUS)),
    'horn': ('קרן יער', 'כלי נשיפה', nm('vsco', r'Brass/F Horn/sus/', **{**SUS, 'a': 20, 'vels': 2})),
    'hornst': ('קרן יער סטקטו', 'כלי נשיפה', nm('vsco', r'Brass/F Horn/stac/', **SHORT)),
    'trombone': ('טרומבון', 'כלי נשיפה', nm('vsco', r'Brass/Tenor Trombone/sus/', **{**SUS, 'vels': 2})),
    'trombonest': ('טרומבון סטקטו', 'כלי נשיפה', nm('vsco', r'Brass/Tenor Trombone/stac/', **SHORT)),
    'tuba': ('טובה', 'כלי נשיפה', nm('vsco', r'Brass/Tuba/sus/', **{**SUS, 'vels': 2})),
    'flute': ('חליל צד', 'כלי נשיפה', nm('vsco', r'Woodwinds/Flute/susvib/', **{**SUS, 'a': 20, 'xf': .4})),
    'flutest': ('חליל צד סטקטו', 'כלי נשיפה', nm('vsco', r'Woodwinds/Flute/stac/', **SHORT)),
    'oboe': ('אבוב', 'כלי נשיפה', nm('vsco', r'Woodwinds/Oboe/Vib/', **{**SUS, 'a': 15, 'xf': .4, 'vels': 2})),
    'clarinet': ('קלרינט', 'כלי נשיפה', nm('vsco', r'Woodwinds/Clarinet/susLong/', **{**SUS, 'a': 15, 'vels': 2})),
    'clarinetst': ('קלרינט סטקטו', 'כלי נשיפה', nm('vsco', r'Woodwinds/Clarinet/stac/', **SHORT)),
    'bassoon': ('בסון', 'כלי נשיפה', nm('vsco', r'Woodwinds/Bassoon/sus/', **{**SUS, 'a': 15})),
    'tenorsax': ('סקסופון טנור', 'כלי נשיפה', nm('vcsl', r'Aerophones/Reed Aerophones/Tenor Saxophone/Non-Vibrato/', **{**SUS, 'a': 5, 'r': 120, 'vels': 2})),
    'sopsax': ('סקסופון סופרן', 'כלי נשיפה', nm('vcsl', r'Aerophones/Reed Aerophones/Saxello/Non-Vibrato/', **{**SUS, 'a': 5, 'r': 120, 'vels': 2})),
    'recorder': ('חלילית אלט', 'כלי נשיפה', nm('vcsl', E_ + r'Baroque Alto Recorder/SusVib/', **{**SUS, 'xf': .4})),
    'recordertenor': ('חלילית טנור', 'כלי נשיפה', nm('vcsl', E_ + r'Baroque Tenor Recorder/SusVib/', **{**SUS, 'xf': .4})),
    'ocarina': ('אוקרינה', 'כלי נשיפה', nm('vcsl', E_ + r'Ocarina, Typical/Sustains/SusVib/', **{**SUS, 'xf': .4})),
    'nylon': ('גיטרה קלאסית', 'גיטרות ופריטה', fp('Guitar/SpanishClassicalGuitar/SpanishClassicalGuitar-SFZ+FLAC-20190618.7z', step=3, maxlen=5, r=250)),
    'ukulele': ('יוקולילי', 'גיטרות ופריטה', fp(GH + 'ukulele1/releases/download/2026-08-11/Ukulele-SFZ+FLAC-20260811.7z', step=3, maxlen=3, r=250)),
    'eguitar': ('גיטרה חשמלית נקייה', 'גיטרות ופריטה', fp(GH + 'electric-guitar-FSBS-clean/releases/download/2026-08-07/EGuitarFSBS-clean-bridge-small-SFZ+FLAC-20260807.7z', step=3, maxlen=5, r=180)),
    'jazzguitar': ("גיטרה חשמלית חמה", 'גיטרות ופריטה', fp(GH + 'electric-guitar-FSBS-jazz/releases/download/2026-08-07/EGuitarFSBS-jazz-bridge-small-SFZ+FLAC-20260807.7z', step=3, maxlen=5, r=180)),
    'emily': ('גיטרה חשמלית אופיינית', 'גיטרות ופריטה', sfz('emily', r'emily_clean\.sfz$', step=3, maxlen=5, r=180, vels=2, rr=1)),
    'distguitar': ('גיטרה עם דיסטורשן', 'גיטרות ופריטה', fp(GH + 'electric-guitar-FSBS-dist1/releases/download/2022-09-11/EGuitarFSBS-dist1-SFZ+FLAC-20220911.7z', step=3, maxlen=5, r=140, vels=1)),
    'distguitar2': ('גיטרה מלוכלכת כבדה', 'גיטרות ופריטה', fp(GH + 'electric-guitar-FSBS-dist2/releases/download/2022-09-11/EGuitarFSBS-dist2-SFZ+FLAC-20220911.7z', step=3, maxlen=5, r=140, vels=1)),
    'harp': ('נבל', 'גיטרות ופריטה', nm('vcsl', C + r'Composite Chordophones/Concert Harp/', step=4, maxlen=5, r=1500)),
    'folkharp': ('נבל עממי', 'גיטרות ופריטה', nm('vcsl', C + r'Composite Chordophones/Folk Harp/', step=4, maxlen=4, r=1200, vels=2)),
    'strumstick': ('סטראמסטיק', 'גיטרות ופריטה', nm('vcsl', C + r'Composite Chordophones/Strumstick/Finger/', step=3, maxlen=4, r=250, vels=2)),
    'dantranh': ('ציתר מזרחי', 'גיטרות ופריטה', nm('vcsl', Z + r'Dan Tranh/Normal/', step=3, maxlen=4, r=700, vels=2)),
    'psaltery': ('פסלתרין', 'גיטרות ופריטה', nm('vcsl', Z + r'Psaltery, Bowed and Plucked/Pluck/', step=3, maxlen=4, r=900)),
    'fingerbass': ('בס חשמלי באצבעות', 'בסים', fp(GH + 'electric-bass-YR/releases/download/2019-09-30/FingerBassYR-SFZ+FLAC-20190930.7z', step=3, maxlen=5, r=110)),
    'pickbass': ('בס חשמלי במפרט', 'בסים', fp(GH + 'electric-bass-YR/releases/download/2019-09-30/PickedBassYR-SFZ+FLAC-20190930.7z', step=3, maxlen=5, r=110)),
    'growlybass': ('בס נוהם', 'בסים', sfz('growly', r'growlybass_clean\.sfz$', step=3, maxlen=4, r=110, vels=2, rr=2)),
    'uprightbass': ('קונטרבס בפריטה', 'בסים', sfz('dbass', r'arc.*xx|_pizz\.sfz$', step=3, maxlen=3.5, r=140, vels=2, rr=2)),
    'orchpizz': ('קונטרבס תזמורתי פיציקטו', 'בסים', nm('vsco', r'Strings/Solo Contrabass/Pizz/', **PIZZ)),
    'synthbass': ('בס סינתטי דגום', 'בסים', fp(GH + 'synth-bass-1/releases/download/2019-07-23/SynthBass1-SFZ+FLAC-20190723.7z', step=4, maxlen=4, r=90)),
    'latelybass': ('בס FM קצבי', 'בסים', fp(GH + 'lately-bass/releases/download/2024-04-09/LatelyBass-SFZ+FLAC-20240409.7z', oct=0, step=4, maxlen=4, r=90)),
    'vibes': ('ויברפון', 'פעמונים ומקלות', nm('vcsl', ST + r'Vibraphone/Soft Mallets/', **MAL)),
    'vibeshard': ('ויברפון מקלות קשים', 'פעמונים ומקלות', nm('vcsl', ST + r'Vibraphone/Hard Mallets/', **MAL)),
    'marimba': ('מרימבה', 'פעמונים ומקלות', nm('vcsl', ST + r'Marimba/', **{**MAL, 'maxlen': 2.5})),
    'xylophone': ('קסילופון', 'פעמונים ומקלות', nm('vcsl', ST + r'Xylophone/Medium Mallets/', **{**MAL, 'maxlen': 2})),
    'balafon': ('בלפון', 'פעמונים ומקלות', nm('vcsl', ST + r'Balafon/Traditional Mallet/', **{**MAL, 'maxlen': 2})),
    'glock': ('פעמונית (גלוקנשפיל)', 'פעמונים ומקלות', nm('vcsl', ST + r'Glockenspiel/', **MAL)),
    'tubular': ('פעמוני צינור', 'פעמונים ומקלות', nm('vcsl', ST + r'Tubular Bells 1/', **{**MAL, 'maxlen': 7, 'r': 2500})),
    'chimes': ("צ'יימס יד", 'פעמונים ומקלות', nm('vcsl', ST + r'Hand Chimes/', **MAL)),
    'kalimba': ('קלימבה', 'פעמונים ומקלות', nm('vcsl', PL + r'Kalimba, Kenya/', step=2, maxlen=3, r=900)),
    'kalimba2': ('קלימבה עמוקה', 'פעמונים ומקלות', nm('vcsl', PL + r'Kalimba, Tanzania/', step=2, maxlen=3, r=900, rr=2)),
    'hang': ('הנג דראם', 'פעמונים ומקלות', fp(GH + 'hang-D-minor/releases/download/2022-03-30/Hang-D-minor-SFZ+FLAC-20220330.7z', step=1, maxlen=4, r=1200, vels=2)),
    'wineglass': ('כוסות יין', 'פעמונים ומקלות', nm('vcsl', ID + r'Friction Idiophones/Wine Glasses/Sustains/Slow', **{**SUS, 'a': 80, 'r': 900})),
    'newage': ('פאד חלומי', 'פאדים וסינתים', fp(GH + 'new-age/releases/download/2019-07-30/NewAge-SFZ+FLAC-20190730.7z', **{**SUS, 'step': 5, 'maxlen': 7, 'r': 900, 'xf': .5})),
    'sweeppad': ('פאד סוויפ', 'פאדים וסינתים', fp(GH + 'sweep-pad/releases/download/2019-08-13/SweepPad-SFZ+FLAC-20190813.7z', **{**SUS, 'step': 5, 'maxlen': 8, 'r': 900, 'xf': .5})),
    'bowedpad': ('פאד קשת', 'פאדים וסינתים', fp(GH + 'synth-pad-bowed/releases/download/2019-07-19/SynthPadBowed-SFZ+FLAC-20190719.7z', **{**SUS, 'step': 5, 'maxlen': 7, 'r': 900, 'xf': .5})),
    'synthstr': ('מיתרים סינתטיים דגומים', 'פאדים וסינתים', fp(GH + 'synth-strings-1/releases/download/2020-05-28/SynthStrings1-SFZ+FLAC-20200528.7z', **{**SUS, 'step': 5, 'maxlen': 5, 'a': 60, 'r': 500, 'xf': .5})),
    'synthbrass': ('נשיפה סינתטית דגומה', 'פאדים וסינתים', fp(GH + 'synth-brass-1/releases/download/2021-04-26/SynthBrass1-SFZ+FLAC-20210426.7z', **{**SUS, 'step': 5, 'maxlen': 5, 'xf': .4})),
    'crystal': ('קריסטל', 'פאדים וסינתים', fp(GH + 'synth-crystal/releases/download/2019-08-12/SynthCrystal-SFZ+FLAC-20190812.7z', step=5, maxlen=6, r=1200)),
    'soundtrack': ('פאד קולנועי', 'פאדים וסינתים', fp(GH + 'synth-soundtrack/releases/download/20200521/SynthSoundtrack-SFZ+FLAC-20200521.7z', **{**SUS, 'oct': 0, 'step': 5, 'maxlen': 7, 'r': 900, 'xf': .5})),
    'squarelead': ('ליד ריבועי', 'פאדים וסינתים', fp(GH + 'synth-square/releases/download/2020-05-12/SynthSquare-SFZ+FLAC-20200512.7z', **{**SUS, 'step': 5, 'maxlen': 3})),
    'calliope': ('ליד קליופה', 'פאדים וסינתים', fp(GH + 'synth-calliope/releases/download/2020-05-12/SynthCalliope-SFZ+FLAC-20200512.7z', **{**SUS, 'step': 5, 'maxlen': 3})),
}
# Drum kits: GM key -> (pattern, choke group). `{m}` in a pattern is a microphone, mixed with the given gains.
def vd(d, a, **k): return (rf'Samples/{{m}}/{d}/{{m}}_{a}_vl', k)
def rs(d, a): return (rf'Samples/{d}/{{m}}/{a}_vl', {})
SW = lambda d, a, s='': (rf'Samples/{d}/{a}_vl\d+_rr\d{s}\.wav', {})
O8 = lambda d: (rf'{d}/', {})
SPI = lambda *n: (r'etc/samples/(' + '|'.join(n) + r')\.flac', {})
FS = lambda k, *n: (rf'fugue-state-audio/drums/\w+/{k}-(' + '|'.join(n) + r')\.wav', {})
BT = lambda k, d, f: (rf'drum-samples/{k}[^/]*/{d}/({f})\.wav', {})
def fugue(k): return {36: FS(k, 'kick'), 35: FS(k, 'kick', 'sub-a'), 38: FS(k, 'snare'), 39: FS(k, 'clap', 'snare'), 37: FS(k, 'rimshot', 'claves', 'zap', '8bit'), 42: FS(k, 'hatclsd'), 44: FS(k, 'hatclsd'), 46: FS(k, 'hatopen'), 49: FS(k, 'crash', 'cymbal', 'hatopen'), 51: FS(k, 'ride', 'cymbal', 'hatopen'), 41: FS(k, 'lotom'), 45: FS(k, 'midtom'), 48: FS(k, 'hitom'), 56: FS(k, 'cowbell', 'fmperc', 'zap', '8bit'), 70: FS(k, 'maracas', 'hatclsd')}
def beatkit(k): return {36: BT(k, 'kicks', '.*01'), 35: BT(k, 'kicks', '.*02'), 34: BT(k, '808s', '808-.*'), 38: BT(k, 'snares', '.*01'), 40: BT(k, 'snares', '.*02'), 39: BT(k, 'claps', '.*clap-01'), 42: BT(k, 'hi-hats', '.*01'), 44: BT(k, 'hi-hats', '.*'), 46: BT(k, 'open-hats', '.*01'), 37: BT(k, 'percs', 'perc-(rimshot|maraca)|lt25'), 49: BT(k, 'fx', 'fx-cymbal'), 51: BT(k, 'open-hats', '.*'), 41: BT(k, 'percs', 'perc-low-tom'), 45: BT(k, 'percs', 'lt.*|perc-low-tom'), 48: BT(k, 'percs', 'perc-(high-tom|low-tom)'), 56: BT(k, 'percs', 'perc-(cowbell|high-tom)'), 70: BT(k, 'percs', 'perc-(maraca|rimshot)|lt25')}
KITS = {
    'studio': ('ערכת אולפן אקוסטית', 'virtuosity', dict(mics={'oh': 1, 'kickmic': .55, 'snaremic': .55, 'room': .35}, vels=5, rr=3), {36: vd('kick', '(kick_)?snon'), 38: vd('snare', 'snare_center'), 40: vd('snare', 'snare_rimshot'), 37: vd('snare', 'snare_crossstick'), 42: vd('hh', 'hh_closed'), 44: vd('hh', 'hh_pedal'), 46: vd('hh', 'hh_open'), 49: vd('crash', 'crash_crash'), 57: vd('crash', 'crash_sizzle'), 51: vd('ride', 'ride_ride'), 53: vd('ride', 'ride_bell'), 41: vd('ltom', 'ltom_center'), 45: vd('ltom', 'ltom_offcenter'), 48: vd('htom', 'htom_center'), 50: vd('htom', 'htom_offcenter')}),
    'vintage': ('ערכה וינטג׳ חמה', 'virtuosity', dict(mics={'lofi': 1}, vels=4, rr=2), {36: vd('kick', '(kick_)?snon'), 38: vd('snare', 'snare_center'), 40: vd('snare', 'snare_rimshot'), 37: vd('snare', 'snare_crossstick'), 42: vd('hh', 'hh_closed'), 44: vd('hh', 'hh_pedal'), 46: vd('hh', 'hh_open'), 49: vd('crash', 'crash_crash'), 51: vd('ride', 'ride_ride'), 53: vd('ride', 'ride_bell'), 41: vd('ltom', 'ltom_center'), 48: vd('htom', 'htom_center')}),
    'rock': ('ערכת רוק גדולה', 'rusty', dict(mics={'oh': 1, 'kick': .8, 'sn': .5, 'top': .6, 'cl': .25}, vels=5, rr=2), {36: rs('kick_24/kick', 'k'), 38: rs('snare_14/center', 'sn_center'), 40: rs('snare_14/rimshot', 'sn_rims'), 37: rs('snare_14/sidestick', 'sn_ss'), 42: rs('hihat_14/tc', 'ht_tc'), 44: rs('hihat_14/perc', 'ht_perc'), 46: rs('hihat_14/open', 'ht_open'), 49: rs('crash_17/cr', 'cr'), 57: rs('crash_sizzle_17/rd', 'crs_rd'), 52: rs('china_18/cn', 'cn'), 51: rs('ride_22/rd', 'rd'), 53: rs('ride_22/bl', 'rd_bl'), 41: rs('tom_18/center', 't18'), 43: rs('tom_22/center', 't22'), 45: rs('tom_15/center', 't15'), 48: rs('tom_14/center', 't14')}),
    'brushes': ('ערכת מברשות', 'rusty', dict(mics={'oh': 1, 'kick': .6, 'top': .7, 'sn': .5, 'cl': .3}, vels=4, rr=2), {36: rs('kick_24/kick', 'k'), 38: rs('snare_14/brush', 'sn_b'), 37: rs('snare_14/sidestick', 'sn_ss'), 42: rs('hihat_14/cl_brush', 'ht_cl_b'), 44: rs('hihat_14/perc', 'ht_perc'), 46: rs('hihat_14/ho_brush', 'ht_ho_b'), 49: rs('crash_17/brush', 'cr_b'), 51: rs('ride_22/brush', 'rd_b'), 41: rs('tom_18/brush', 't18_b'), 45: rs('tom_15/brush', 't15_b'), 48: rs('tom_14/brush', 't14_b')}),
    'indie': ('ערכה יבשה הדוקה', 'swirly', dict(vels=5, rr=2), {36: (r'Samples/marching_kick/marching_kick_vl\d+_rr\d_beater\.wav', {}), 38: (r'Samples/snare_main/snare_hit_vl\d+_rr\d_top\.wav', {}), 40: (r'Samples/snare_edge/snare_edge_vl\d+_rr\d_top\.wav', {}), 42: SW('hat_closed', 'hh_closed'), 44: SW('hat_foot', 'hh_foot'), 46: SW('hat_open', 'hh_open'), 49: SW('crash', 'crash'), 55: SW('splash', 'splash'), 52: SW('china', 'china'), 51: SW('ride', 'ride'), 41: SW('tom_floor', 'tom_floor'), 45: SW('tom_mlow', 'tom_mlow'), 48: SW('tom_mhi', 'tom_mhi'), 50: SW('tom_vhi', 'tom_vhi'), 56: SW('cowbell', 'cowbell'), 60: SW('hbongo', 'hbongo'), 61: SW('lbongo', 'lbongo'), 64: SW('djembe', 'djembe'), 63: SW('darbouka', 'darbouka')}),
    'k808': ('מכונת תופים 808', 'tr808', dict(vels=1, rr=1), {36: (r'bd8/BD5075', {}), 35: (r'bd8/BD0025', {}), 38: (r'sd8/SD5050', {}), 40: (r'sd8/SD7575', {}), 37: O8('rs8'), 39: O8('cp8'), 42: O8('ch8'), 44: O8('ch8'), 46: (r'oh8/OH50', {}), 49: (r'cy8/CY5075', {}), 51: (r'cy8/CY7510', {}), 41: (r'lt8/LT50', {}), 45: (r'mt8/MT50', {}), 48: (r'ht8/HT50', {}), 56: O8('cb8'), 70: O8('ma8'), 75: O8('cl8'), 62: (r'hc8/HC50', {}), 63: (r'mc8/MC50', {}), 64: (r'lc8/LC50', {})}),
    'electro': ('אלקטרו אולפני', 'sonicpi', dict(vels=1, rr=1), {36: SPI('bd_haus'), 35: SPI('bd_fat'), 38: SPI('sn_dolf'), 40: SPI('elec_hi_snare'), 37: SPI('perc_snap2'), 39: SPI('perc_snap'), 42: SPI('hat_zild'), 44: SPI('hat_tap'), 46: SPI('elec_cymbal'), 49: SPI('drum_splash_hard'), 51: SPI('ride_via'), 41: SPI('drum_tom_lo_hard'), 45: SPI('drum_tom_mid_hard'), 48: SPI('drum_tom_hi_hard'), 56: SPI('drum_cowbell'), 70: SPI('hat_noiz'), 54: SPI('elec_triangle')}),
    'tekkit': ('אלקטרוני מודרני', 'sonicpi', dict(vels=1, rr=1), {36: SPI('bd_tek'), 35: SPI('bd_boom'), 38: SPI('sn_zome'), 40: SPI('sn_generic'), 37: SPI('elec_wood'), 39: SPI('elec_filt_snare'), 42: SPI('hat_gem'), 44: SPI('hat_snap'), 46: SPI('hat_star'), 49: SPI('hat_metal'), 51: SPI('ride_tri'), 41: SPI('elec_fuzz_tom'), 45: SPI('drum_tom_mid_soft'), 48: SPI('drum_tom_hi_soft'), 56: SPI('elec_bong'), 70: SPI('elec_tick'), 54: SPI('elec_chime')}),
    'x0x': ('מכונת קצב אנלוגית', 'sfx', dict(vels=1, rr=1), fugue('x0xproc1')), 'x0x2': ('מכונת קצב מעובדת', 'sfx', dict(vels=1, rr=1), fugue('x0xproc2')), 'dist': ('ערכה מלוכלכת', 'sfx', dict(vels=1, rr=1), fugue('distkit')), 'synthkit': ('ערכה סינתטית', 'sfx', dict(vels=1, rr=1), fugue('synthkit')), 'sdb': ('אלקטרוני רטרו', 'sfx', dict(vels=1, rr=1), fugue('sdbkit')),
    'trap': ('ביטים כבדים', 'beats', dict(vels=1, rr=1), beatkit('01')), 'bounce': ('ביטים קופצניים', 'beats', dict(vels=1, rr=1), beatkit('02')), 'dusty': ('לו-פיי ויניל', 'beats', dict(vels=1, rr=1), beatkit('03')),
    'orchperc': ('הקשה תזמורתית', 'vcsl', dict(vels=4, rr=2), {36: (MB + r'Bass Drum 1/', {}), 38: (MB + r'Snare Drum, Modern 1/Snare2_HitSN', {}), 40: (MB + r'Snare Drum, Modern 2/Snare3M_HitSN', {}), 37: (MB + r'Snare Drum, Modern 3/Snare4_rimshot', {}), 39: (ST + r'Claps/Clap_', {}), 42: (ST + r'Hi-Hat Cymbal/HiHat_HitC', {}), 44: (ST + r'Hi-Hat Cymbal/HiHat_Close', {}), 46: (ST + r'Hi-Hat Cymbal/HiHat_HitO', {}), 49: (ST + r'Suspended Cymbal 1/susCymb1_hit', {}), 57: (ST + r'Clash Cymbals 1/cymbal_crash1_f', {}), 51: (ST + r'Suspended Cymbal 2/susCymb2_hit', {}), 52: (ST + r'Gong 1/gong_(2_)?f+\.', {}), 41: (MB + r'Tom 2/Stick/TomL_HitS', {}), 45: (MB + r'Tom 2/Mallet/TomL_HitM', {}), 48: (MB + r'Tom 1/Stick/TomH_HitS', {}), 54: (ST + r'Tambourine 1/Tamb1_Hit', {}), 56: (ST + r'Cowbells/Cowbell1_Hit', {}), 81: (ST + r'Triangles/Triangle1_Hit', {}), 75: (ST + r'Claves/Claves1', {}), 76: (ST + r'Woodblock/wood_click_', {}), 58: (ST + r'Vibraslap/', {}), 43: (MB + r'Timpani 1/Hit/Timpani1', {}), 47: (MB + r'Timpani 1/Hit/Timpani3', {}), 50: (MB + r'Timpani 1/Hit/Timpani5', {})}),
    'world': ('כלי הקשה מהעולם', 'vcsl', dict(vels=4, rr=2), {36: (ST + r'Cajon/Cajon_hit1', {}), 38: (ST + r'Cajon/Cajon_hit3', {}), 40: (ST + r'Cajon/Cajon_hit2', {}), 37: (MB + r'Darbuka/Darbuka_3', {}), 39: (ST + r'Claps/Clap_', {}), 42: (ST + r'Shaker, Small/.*ShakerHighFaster_Down', {}), 44: (ST + r'Shaker, Small/.*ShakerHighFaster_Up', {}), 46: (ST + r'Cabasa/Cabasa1_Hit', {}), 49: (ST + r'Bell Tree/Stroke', {}), 51: (ST + r'Agogo Bells/Agogo_High', {}), 53: (ST + r'Agogo Bells/Agogo_Low', {}), 41: (MB + r'Darbuka/Darbuka_1', {}), 45: (MB + r'Darbuka/Darbuka_2', {}), 48: (MB + r'Darbuka/Darbuka_4', {}), 50: (MB + r'Darbuka/Darbuka_5', {}), 54: (ST + r'Tambourine 2/Tamb2_Hit', {}), 56: (ST + r'Cowbells/Cowbell2', {}), 60: (MB + r'Bongos/BongoH_Hit1', {}), 61: (MB + r'Bongos/BongoL_Hit1', {}), 62: (MB + r'Conga/Quinto_Hit', {}), 63: (MB + r'Conga/Conga_Hit', {}), 64: (MB + r'Conga/Tumba_Hit', {}), 65: (MB + r'Frame Drum/HDrumS_Hit', {}), 66: (MB + r'Frame Drum/HDrumL', {}), 70: (ST + r'Shaker, Large/', {}), 73: (ST + r'Guiro/Guiro_Hit', {}), 74: (ST + r'Guiro/Guiro_Slow', {}), 75: (ST + r'Claves/Claves2', {}), 76: (ST + r'Woodblock/wood_click2', {})}),
}
DYN = {'ppp': 0, 'pp': 1, 'quiet': 1, 'p': 2, 'soft': 2, 'normal': 4, 'mp': 3, 'medium': 4, 'mf': 4, 'f': 5, 'loud': 6, 'ff': 6, 'fff': 7}
from detailed import MORE, MORE_KITS
INST.update(MORE); KITS.update(MORE_KITS)
def cut(i, n): return round(127 * (i / n) ** .8)
def by_rx(rule, key='rx'):
    """Files chosen by a pattern with named groups: n = note name, m = MIDI number, k = key counted from the lowest A, n2 = last note of a run, v = dynamic, r = take, s = string"""
    q = re.compile(rule[key]); out = []
    for f in files(rule['src']):
        m = q.search(f)
        if not m: continue
        g = m.groupdict(); nt = lambda t: note(re.sub(r'(?<=[A-Ga-g])s(?=-?\d)', '#', t)); root = int(g['m']) if g.get('m') else int(g['k']) + 20 if g.get('k') else nt(g['n']); v = g.get('v') or g.get('w') or '0'; r = g.get('r') or '0'; s = g.get('s')
        hi = nt(g['n2']) if g.get('n2') else root; hi += 12 if hi < root else 0   # one name in the source gives the wrong octave
        out.append(dict(file=f, root=root, hi=hi, vel=int(v) if v.isdigit() else DYN[v.lower()], rr=int(r), tune=0.0, fret=root - rule['open'][s] if s in rule.get('open', {}) else None, s=s))
    return rule['src'], out
def tags(name):
    """(velocity rank, round robin) from a file name"""
    t = re.split(r'[_\s.\-]', re.sub(r'\.\w+$', '', name)); v = r = None
    for x in t:
        m = re.fullmatch(r'(?:vl|v|dyn)(\d+)', x, re.I);  n = re.fullmatch(r'(?:rr|r)(\d+)', x, re.I); d = re.fullmatch(r'(ppp|pp|p|mp|mf|f|ff|fff|loud|soft|medium|quiet)(\d*)', x)
        if m: v = int(m[1])
        elif n: r = int(n[1])
        elif d and v is None: v = DYN[d[1]]; r = int(d[2]) if d[2] else r
    if r is None and re.fullmatch(r'0*\d{1,2}', t[-1]): r = int(t[-1])
    return v or 0, r or 0
def by_name(rule):
    src = rule['src']; fs = [f for f in files(src) if re.match(rule['rx'], f) and f.lower().endswith('.wav') and '/FX' not in f and 'Pedal' not in f.split('/')[-1]]; out = []
    for f in fs:
        m = [x for x in re.split(r'[_\s.]', f.split('/')[-1]) if re.fullmatch(r'[A-Ga-g]#?-?\d', x)]
        if m: v, r = tags(f.split('/')[-1]); out.append(dict(file=f, root=note(m[0]), vel=v, rr=r, tune=0.0))
    ps = dict(zip([o['file'] for o in out], [None] * len(out))); return src, out
def parse_sfz(read, path):
    """Regions of an SFZ file as flat dictionaries (release and controller-switched layers are skipped)."""
    defs = {}
    def expand(p, depth=0):
        s = re.sub(r'//[^\n]*', '', read(p)); o = []
        for ln in s.splitlines():
            m = re.match(r'\s*#define\s+(\$\w+)\s+(\S+)', ln); i = re.match(r'\s*#include\s+"([^"]+)"', ln)
            for k in sorted(defs, key=len, reverse=True): ln = ln.replace(k, defs[k]) if not m else ln
            if m: defs[m[1]] = m[2]
            elif i and depth < 6: o.append(expand(os.path.join(os.path.dirname(path), i[1].replace('\\', '/')), depth + 1))
            else: o.append(ln)
        return '\n'.join(o)
    s = expand(path); cur = {k: {} for k in ('control', 'global', 'master', 'group', 'region')}; out = []; order = ['global', 'master', 'group', 'region']
    def flush():
        if cur['region']: out.append({k: v for h in order for k, v in cur[h].items()} | {'_path': cur['control'].get('default_path', '')}); cur['region'] = {}
    for h, body in re.findall(r'<(\w+)>([^<]*)', s):
        if h not in cur: flush(); continue
        kv = {k: v.strip() for k, v in re.findall(r'(\w+)=(.*?)(?=\s+\w+=|\s*$)', body, re.M)}; flush()
        if h == 'control': cur['control'].update(kv)
        elif h == 'region': cur['region'] = kv or {'_': '1'}
        else:
            for k in order[order.index(h):]: cur[k] = {}
            cur[h] = kv
    flush(); return out
def by_sfz(rule):
    if 'arc' in rule:
        root = archive(rule['arc']); fs = [os.path.relpath(os.path.join(d, f), root) for d, _, n in os.walk(root) for f in n]; src = 'freepats'; fetch = lambda ps: [os.path.join(root, p) for p in ps]
        c = sorted([f for f in fs if f.lower().endswith('.sfz')], key=len)
    else: src = rule['src']; fs = files(src); fetch = lambda ps: get(src, ps); c = [f for f in fs if re.search(rule['sfz'], f)]
    low = {f.lower(): f for f in fs}; norm = lambda p: low.get(os.path.normpath(p.replace('\\', '/')).lower())
    read = lambda p: open(fetch([norm(p)])[0], encoding='utf-8', errors='replace').read() if norm(p) else ''
    path = c[0]; key = lambda v: int(v) if re.fullmatch(r'-?\d+', v) else note(v); out = []
    for r in parse_sfz(read, path):
        if r.get('trigger', 'attack') != 'attack' or 'sample' not in r or r['sample'].startswith('*') or any(re.match(r'(on_)?locc', k) and float(v) > 0 for k, v in r.items()): continue
        if 'sw_last' in r and r['sw_last'] != r.get('sw_default', r['sw_last']): continue
        f = norm(os.path.join(os.path.dirname(path), (r['_path'] + r['sample']))) or norm(r['_path'] + r['sample'])
        if not f or re.search(r'scrape|noise|fingering', f): continue
        k = r.get('pitch_keycenter') or r.get('key') or r.get('lokey'); 
        if k is None or k == 'sample': continue
        rr = int(float(r.get('seq_position', 0))) or int(round(float(r.get('lorand', 0)) * 100)); lo = key(r.get('lokey', r.get('key', '0'))); hi = key(r.get('hikey', r.get('key', '127')))
        if hi - lo > 60 and key(k) == 60 and len(out) == 0 and False: continue
        out.append(dict(file=f, root=key(k) - int(float(r.get('transpose', 0))), vel=int(r.get('hivel', 127)), rr=rr, tune=float(r.get('tune', 0)), off=int(float(r.get('offset', 0))), lo=lo, hi=hi))
    return src, out, fetch
def make_loop(x, xf, maxlen):
    """Cut a sustained note and bake a crossfaded loop into it. Returns audio, loop start, loop end."""
    m = np.abs(x).max(1); w = 960; e = np.sqrt(np.add.reduceat(m ** 2, np.arange(0, len(m), w)) / w); top = np.percentile(e, 75); ok = np.nonzero(e > top * .6)[0]
    if not len(ok): return x, 0, 0
    a, b = ok[0] * w, min(ok[-1] * w, len(x) - 2000); le = int(min(b - .05 * SR, a + maxlen * SR)); n = int(xf * SR); L = le - a
    if L < .35 * SR: return x, 0, 0
    n = min(n, int(L * .3)); tgt = int(a + max(.22 * L, n + 200)); y = x.mean(1); probe = y[le - n:le]; best, ls = -2, tgt; pn = np.sqrt((probe ** 2).sum()) + 1e-9
    for s in range(tgt, min(tgt + int(.08 * SR), le - n - 2000), 3):
        q = y[s - n:s]; c = float((q * probe).sum() / (pn * (np.sqrt((q ** 2).sum()) + 1e-9)))
        if c > best: best, ls = c, s
    t = np.linspace(0, 1, n)[:, None]; k = max(0.0, min(1.0, best)); fo, fi = np.cos(t * np.pi / 2), np.sin(t * np.pi / 2); g = np.sqrt(fo ** 2 + fi ** 2 + 2 * k * fo * fi)
    x = x[:le + 64].copy(); x[le - n:le] = (x[le - n:le] * fo + x[ls - n:ls] * fi) / g; x[le:le + 64] = x[ls:ls + 64]; return x, ls, le
def thin(zs, rule):
    """Limit notes, velocity layers and round robins."""
    zs = [z for z in zs if z['root'] >= 12]; notes = sorted({z['root'] for z in zs}); keep = []; step = rule.get('step', 3)
    for n in notes:
        if not keep or n - keep[-1] >= step or n == notes[-1]: keep.append(n)
    if len(keep) > 2 and keep[-1] - keep[-2] < step - 1: keep.pop(-2)
    out = []
    for n in keep:
        z = [q for q in zs if q['root'] == n]; vs = sorted({q['vel'] for q in z}); m = rule.get('vels', 2)
        if len(vs) > m: vs = [vs[round((i + 1) * (len(vs) - 1) / m)] for i in range(m)]
        for vi, v in enumerate(vs):
            r = sorted([q for q in z if q['vel'] == v], key=lambda q: q['rr'])[:rule.get('rr', 1)]
            for i, q in enumerate(r): out.append({**q, 'li': vi, 'ln': len(vs), 'ri': i, 'rn': len(r)})
    return out, keep
PART = 95 * SR
def layout(parts, zones, rule, id, name, cat, src, drum=False, log=''):
    """Normalise, concatenate and encode. Each zone keeps its musical level in `gain`. A long instrument becomes several files,
    each holding one dynamic layer of one region of the keyboard, so a song loads only what it plays."""
    mono = rule.get('mono') or all(is_mono(p) for p in parts); gap = np.zeros((1440, 1 if mono else 2), np.float32); own = [z for z in zones if not z.get('rel')]
    pk = [float(np.abs(p).max()) + 1e-9 for p in parts]; lay = lambda z: z['li'] / z['ln']; nat = [z.get('pk', a) for z, a in zip(zones, pk)]
    # level of a layer = its median peak, so the velocity curve in the engine is the only dynamics control
    if drum:
        top = {z['k']: max(a for q, a in zip(zones, pk) if q['k'] == z['k']) for z in zones}; loud = max(top.values())
        ref = [max(pk[j] for j, q in enumerate(zones) if q['k'] == z['k'] and q['li'] == z['li']) for z in zones]; bal = [(top[z['k']] / loud) ** .5 if rule.get('natural') else 1 for z in zones]
    else: med = {lay(z): float(np.median([a for q, a in zip(zones, nat) if not q.get('rel') and lay(q) == lay(z)])) for z in own}; hi = max(med.values()); ref = [hi if z.get('rel') else med[lay(z)] for z in zones]; bal = [1] * len(zones)
    order = sorted(range(len(zones)), key=lambda i: (zones[i].get('rel', 0), lay(zones[i]), zones[i]['k'] if drum else zones[i]['root'], zones[i]['ri'])); tot = sum(len(p) for p in parts); files_ = [[]]; n = 0; prev = None
    for i in order:
        k = (zones[i].get('rel', 0), lay(zones[i]))
        if tot > 1.4 * PART and files_[-1] and (n + len(parts[i]) > PART or (k != prev and (n > .3 * PART or k[0]))): files_.append([]); n = 0
        files_[-1].append(i); n += len(parts[i]) + 1440; prev = k
    many = len(files_) > 1; rows = [None] * len(zones); size = 0; durs = []; kb = rule.get('kb') or ((80 if mono else 136) if not drum else (88 if mono else 144)); shutil.rmtree(f'{OUT}/i/{id}', ignore_errors=True)
    if many and os.path.exists(f'{OUT}/i/{id}.opus'): os.remove(f'{OUT}/i/{id}.opus')
    for fi, idx in enumerate(files_):
        buf = [gap]; at = len(gap)
        for i in idx:
            p, z, a = parts[i], zones[i], pk[i]; p = p.mean(1, keepdims=True) if mono else p; g = nat[i] / ref[i]; g = min(g, 1) if z.get('rel') else min(max(g, .4), 1.6) * bal[i]; g *= .5 / .7
            rows[i] = [z['lo'], z['hi'], z['lv'], z['hv'], z['root'], round(z.get('tune', 0), 1), round(g, 4), at, at + len(p), at + z['ls'] if z.get('le') else 0, at + z['le'] if z.get('le') else 0, z['ri'], z['rn'], z.get('choke', 0), 1 if drum else 0] + ([fi, z.get('rel', 0)] if many or z.get('rel') else [])
            buf += [(p * (.7 / a)).astype(np.float32), gap]; at += len(p) + len(gap)
        size += encode(np.concatenate(buf), f'{OUT}/i/{id}/{fi}.opus' if many else f'{OUT}/i/{id}.opus', kb); durs.append(round(at / SR, 1))
    meta = dict(id=id, name=name, cat=cat, src=src, file='' if many else f'i/{id}.opus', size=size, dur=round(sum(durs), 1), ch=1 if mono else 2, zones=rows, params=dict(a=rule.get('a', 1), r=rule.get('r', 250), **rule.get('params', {})), drum=int(drum), **(dict(parts=durs) if many else {}))
    os.makedirs(f'{CACHE}/meta', exist_ok=True); json.dump(meta, open(f'{CACHE}/meta/i-{id}.json', 'w'), ensure_ascii=False); lv = len({z['li'] for z in own}); print(f'{id:14} {len(rows):4} zones {lv}v x{max(z["rn"] for z in own)} {meta["dur"]:6.1f}s {size / 1e6:5.2f}MB {len(files_)}f {"mono" if mono else "stereo"} {log}', flush=True)
RICH = ('vcsl', 'vsco', 'emily', 'growly', 'dbass', 'rhodes')
def enrich(rule):
    """Recorded instruments keep every dynamic layer and take the collection offers, and close to every note"""
    if '(?P<' in rule.get('rx', '') or rule['src'] not in RICH: return rule
    return {**rule, 'step': min(rule.get('step', 3), 2), 'vels': 5, 'rr': 4, 'maxlen': rule.get('maxlen', 5) * 1.4}
def build(id):
    if id in KITS: return build_kit(id)
    name, cat, rule = INST[id]
    rule = enrich(rule); rel = []
    if '(?P<' in rule.get('rx', ''): src, zs = by_rx(rule); fetch = lambda ps: get(src, ps)
    elif 'rx' in rule: src, zs = by_name(rule); fetch = lambda ps: get(src, ps)
    else: src, zs, fetch = by_sfz(rule)
    if not zs: raise RuntimeError('no samples matched')
    if rule.get('rel'):
        rel = [z for z in (by_rx if '(?P<' in rule['rel'] else by_name)({**rule, 'rx': rule['rel']})[1] if z['rr'] < 90]
        if rel: t = sorted({z['vel'] for z in rel}); rel = [z for z in rel if z['vel'] == t[len(t) // 2]]
    if any(z.get('hi', z['root']) != z['root'] for z in zs) or 'iowa' in src:
        # chromatic runs: one file holds several consecutive notes
        fs = list(dict.fromkeys(z['file'] for z in zs)); loc = dict(zip(fs, fetch(fs))); at = {z['file']: list(range(z['root'], z['hi'] + 1)) for z in zs}; clean = lambda f: rumble(load(loc[f]), 440 * 2 ** ((at[f][0] - 69) / 12) * .75); cutf = lambda f: {at[f][0]: clean(f)} if len(at[f]) == 1 else split_run(clean(f), at[f]); notes = dict(zip(fs, pmap(cutf, fs))); lost = [f'{f.split("/")[-1]}:{len(notes[f])}/{len(at[f])}' for f in fs if len(notes[f]) < len(at[f])]
        if lost: print('   partial', id, lost[:12], flush=True)
        zs = [{**z, 'root': r, 'x': x, 'fret': None if z.get('fret') is None else r - rule['open'][z['s']]} for z in zs for r, x in notes[z['file']].items() if len(x) > .15 * SR]
    if rule.get('open'):
        # the same note on several strings: the lowest position first, the next one as an alternate take
        by = {}
        for z in sorted((z for z in zs if z['fret'] is not None and z['fret'] >= 0), key=lambda z: (z['rr'], z['fret'])): by.setdefault((z['root'], z['vel']), []).append(z)
        zs = [{**z, 'rr': i} for q in by.values() for i, z in enumerate(q) if i == 0 or z['fret'] - q[0]['fret'] <= rule.get('alt', 0)]
    zs, keep = thin(zs, rule); need = [z for z in zs if 'x' not in z] + rel; ps = fetch([z['file'] for z in need])
    for z, x in zip(need, pmap(load, ps)): z['x'] = x
    parts = []; dev = []; ml = rule.get('maxlen', 5)
    def shape(z):
        x = z.pop('x'); x = trim(x[z.get('off', 0):], tail_db=-50 if 'iowa' in src else -62); p = pitch(x)
        z['ls'] = z['le'] = 0; z['pk'] = float(np.abs(x).max()) + 1e-9
        if rule.get('loop'): x, z['ls'], z['le'] = make_loop(x, rule.get('xf', .25), ml)
        if not z['le']: L = int(ml * (1.45 - .95 * min(max((z['root'] - 24) / 84, 0), 1)) * SR); x = fade(x[:L].copy(), min(1.5, L / SR * .4)) if len(x) > L else fade(x, .02)
        if rule.get('room') and not z['le']: x = room(x, rule['room'])
        elif rule.get('room'):
            # the loop is re-made from the wet signal, so the reverberation continues through it
            a, b = z['ls'], z['le']; k = b - a; y = room(np.concatenate([x[:b]] + [x[a:b]] * (1 + int(.8 * SR) // k)), rule['room']); q = b + k * (int(.8 * SR) // k); y = y[:q + 64].copy(); y[q:q + 64] = y[q - k:q - k + 64]; x = y; z['ls'], z['le'] = q - k, q
        return x, p
    for z, (x, p) in zip(zs, pmap(shape, zs)):
        if p is not None and rule.get('retune'):   # plucked tongues are tuned by hand: correct each one by its measured pitch
            q = p - z['root'] - 12 * round((p - z['root']) / 12)
            if abs(q) < 2.6: z['tune'] -= 100 * q; p -= q
        elif p is not None and 'iowa' in src and z.get('hi', 0) != z['root'] and .7 < abs(p - z['root']) < 2.5: q = round(p - z['root']); z['tune'] -= 100 * q; p -= q
        if p is not None: dev.append((p - z['root'], z['file'].split('/')[-1]))
        parts.append(x)
    # octave conventions differ between libraries: correct by measured pitch
    o = [round(d / 12) for d, _ in dev]; oc = rule['oct'] if 'oct' in rule else max(set(o), key=o.count) if o else 0; near = [d - 12 * oc for d, _ in dev if abs(d - 12 * oc) < .8]; cents = round(float(np.median(near)) * 100, 1) if near else 0
    bad = [f'{f}:{d - 12 * oc:+.1f}' for d, f in dev if abs((d - 12 * oc) - round((d - 12 * oc) / 12) * 12) > .8]
    if abs(cents) > 8 and len(near) > .7 * len(zs):
        for z in zs: z['tune'] -= cents
    for z in zs: z['root'] += 12 * oc
    keep = [k + 12 * oc for k in keep]
    for z in zs:
        i = keep.index(z['root']); z['lo'] = 0 if i == 0 else (keep[i - 1] + z['root']) // 2 + 1; z['hi'] = 127 if i == len(keep) - 1 else (z['root'] + keep[i + 1]) // 2
        z['lv'] = cut(z['li'], z['ln']) + (z['li'] > 0); z['hv'] = cut(z['li'] + 1, z['ln'])
    if rel:
        rk = sorted({z['root'] for z in rel}); st = max(1, rule.get('step', 3) - 1); rk = [r for i, r in enumerate(rk) if i % st == 0 or i == len(rk) - 1]; by = {r: [z for z in rel if z['root'] == r] for r in rk}
        for r in rk:
            i = rk.index(r); q = sorted(by[r], key=lambda z: z['rr'])[:rule.get('rr', 1)]
            for n, z in enumerate(q):
                x = trim(z.pop('x'), -40, -46); x = fade(x[:int(.6 * SR)].copy(), .2); z.update(root=r + 12 * oc, lo=0 if i == 0 else (rk[i - 1] + r) // 2 + 1 + 12 * oc, hi=127 if i == len(rk) - 1 else (r + rk[i + 1]) // 2 + 12 * oc, lv=0, hv=127, li=0, ln=1, ri=n, rn=len(q), ls=0, le=0, rel=1, pk=float(np.abs(x).max()) + 1e-9); zs.append(z); parts.append(x)
    layout(parts, zs, rule, id, name, cat, src, log=f'keys {keep[0]}-{keep[-1]} oct{oc:+d} {cents:+.0f}c match {len(near)}/{len(zs)}' + (f' ODD {bad[:4]}' if bad else ''))
CHOKE = {42: 1, 44: 1, 46: 1}
# percussion every kit must answer to; kits recorded without it borrow these takes
AUX = {39: ST + r'Claps/Clap_', 54: ST + r'Tambourine 1/Tamb1_Hit', 56: ST + r'Cowbells/Cowbell1_Hit', 64: MB + r'Conga/Tumba_Hit', 70: ST + r'Shaker, Small/.*ShakerHighFaster_Down', 37: MB + r'Snare Drum, Modern 3/Snare4_rimshot', 45: MB + r'Tom 2/Stick/TomL_HitS'}
def build_kit(id):
    if KITS[id][2].get('ranked'): return build_ranked(id)
    name, src, rule, keys = KITS[id]; rule = {**rule, 'vels': 8, 'rr': 4} if rule['vels'] > 1 else rule; mics = rule.get('mics') or {'': 1}; parts, zones, miss = [], [], []; plan = []; fs = files(src)
    for k, (rx, opt) in sorted(keys.items()):
        hits = {}
        for m, g in mics.items():
            q = re.compile('.*' + rx.replace('{m}', m) if src in ('sfx',) else rx.replace('{m}', m), re.I)
            for f in fs:
                if q.match(f) and re.search(r'\.(wav|flac)$', f, re.I) and not re.search(r'roll|flam|muted|scrape|(?<!ride_)bow', f.split('/')[-1], re.I): hits.setdefault(tags(f.split('/')[-1]) if rule['vels'] > 1 else (0, 0), []).append((f, g))
        if not hits: miss.append(k); continue
        vs = sorted({v for v, _ in hits}); n = rule['vels']
        if len(vs) > n: vs = [vs[round((i + 1) * (len(vs) - 1) / n)] for i in range(n)]
        for vi, v in enumerate(vs):
            rr = sorted(r for q, r in hits if q == v)[:rule['rr']]
            for ri, r in enumerate(rr): plan.append((k, vi, len(vs), ri, len(rr), hits[(v, r)] if rule.get('mics') else hits[(v, r)][:1]))
    allf = [f for p in plan for f, _ in p[5]]; loc = dict(zip(allf, get(src, allf))); raw = dict(zip(allf, pmap(lambda f: load(loc[f]), allf)))
    for k, vi, vn, ri, rn, fl in plan:
        n = max(len(raw[f]) for f, _ in fl); x = np.zeros((n, 2), np.float32)
        for f, g in fl: x[:len(raw[f])] += raw[f] * g
        x = trim(x, -46, -54); ml = 3.2 if k in (49, 51, 52, 53, 55, 57) else 2.2 if k in (46, 35) else 1.4; long = len(x) > ml * SR; x = fade(x[:int(ml * SR)].copy(), ml * .6 if long else .01); parts.append(x)
        zones.append(dict(k=k, lo=k, hi=k, root=k, lv=cut(vi, vn) + (vi > 0), hv=cut(vi + 1, vn), li=vi, ln=vn, ri=ri, rn=rn, choke=CHOKE.get(k, 0)))
    borrow(parts, zones)
    miss = [k for k in miss if k not in AUX]
    layout(parts, zones, {'a': .5, 'r': 400, 'natural': bool(rule.get('mics')), **{k: v for k, v in rule.items() if k in ('kb', 'natural')}}, id, name, 'ערכות תופים', src, True, f'keys {len({z["k"] for z in zones})}' + (f' MISSING {miss}' if miss else ''))
def borrow(parts, zones):
    top = max(np.abs(p).max() for p in parts); have = {z['k'] for z in zones}
    for k, rx in AUX.items():
        if k in have: continue
        by = {}
        for f in files('vcsl'):
            if re.match(rx, f, re.I) and f.lower().endswith('.wav'): by.setdefault(tags(f.split('/')[-1])[0], []).append(f)
        fs2 = sorted(by[sorted(by)[len(by) // 2]])[:2]
        for ri, p in enumerate(get('vcsl', fs2)):
            x = trim(load(p), -46, -54); x = fade(x[:int(1.4 * SR)].copy(), .01); parts.append(x * (.55 * top / np.abs(x).max())); zones.append(dict(k=k, lo=k, hi=k, root=k, lv=0, hv=127, li=0, ln=1, ri=ri, rn=len(fs2), choke=0))
def build_ranked(id):
    """Kits whose files are numbered hits without a stated velocity: hits are ordered by their measured level and dealt into layers and takes."""
    name, src, rule, keys = KITS[id]; fs = files(src); parts, zones = [], []; V, R = rule['vels'], rule['rr']
    for k, (rx, main) in sorted(keys.items()):
        g = {}
        for f in fs:
            m = re.search(rf'Samples/(?:{rx})/(\d+)-({rx})-(\w+)\.flac$', f)
            if m: g.setdefault((m[2], int(m[1])), {})[m[3]] = f
        g = {h: d for h, d in g.items() if main in d}; hs = list(g); lv = pmap(lambda p: float(np.sqrt((load(p, True)[:SR // 4] ** 2).mean())), get(src, [g[h][main] for h in hs])); hs = [h for _, h in sorted(zip(lv, hs)) if _ > 0]
        v = min(V, max(1, len(hs) // 2)); r = min(R, len(hs) // v)
        pick = [(vi, ri, hs[min(len(hs) - 1, int((vi + (ri + .5) / r) / v * len(hs)))]) for vi in range(v) for ri in range(r)]
        def mix(h):
            q = [(m, w) for m, w in rule['mics'].items() if m in g[h]]; xs = [load(p, True) for p in get(src, [g[h][m] for m, _ in q])]; x = np.zeros((max(map(len, xs)), 2), np.float32)
            for y, (_, (a, b)) in zip(xs, q): x[:len(y)] += y * np.array([[a, b]], np.float32)
            return x
        for (vi, ri, h), x in zip(pick, pmap(mix, [h for *_, h in pick])):
            x = trim(x, -40, -54); ml = 4 if k in (49, 51, 52, 53, 57, 59) else 2.2 if k in (46, 36, 35) else 1.6; long = len(x) > ml * SR; x = fade(x[:int(ml * SR)].copy(), ml * .6 if long else .01); parts.append(x)
            zones.append(dict(k=k, lo=k, hi=k, root=k, lv=cut(vi, v) + (vi > 0), hv=cut(vi + 1, v), li=vi, ln=v, ri=ri, rn=r, choke=CHOKE.get(k, 0)))
    borrow(parts, zones); layout(parts, zones, {'a': .5, 'r': 400, 'natural': 1, **rule}, id, name, 'ערכות תופים', src, True, f'keys {len({z["k"] for z in zones})}')
if __name__ == '__main__':
    for i in sys.argv[1:] or [*INST, *KITS]:
        try: build(i)
        except Exception as e: print('FAIL', i, repr(e)[:300]); traceback.print_exc(limit=-2)
