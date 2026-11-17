"""Steam mağazasında resmî Türkçe var mı? Kullanım:
  python katalog/steam_dil.py katalog/katalog.json   (Türkçe varsa çıkış kodu 1)
  python katalog/steam_dil.py --appid 1245620
Not: Steam yalnızca arayüz ve tam ses (*) ayrımı verir; altyazı ayrı bildirilmez."""
import json
import re
import sys
import time
import urllib.request
from pathlib import Path

KLASOR = Path(__file__).resolve().parent
ONBELLEK = KLASOR / ".steam_dil_onbellek.json"
URL = "https://store.steampowered.com/api/appdetails?appids={}&l=english&filters=basic"
BEKLEME = 1.5


def getir(appid):
    req = urllib.request.Request(URL.format(appid), headers={"User-Agent": "turkce-yama-katalog"})
    with urllib.request.urlopen(req, timeout=20) as r:
        return json.loads(r.read().decode("utf-8"))


def ayristir(cevap, appid):
    """Steam cevabından {'turkce','arayuz','ses'} üretir; oyun bulunamazsa None."""
    d = cevap.get(str(appid), {})
    if not d.get("success"):
        return None
    ham = d["data"].get("supported_languages", "") or ""
    ses_kismi = ham.split("<br>")[0]
    ses = bool(re.search(r"Turkish\s*<strong>\s*\*\s*</strong>", ses_kismi))
    metin = re.sub(r"<[^>]+>", "", ses_kismi)
    diller = [x.strip().rstrip("*").strip() for x in metin.split(",")]
    tr = "Turkish" in diller
    return {"turkce": tr, "arayuz": tr, "ses": tr and ses}


def sorgula(appid, onbellek, getir_fn=getir, bekle=BEKLEME):
    k = str(appid)
    if k in onbellek:
        return onbellek[k], False
    sonuc = ayristir(getir_fn(appid), appid)
    onbellek[k] = sonuc
    time.sleep(bekle)
    return sonuc, True


def yukle():
    try:
        return json.loads(ONBELLEK.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return {}


def kaydet(onbellek):
    ONBELLEK.write_text(json.dumps(onbellek, ensure_ascii=False, indent=1), encoding="utf-8")


def tara(oyunlar, onbellek, getir_fn=getir, bekle=BEKLEME):
    """[(ad, appid, sonuc)] döndürür; ağ hatası olan oyun atlanır (sonuc='hata')."""
    cikti = []
    for o in oyunlar:
        aid = o.get("steam_appid")
        if not aid:
            continue
        try:
            s, _ = sorgula(aid, onbellek, getir_fn, bekle)
        except Exception as e:  # ağ/JSON hatası
            s = "hata"
            print(f"UYARI  {o.get('ad', aid)}: sorgu başarısız ({e})")
        cikti.append((o.get("ad", str(aid)), aid, s))
    return cikti


def rapor(sonuclar):
    var = [(a, i, s) for a, i, s in sonuclar if isinstance(s, dict) and s["turkce"]]
    for ad, aid, s in var:
        print(f"RESMİ TÜRKÇE  {ad} ({aid}): arayüz, ses={'var' if s['ses'] else 'yok'}")
    print(f"{len(sonuclar)} oyun tarandı, {len(var)} resmî Türkçeli")
    return 1 if var else 0


def main(argv):
    onbellek = yukle()
    try:
        if "--appid" in argv:
            aid = int(argv[argv.index("--appid") + 1])
            oyunlar = [{"ad": f"appid {aid}", "steam_appid": aid}]
        else:
            yol = next(a for a in argv if not a.startswith("--"))
            oyunlar = json.loads(Path(yol).read_text(encoding="utf-8"))["oyunlar"]
    except (StopIteration, IndexError, ValueError, OSError, KeyError, json.JSONDecodeError) as e:
        print(f"HATA: girdi okunamadı ({e}). Kullanım: steam_dil.py katalog.json | --appid ID")
        return 2
    try:
        return rapor(tara(oyunlar, onbellek))
    finally:
        kaydet(onbellek)


if __name__ == "__main__":
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(main(sys.argv[1:]))
