#!/usr/bin/env python3
"""Aylık link kontrolü. Kullanım: python linkkontrol.py [katalog.json] [--rapor rapor.md]
Kırık link varsa çıkış kodu 1. Bot engeli koyan siteler (403/429) ve Discord
davetleri "doğrulanamadı" sayılır, kırık sayılmaz."""
import json
import sys
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

UA = {"User-Agent": "Mozilla/5.0 (katalog-link-kontrolu)"}


def linkleri_topla(v):
    s = []
    for e in v["ekipler"]:
        for alan in ("site", "discord"):
            if alan in e:
                s.append((e[alan], f"ekip {e['id']} / {alan}"))
    for y in v["yamalar"]:
        s.append((y["link"], f"yama {y['id']} / link"))
    return s


def dene(url):
    for yontem in ("HEAD", "GET"):
        try:
            r = urllib.request.urlopen(
                urllib.request.Request(url, headers=UA, method=yontem), timeout=20)
            return "ok", str(r.status)
        except urllib.error.HTTPError as e:
            if e.code in (403, 429):
                return "belirsiz", f"HTTP {e.code}"
            if yontem == "GET" or e.code not in (405, 501):
                return "kirik", f"HTTP {e.code}"
        except Exception as e:
            if yontem == "GET":
                return "kirik", type(e).__name__
    return "belirsiz", "?"


def main(argv):
    argv = list(argv)
    rapor = None
    if "--rapor" in argv:
        i = argv.index("--rapor")
        rapor = Path(argv[i + 1])
        del argv[i:i + 2]
    yol = Path(argv[0]) if argv else Path(__file__).resolve().parent / "katalog.json"
    linkler = linkleri_topla(json.loads(yol.read_text(encoding="utf-8")))
    with ThreadPoolExecutor(8) as ex:
        sonuc = list(ex.map(lambda l: dene(l[0]), linkler))
    kirik, belirsiz = [], []
    for (url, yer), (d, ayrinti) in zip(linkler, sonuc):
        satir = f"- {yer}: {url} → {ayrinti}"
        if d == "kirik":
            kirik.append(satir)
        elif d == "belirsiz" or ("discord" in url and d != "ok"):
            belirsiz.append(satir)
    satirlar = [f"# Link kontrolü: {len(linkler)} link, {len(kirik)} kırık, {len(belirsiz)} doğrulanamadı", ""]
    if kirik:
        satirlar += ["## Kırık", *kirik, ""]
    if belirsiz:
        satirlar += ["## Doğrulanamadı (elle bakın)", *belirsiz, ""]
    if not kirik and not belirsiz:
        satirlar.append("Tüm linkler çalışıyor.")
    metin = "\n".join(satirlar)
    print(metin)
    if rapor:
        rapor.write_text(metin, encoding="utf-8")
    return 1 if kirik else 0


if __name__ == "__main__":
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(main(sys.argv[1:]))
