"""Classic Egyptian nokat in Franco-Arabic: (setup, punchline). Clean ones only."""
import os
import random

CUSTOM = os.path.join(os.path.dirname(os.path.abspath(__file__)), "nokat.txt")   # your own: one per line, "setup | punchline"

NOKAT = [
    ("Wahed rah lel doctor we2alo: kol ma ashrab shay 3eni betewga3ni.",
     "Doctor: tab sheel el ma3la2a men el kobbaya!"),
    ("Wahed 3ayez yebee3 3arabeyto el 2adeema we mesh 3aref. Sa7bo 2alo: lazzaq 3aleiha 3alamet Mercedes.",
     "Ba3d esboo3 so2elo: ba3tha? 2alo: enta mag-noon? 7ad yebee3 Mercedes?!"),
    ("Wahed 3'abi 3amal bomba be-yertemy-ha men eed le eed. Ha2elo: hat-etfar2a3 3aleik!",
     "Rad: matekhafsh ya 3am, ana ma3aya wa7da tanya."),
    ("Wahed beyshkor rabbena enno mesh seeni. So2elo sa7bo: leh?",
     "2alo: ma3rafsh kelma seeni wa7da! Sa7bo: enta 3'abi, ana kaman ma3rafsh!"),
    ("Zawg we mrato za3lanin w mesh beyetkallemo. El gozz katab 3ala wara2a: e7sa7ny el sa3a 6:30.",
     "Saba7 la2a el sa3a 10, w gamb el wara2a maktoob: yalla e7sa, el sa3a 6:30!"),
    ("Haramy dakhal beit we la2a walad so3'ayyar. Ha2olo: matet7arrakshi!",
     "El walad 2alo: tesra2 kotobi w shantet el madrasa ma3ak, wala a-sre5?"),
    ("Doctor 2al lel mariid: men emta bet3ani men el nesyan?",
     "El mariid: men emta eh?"),
    ("Wahed 2al le-sa7bo: ana wafart 5 gneh el nahar-da, gareyt wara el otobis badal ma arka el taxi.",
     "Sa7bo: 3'abi! kont egry wara el taxi, kont wafart 50!"),
    ("El modares so2el: law ma3aak 5 gineh w a5adt men ommak 5 kaman, kam yeb2a ma3aak?",
     "Tilmiz: ma3aya 10 ya ostaz, bas ommy hat-masek 3alaya el 5."),
    ("Garson, fe dobbaba fel shorba!",
     "Garson: ma3lesh ya fandem, di el 7aga el wa7eda elly masrooba 3ana bel balash."),
]

def _custom():
    out = []
    try:
        with open(CUSTOM, encoding="utf-8") as f:
            for line in f:
                if "|" in line and not line.lstrip().startswith("#"):
                    a, b = line.split("|", 1)
                    if a.strip() and b.strip():
                        out.append((a.strip(), b.strip()))
    except OSError:
        pass
    return out


_order = []


def next_joke():
    """Shuffled, no repeats until the whole pool has been told."""
    global _order
    pool = NOKAT + _custom()
    _order = [i for i in _order if i < len(pool)]
    if not _order:
        _order = list(range(len(pool)))
        random.shuffle(_order)
    return pool[_order.pop()]
