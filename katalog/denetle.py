#!/usr/bin/env python3
"""Katalog denetimi: şema + kayıtlar arası kurallar.

Kullanım:  python denetle.py [katalog.json] [--ornek-izin]
  --ornek-izin : "ornek": true dosyasına izin ver (deneme verisi için).
Çıkış kodu: 0 = temiz (uyarı olabilir), 1 = hata var.
"""
import json
import sys
from datetime import date
from pathlib import Path

from jsonschema import Draft202012Validator, FormatChecker

KLASOR = Path(__file__).resolve().parent
# Windows'a ayrılmış dosya adları (uzantılı hâlleri de: "nul.txt")
AYRILMIS = {"con", "prn", "aux", "nul", *(f"com{i}" for i in range(1, 10)), *(f"lpt{i}" for i in range(1, 10))}


def kurulum_denetle(y, sema_surumu, bugun, hatalar):
    """Şema 2 'kurulum' alanının kayıtlar arası kuralları."""
    k, yid = y["kurulum"], y["id"]
    if sema_surumu < 2:
        hatalar.append(f"KURULUM yama '{yid}': kurulum alanı için sema_surumu 2 olmalı")
    if date.fromisoformat(k["izin_tarihi"]) > bugun:
        hatalar.append(f"TARİH yama '{yid}': izin_tarihi gelecekte")
    for alan, yol in (k.get("hedef") or {}).items():
        if alan == "kok" or not yol:
            continue  # boş kontrol_dosyasi: makine kurulumlarında yok (Faz 6)
        for parca in yol.split("/"):
            if parca.split(".")[0].lower() in AYRILMIS:
                hatalar.append(f"KURULUM yama '{yid}': hedef.{alan} Windows'a ayrılmış ad içeriyor ('{parca}')")
    if "dosya" in k and k["tur"] != "makine" and not k["dosya"]["url"].lower().endswith(".zip"):
        hatalar.append(f"KURULUM yama '{yid}': zip kurulumunun adresi .zip ile bitmeli")


def denetle(veri, sema, ornek_izin=False, bugun=None):
    hatalar, uyarilar = [], []
    bugun = bugun or date.today()

    # Şema (format kontrolü açık: 2026-02-30 gibi tarihleri yakalar)
    dogrulayici = Draft202012Validator(sema, format_checker=FormatChecker())
    for e in sorted(dogrulayici.iter_errors(veri), key=lambda e: list(map(str, e.path))):
        yol = "/".join(map(str, e.path)) or "(kök)"
        hatalar.append(f"ŞEMA {yol}: {e.message}")
    if hatalar:
        return hatalar, uyarilar  # yapı bozuksa kayıtlar arası kurallar anlamsız

    oyunlar, ekipler, yamalar = veri["oyunlar"], veri["ekipler"], veri["yamalar"]

    # Tekrar eden id
    for ad, liste in (("oyunlar", oyunlar), ("ekipler", ekipler), ("yamalar", yamalar)):
        gorulen = set()
        for k in liste:
            if k["id"] in gorulen:
                hatalar.append(f"TEKRAR {ad}: '{k['id']}' kimliği birden fazla kez var")
            gorulen.add(k["id"])

    oyun_by = {o["id"]: o for o in oyunlar}
    ekip_by = {e["id"]: e for e in ekipler}

    # beklenenler: id tekiliği + oyunlarla çakışma (yama çıkınca silinir, iki yerde birden duramaz)
    gorulen_beklenen = set()
    for b in veri.get("beklenenler") or []:
        bid = b["id"]
        if bid in gorulen_beklenen:
            hatalar.append(f"TEKRAR beklenenler: '{bid}' kimliği birden fazla kez var")
        gorulen_beklenen.add(bid)
        if bid in oyun_by:
            hatalar.append(f"BEKLENEN '{bid}': hem 'beklenenler'de hem 'oyunlar'da var (yama çıkınca beklenenlerden silinmeli)")

    # Aynı mağaza kimliği iki farklı oyunda
    for alan in ("steam_appid", "epic_id", "gog_id"):
        sahip = {}
        for o in oyunlar:
            if alan in o:
                if o[alan] in sahip and sahip[o[alan]] != o["id"]:
                    hatalar.append(
                        f"TEKRAR {alan}={o[alan]} hem '{sahip[o[alan]]}' hem '{o['id']}' oyununda")
                sahip[o[alan]] = o["id"]

    # Resmi Türkçesi olan oyun (uyarı)
    for o in oyunlar:
        if o.get("resmi_turkce") is True:
            uyarilar.append(f"oyun '{o['id']}': resmi_turkce=true, listede olmamalı (plan kararı)")

    if veri.get("ornek") and not ornek_izin:
        hatalar.append('ÖRNEK: gerçek katalogda "ornek": true olmamalı')

    ciftler, adresler = {}, {}
    for y in yamalar:
        yid = y["id"]
        oyun, ekip = oyun_by.get(y["oyun_id"]), ekip_by.get(y["ekip_id"])
        if oyun is None:
            hatalar.append(f"BAĞ yama '{yid}': oyun_id '{y['oyun_id']}' yok")
        if ekip is None:
            hatalar.append(f"BAĞ yama '{yid}': ekip_id '{y['ekip_id']}' yok")
        beklenen = f"{y['oyun_id']}--{y['ekip_id']}"
        if yid != beklenen:
            hatalar.append(f"KİMLİK yama '{yid}': '{beklenen}' olmalı")
        ciftler.setdefault((y["oyun_id"], y["ekip_id"]), []).append(yid)
        s = date.fromisoformat(y["son_kontrol_tarihi"])
        g = date.fromisoformat(y["guncelleme_tarihi"]) if "guncelleme_tarihi" in y else None
        if g is not None and s < g:
            hatalar.append(f"TARİH yama '{yid}': son_kontrol_tarihi guncelleme_tarihinden önce")
        for ad, t in (("guncelleme_tarihi", g), ("son_kontrol_tarihi", s)):
            if t is not None and t > bugun:
                hatalar.append(f"TARİH yama '{yid}': {ad} ({t}) gelecekte")
        if "kurulum" in y:
            kurulum_denetle(y, veri["sema_surumu"], bugun, hatalar)
            if "dosya" in y["kurulum"]:
                u = y["kurulum"]["dosya"]["url"]
                if u in adresler:
                    hatalar.append(f"TEKRAR dosya adresi hem '{adresler[u]}' hem '{yid}' yamasında")
                adresler[u] = yid
        if "steam_build_id" in y and oyun is not None and "steam_appid" not in oyun:
            hatalar.append(f"STEAM yama '{yid}': steam_build_id var ama oyunun steam_appid'si yok")
    for (o, e), idler in ciftler.items():
        if len(idler) > 1:
            hatalar.append(f"ÇİFT '{e}' ekibinin '{o}' oyununa {len(idler)} yaması var: {', '.join(idler)}")

    kt = date.fromisoformat(veri["katalog_tarihi"])
    if kt > bugun:
        hatalar.append(f"TARİH katalog_tarihi ({kt}) gelecekte")

    kullanilan_o = {y["oyun_id"] for y in yamalar}
    kullanilan_e = {y["ekip_id"] for y in yamalar}
    for o in oyunlar:
        if o["id"] not in kullanilan_o:
            uyarilar.append(f"oyun '{o['id']}' için yama yok")
    for e in ekipler:
        if e["id"] not in kullanilan_e:
            uyarilar.append(f"ekip '{e['id']}' hiçbir yamada kullanılmıyor")
    return hatalar, uyarilar


def main(argv):
    args = [a for a in argv if not a.startswith("--")]
    yol = Path(args[0]) if args else KLASOR / "katalog.json"
    try:
        veri = json.loads(yol.read_text(encoding="utf-8"))
        sema = json.loads((KLASOR / "katalog.schema.json").read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as e:
        print(f"HATA: dosya okunamadı/bozuk JSON: {e}")
        return 1
    hatalar, uyarilar = denetle(veri, sema, ornek_izin="--ornek-izin" in argv)
    for u in uyarilar:
        print(f"UYARI  {u}")
    for h in hatalar:
        print(f"HATA   {h}")
    print(f"{yol.name}: {len(hatalar)} hata, {len(uyarilar)} uyarı")
    kod = 1 if hatalar else 0
    if "--steam-dil" in argv:  # isteğe bağlı, internet ister
        import steam_dil
        kod = max(kod, steam_dil.main([str(yol)]))
    return kod


if __name__ == "__main__":
    if hasattr(sys.stdout, "reconfigure"):
        sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(main(sys.argv[1:]))
