"""Bilerek bozulmuş kopyaların yakalandığını gösterir: python tests/test_denetle.py"""
import copy
import json
import sys
from datetime import date
from pathlib import Path

K = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(K))
from denetle import denetle  # noqa: E402

if hasattr(sys.stdout, "reconfigure"):
    sys.stdout.reconfigure(encoding="utf-8")

sema = json.loads((K / "katalog.schema.json").read_text(encoding="utf-8"))
temel = json.loads((K / "katalog.ornek.json").read_text(encoding="utf-8"))
BUGUN = date(2026, 11, 16)


def kopya(f):
    v = copy.deepcopy(temel)
    f(v)
    return v


def ikinci(v):
    y = copy.deepcopy(v["yamalar"][0])
    y["id"] = "ornek-gece-kalesi--ornek-ekip-b"
    v["yamalar"].append(y)


def tekrar_id(v):
    v["oyunlar"].append(copy.deepcopy(v["oyunlar"][0]))


def yok_oyun(v):
    v["yamalar"][0]["oyun_id"] = "yok"
    v["yamalar"][0]["id"] = "yok--ornek-ekip-a"


def yok_ekip(v):
    v["yamalar"][0]["ekip_id"] = "yok"
    v["yamalar"][0]["id"] = "ornek-gece-kalesi--yok"


def yanlis_id(v):
    v["yamalar"][0]["id"] = "baska--yama"


def istemiyor(v):
    v["ekipler"][0]["izin_durumu"] = "istemiyor"


def tarih_ters(v):
    v["yamalar"][0]["son_kontrol_tarihi"] = "2026-01-01"


def gelecek(v):
    v["yamalar"][0]["son_kontrol_tarihi"] = "2027-01-01"


def build(v):
    del v["oyunlar"][0]["steam_appid"]
    v["oyunlar"][0]["epic_id"] = "x"  # oyun tanıtıcısız kalmasın


def ayni_steam(v):
    o = copy.deepcopy(v["oyunlar"][0])
    o["id"] = "ikinci"
    v["oyunlar"].append(o)


def http_link(v):
    v["yamalar"][0]["link"] = "http://x.com"


def olmayan_gun(v):
    v["yamalar"][0]["guncelleme_tarihi"] = "2026-02-30"


def bilinmeyen_yontem_ve_tarih(v):  # bu GEÇERLİ olmalı
    y = v["yamalar"][0]
    y["yontem"] = "bilinmiyor"
    del y["guncelleme_tarihi"]


def yontem_saçma(v):
    v["yamalar"][0]["yontem"] = "belki"


def ucret_bilinmiyor(v):  # ucret'e bilinmiyor eklenmedi
    v["yamalar"][0]["ucret"] = "bilinmiyor"


VAKALAR = [
    ("yöntem geçersiz değer (şema)", yontem_saçma, "ŞEMA"),
    ("ucret=bilinmiyor kabul edilmemeli (şema)", ucret_bilinmiyor, "ŞEMA"),
    ("aynı ekip aynı oyuna 2 yama", ikinci, "ÇİFT"),
    ("tekrar eden oyun id", tekrar_id, "TEKRAR oyunlar"),
    ("olmayan oyun_id", yok_oyun, "BAĞ"),
    ("olmayan ekip_id", yok_ekip, "BAĞ"),
    ("yama id oyun--ekip değil", yanlis_id, "KİMLİK"),
    ("ekip istemiyor ama yama var", istemiyor, "İZİN"),
    ("son_kontrol < güncelleme", tarih_ters, "TARİH"),
    ("tarih gelecekte", gelecek, "TARİH"),
    ("steam_build_id var, appid yok", build, "STEAM"),
    ("aynı steam_appid iki oyunda", ayni_steam, "TEKRAR steam_appid"),
    ("http:// link (şema)", http_link, "ŞEMA"),
    ("2026-02-30 (şema)", olmayan_gun, "ŞEMA"),
]

h, _ = denetle(temel, sema, ornek_izin=True, bugun=BUGUN)
assert not h, h
h, _ = denetle(temel, sema, ornek_izin=False, bugun=BUGUN)
assert any(x.startswith("ÖRNEK") for x in h), h
print("temiz örnek: geçti; ornek:true gerçek katalogda: reddedildi")
h, _ = denetle(kopya(bilinmeyen_yontem_ve_tarih), sema, ornek_izin=True, bugun=BUGUN)
assert not h, h
print("yontem=bilinmiyor + guncelleme_tarihi yok: kabul edildi")
kacan = 0
for ad, f, onek in VAKALAR:
    h, _ = denetle(kopya(f), sema, ornek_izin=True, bugun=BUGUN)
    ok = any(x.startswith(onek) for x in h)
    kacan += not ok
    print(("YAKALANDI " if ok else "KAÇTI     ") + ad + (f"  -> {h[0]}" if h else ""))
sys.exit(1 if kacan else 0)
