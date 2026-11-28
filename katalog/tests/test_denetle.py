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


# --- Şema 2: kurulum ---
GECERLI_KURULUM = {
    "tur": "zip", "izin_tarihi": "2026-11-10",
    "dosya": {"url": "https://dosya.turkceyama.invalid/ornek-ekip-a/gece-kalesi-tr-1.0.zip",
              "sha256": "a" * 64, "boyut": 1234},
    "hedef": {"kok": "oyun_klasoru", "alt_klasor": "Data/Localization", "kontrol_dosyasi": "bin/oyun.exe"},
}


def v2(v):
    v["sema_surumu"] = 2
    ekip = next(e for e in v["ekipler"] if e["id"] == v["yamalar"][0]["ekip_id"])
    ekip["izin_durumu"] = "izin_verdi"
    v["yamalar"][0]["kurulum"] = copy.deepcopy(GECERLI_KURULUM)


def k(f):  # v2 + bozma
    def g(v):
        v2(v)
        f(v["yamalar"][0]["kurulum"], v)
    return g


def exe_bilgi(v):  # GEÇERLİ: exe türü yalnızca bilgi
    v2(v)
    v["yamalar"][0]["kurulum"] = {"tur": "exe", "izin_tarihi": "2026-11-10"}


V2_VAKALAR = [
    ("kurulum ama sema_surumu 1", k(lambda ku, v: v.update(sema_surumu=1)), "KURULUM"),
    ("kurulum ama ekip izin vermemiş", k(lambda ku, v: [e.update(izin_durumu="bilgilendirildi") for e in v["ekipler"]]), "KURULUM"),
    ("izinsiz alan adı (şema)", k(lambda ku, v: ku["dosya"].update(url="https://kotu.com/a.zip")), "ŞEMA"),
    ("http adres (şema)", k(lambda ku, v: ku["dosya"].update(url="http://dosya.turkceyama.invalid/a.zip")), "ŞEMA"),
    ("adreste sorgu (şema)", k(lambda ku, v: ku["dosya"].update(url="https://dosya.turkceyama.invalid/a.zip?x=1")), "ŞEMA"),
    ("adreste .. (şema)", k(lambda ku, v: ku["dosya"].update(url="https://dosya.turkceyama.invalid/x/../a.zip")), "ŞEMA"),
    ("alan adı kandırma (şema)", k(lambda ku, v: ku["dosya"].update(url="https://dosya.turkceyama.invalid.kotu.com/a.zip")), "ŞEMA"),
    ("adres .zip değil", k(lambda ku, v: ku["dosya"].update(url="https://dosya.turkceyama.invalid/a.exe")), "KURULUM"),
    ("sha256 büyük harf (şema)", k(lambda ku, v: ku["dosya"].update(sha256="A" * 64)), "ŞEMA"),
    ("sha256 kısa (şema)", k(lambda ku, v: ku["dosya"].update(sha256="a" * 63)), "ŞEMA"),
    ("boyut 0 (şema)", k(lambda ku, v: ku["dosya"].update(boyut=0)), "ŞEMA"),
    ("boyut > 2 GB (şema)", k(lambda ku, v: ku["dosya"].update(boyut=2147483649)), "ŞEMA"),
    ("zip ama dosya yok (şema)", k(lambda ku, v: ku.pop("dosya")), "ŞEMA"),
    ("exe ama dosya var (şema)", k(lambda ku, v: ku.update(tur="exe")), "ŞEMA"),
    ("hedef ..'lı (şema)", k(lambda ku, v: ku["hedef"].update(alt_klasor="../Windows")), "ŞEMA"),
    ("hedef mutlak yol (şema)", k(lambda ku, v: ku["hedef"].update(alt_klasor="C:/Windows")), "ŞEMA"),
    ("hedef / ile başlar (şema)", k(lambda ku, v: ku["hedef"].update(alt_klasor="/Data")), "ŞEMA"),
    ("hedef ters eğik çizgi (şema)", k(lambda ku, v: ku["hedef"].update(alt_klasor="Data\\x")), "ŞEMA"),
    ("hedef sonu nokta (şema)", k(lambda ku, v: ku["hedef"].update(alt_klasor="Data.")), "ŞEMA"),
    ("hedef ayrılmış ad", k(lambda ku, v: ku["hedef"].update(alt_klasor="Data/NUL.txt")), "KURULUM"),
    ("kontrol_dosyasi yok (şema)", k(lambda ku, v: ku["hedef"].pop("kontrol_dosyasi")), "ŞEMA"),
    ("izinsiz uzantı listesi değeri (şema)", k(lambda ku, v: ku.update(izinli_uzantilar=[".txt"])), "ŞEMA"),
    ("izin_tarihi gelecekte", k(lambda ku, v: ku.update(izin_tarihi="2027-01-01")), "TARİH"),
    ("bilinmeyen alan (şema)", k(lambda ku, v: ku.update(komut="calistir.bat")), "ŞEMA"),
    ("sema_surumu 3 (şema)", lambda v: v.update(sema_surumu=3), "ŞEMA"),
]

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
h, _ = denetle(kopya(lambda v: v.update(sema_surumu=2)), sema, ornek_izin=True, bugun=BUGUN)
assert not h, h
h, _ = denetle(kopya(v2), sema, ornek_izin=True, bugun=BUGUN)
assert not h, h
h, _ = denetle(kopya(exe_bilgi), sema, ornek_izin=True, bugun=BUGUN)
assert not h, h
asi_izni = lambda v: (v2(v), [y["kurulum"].update(izinli_uzantilar=[".dll", ".asi"]) for y in v["yamalar"] if "kurulum" in y])
h, _ = denetle(kopya(asi_izni), sema, ornek_izin=True, bugun=BUGUN)
assert not h, h
print("şema 2: kurulumsuz, zip kurulumlu ve exe bilgili katalog kabul edildi")
kacan = 0
for ad, f, onek in VAKALAR + V2_VAKALAR:
    h, _ = denetle(kopya(f), sema, ornek_izin=True, bugun=BUGUN)
    ok = any(x.startswith(onek) for x in h)
    kacan += not ok
    print(("YAKALANDI " if ok else "KAÇTI     ") + ad + (f"  -> {h[0]}" if h else ""))
sys.exit(1 if kacan else 0)
