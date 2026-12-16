# -*- coding: utf-8 -*-
"""
Kaynak tarama hattı — Türkçe Yama Rehberi (YOL_HARITASI.md Faz 2, madde 1).

Amaç: Türkçe yama kaynak sitelerini tarayıp katalogda OLMAYAN oyunları bulmak
ve `veri/ADAY_TARAMA.md` dosyasına aday listesi olarak yazmak. Böylece her
kaynak elle tek tek taranmaz; script yeni oyunların listesini çıkarır, Ramazan
seçer, seçilenler ADAY_*.md akışıyla kataloğa eklenir.

Kullanım:
    python katalog/tarama.py                     # tüm kaynakları tara
    python katalog/tarama.py --kaynak pcgw       # sadece belirli kaynak(lar)
    python katalog/tarama.py --cikti baska.md    # çıktı dosyasını değiştir

Notlar:
- Sadece standart kütüphane kullanır (pip kurulumu gerekmez).
- Kaynak siteler yapı değiştirirse ilgili ayrıştırıcı boşa düşer; hata olursa
  script o kaynağı atlar ve rapor dosyasına "kaynak hatası" olarak yazar.
- Ayrıştırıcılar 16 Aralık 2026 tarihli sayfa yapılarına göre yazıldı.
"""

import argparse
import html as html_mod
import json
import re
import sys
import unicodedata
import urllib.request
from datetime import date
from pathlib import Path

KOK = Path(__file__).resolve().parent.parent
KATALOG_YOLU = KOK / "katalog" / "katalog.json"
VARSAYILAN_CIKTI = KOK / "veri" / "ADAY_TARAMA.md"
ZAMAN_ASIMI = 30
KULLANICI_AGENTI = "Mozilla/5.0 (TurkceYamaRehberi tarama botu; github.com/upgrade11/turkce-yama-rehberi)"

# ---------------------------------------------------------------------------
# Yardımcılar
# ---------------------------------------------------------------------------

def sayfa_indir(url):
    """URL'yi indir, HTML metnini döndür."""
    istek = urllib.request.Request(url, headers={"User-Agent": KULLANICI_AGENTI})
    with urllib.request.urlopen(istek, timeout=ZAMAN_ASIMI) as yanit:
        return yanit.read().decode("utf-8", errors="replace")


_TR_HARF = str.maketrans({
    "ı": "i", "İ": "i", "ş": "s", "Ş": "s", "ğ": "g", "Ğ": "g",
    "ü": "u", "Ü": "u", "ö": "o", "Ö": "o", "ç": "c", "Ç": "c",
})


def normalize(ad):
    """Karşılaştırma için adı sadeleştir: küçük harf, Türkçe karakterleri
    aç, noktalama ve fazladan boşlukları at. Sürüm/edilg eklerini de temizle."""
    ad = ad.replace("™", "").replace("®", "")
    ad = ad.translate(_TR_HARF)
    ad = unicodedata.normalize("NFKD", ad).encode("ascii", "ignore").decode("ascii")
    ad = ad.lower()
    ad = re.sub(r"\b(turkce|turkish)\s*(yama|dil|destegi|translation|localization)?\b", " ", ad)
    ad = re.sub(r"%\s*\d+\s*turkce", " ", ad)  # "%100 Türkçe" kalıntıları
    ad = re.sub(r"\bindir\b|\bdownload\b", " ", ad)
    ad = re.sub(r"[^a-z0-9]+", " ", ad).strip()
    return ad


def ayni_mi(a, b):
    """İki normalize ad aynı oyunsayı mı? Birebir eşitlik veya biri diğerinin
    başlangıcı (uzun ad kısaltması durumu) — kısa eşleşmelerde yanlış pozitife
    karşı en az 4 karakter şartı."""
    if not a or not b:
        return False
    if a == b:
        return True
    kisa, uzun = sorted((a, b), key=len)
    return len(kisa) >= 4 and uzun.startswith(kisa + " ")


# ---------------------------------------------------------------------------
# Kaynak ayrıştırıcıları (her biri [(oyun_adı, bağlantı)] listesi döndürür)
# ---------------------------------------------------------------------------

def ayristir_pcgw(html_icerik):
    """PCGamingWiki 'List of Turkish fan translations' tablosu."""
    sonuc = []
    for satir in re.findall(r"<tr>.*?</tr>", html_icerik, re.S):
        hucre = re.match(r"\s*<td><a href=\"(/wiki/[^\"]+)\"[^>]*>([^<]+)</a>", satir)
        if not hucre:
            continue  # başlık satırı veya beklenmeyen yapı
        ad = html_mod.unescape(hucre.group(2)).strip()
        baglanti = "https://www.pcgamingwiki.com" + hucre.group(1)
        sonuc.append((ad, baglanti))
    return sonuc


def ayristir_turkceyamali(html_icerik):
    """turkceyamali.com ana sayfası kartları: 'X %100 Türkçe Yama İndir'."""
    sonuc = []
    for baslik in re.findall(r"<h3 class=\"font-bold[^\"]*\"[^>]*>(.*?)</h3>", html_icerik, re.S):
        ad = html_mod.unescape(re.sub(r"<[^>]+>", "", baslik)).strip()
        ad = re.sub(r"\s*%?\s*\d*\s*Türkçe Yama İndir\s*$", "", ad).strip()
        if ad:
            sonuc.append((ad, "https://turkceyamali.com/"))
    return sonuc


def ayristir_hangartr(html_icerik):
    """hangartr.com/yamalar kart listesi: <strong>Oyun Adı</strong>."""
    sonuc = []
    for blok in re.findall(r'<div class="card-meta">(.*?)</div>', html_icerik, re.S):
        ad = re.search(r"<strong>([^<]+)</strong>", blok)
        if not ad:
            continue
        etiketler = re.sub(r"<[^>]+>", " ", blok)
        ucret = "Premium" if "PREMIUM" in etiketler.upper() else ""
        tam_ad = html_mod.unescape(ad.group(1)).strip()
        sonuc.append((tam_ad + (f" ({ucret})" if ucret else ""), "https://hangartr.com/yamalar"))
    return sonuc


def ayristir_turkyama(html_icerik):
    """turkyama.net kart başlıkları: 'X Türkçe Yama'. Kaldırma rehberi
    kartları ('X Türkçe Yamayı Kaldırma') eleme dışına alınır."""
    sonuc = []
    for baslik in re.findall(r'<h3 class="[^"]*ty-clamp[^"]*"[^>]*>(.*?)</h3>', html_icerik, re.S):
        ad = html_mod.unescape(re.sub(r"<[^>]+>", "", baslik)).strip()
        if re.search(r"Türkçe Yamayı Kaldırma\s*$", ad):
            continue
        ad = re.sub(r"\s*Türkçe Yama\s*$", "", ad).strip()
        if ad:
            sonuc.append((ad, "https://turkyama.net/"))
    return sonuc


def ayristir_bizimyama(html_icerik):
    """bizimyama.com oyun kartları: <a href="/oyun/slug">Oyun Adı</a>."""
    sonuc = []
    gorulen = set()
    for eslesme in re.findall(r'<a[^>]+href="(/oyun/[^"#]+)"[^>]*>(.{0,150}?)</a>', html_icerik, re.S):
        yol, icerik = eslesme
        metin = html_mod.unescape(re.sub(r"<[^>]+>", " ", icerik)).strip()
        if not metin or "yamaya git" in metin.lower() or len(metin) > 80:
            continue  # buton/ikon bağlantıları değil, asıl ad bağlantısı
        slug = yol[len("/oyun/"):]
        if slug in gorulen:
            continue
        gorulen.add(slug)
        sonuc.append((metin, "https://bizimyama.com" + yol))
    return sonuc


KAYNAKLAR = {
    "pcgw": ("PCGamingWiki — Türkçe fan çevirileri listesi",
             "https://www.pcgamingwiki.com/wiki/List_of_Turkish_fan_translations", ayristir_pcgw),
    "turkceyamali": ("Türkçeyamalı.com ana sayfası", "https://turkceyamali.com/", ayristir_turkceyamali),
    "hangartr": ("HangarTR yama listesi", "https://hangartr.com/yamalar", ayristir_hangartr),
    "turkyama": ("Türkyama.net ana sayfası", "https://turkyama.net/", ayristir_turkyama),
    "bizimyama": ("BizimYama.com oyun kartları", "https://bizimyama.com/", ayristir_bizimyama),
}


# ---------------------------------------------------------------------------
# Ana akış
# ---------------------------------------------------------------------------

def katalog_adlari():
    """Katalogdaki oyun adlarını (normalize) ve orijinallerini döndür."""
    veri = json.loads(KATALOG_YOLU.read_text(encoding="utf-8"))
    return [(o["ad"], normalize(o["ad"])) for o in veri.get("oyunlar", [])]


def tara(kaynak_adlari):
    adaylar = {}   # normalize ad -> {orijinal, kaynaklar:set, baglanti}
    kataloakta = {}  # normalize ad -> orijinal ad
    hatalar = []
    katalog = katalog_adlari()

    for anahtar in kaynak_adlari:
        baslik, url, ayristirici = KAYNAKLAR[anahtar]
        try:
            ham = sayfa_indir(url)
            kayitlar = ayristirici(ham)
        except Exception as hata:  # noqa: BLE001 — kaynak hatası rapora yazılır, akış durmaz
            hatalar.append((anahtar, baslik, url, f"{type(hata).__name__}: {hata}"))
            continue

        for ad, baglanti in kayitlar:
            ad = ad.replace("™", "").replace("®", "").strip()
            norm = normalize(ad)
            if not norm:
                continue
            eslesti = next(((orijinal, n2) for orijinal, n2 in katalog if ayni_mi(norm, n2)), None)
            if eslesti:
                kataloakta.setdefault(eslesti[1], eslesti[0])
                continue
            kayit = adaylar.setdefault(norm, {"orijinal": ad, "kaynaklar": set(), "baglanti": baglanti})
            kayit["kaynaklar"].add(anahtar)

    return adaylar, kataloakta, hatalar


def rapor_yaz(adaylar, kataloakta, hatalar, kaynak_adlari, cikti):
    bugun = date.today().strftime("%d.%m.%Y")
    satirlar = [
        "# Aday Oyunlar — Otomatik Kaynak Taraması",
        "",
        f"Tarih: {bugun} · Üreten: `katalog/tarama.py` (YOL_HARITASI.md Faz 2, madde 1)",
        "Taranan kaynaklar: " + ", ".join(KAYNAKLAR[k][0] for k in kaynak_adlari),
        "",
        "**Nasıl okunur:** Bu dosya `katalog/tarama.py` tarafından otomatik üretilir. "
        "'Aday' bölümündeki oyunlar kaynak sitelerde var ama katalogda YOK. "
        "Ramazan seçer, seçilenler mevcut ADAY_*.md akışıyla doğrulanıp kataloğa eklenir; "
        "eklenince bir sonraki taramada 'Katalogda zaten var' bölümüne geçer.",
        "",
        "> **Uyarı:** Kaynak siteler resmî Türkçeli oyunları da listeler (ör. Baldur's Gate 3). "
        "Aday doğrularken ilk adım her zaman Steam sayfasında resmî Türkçe kontrolüdür "
        "(katalog kuralı: yalnızca `resmi_turkce: false` oyunlar eklenir).",
        "",
        f"## Aday — katalogda yok ({len(adaylar)} oyun)",
        "",
        "| # | Oyun | Kaynak(lar) | Bağlantı |",
        "|---|------|-------------|----------|",
    ]
    for i, (_, kayit) in enumerate(sorted(adaylar.items(), key=lambda x: (-len(x[1]["kaynaklar"]), x[0])), 1):
        kaynaklar = ", ".join(sorted(kayit["kaynaklar"]))
        satirlar.append(f"| {i} | {kayit['orijinal']} | {kaynaklar} | [sayfa]({kayit['baglanti']}) |")

    satirlar += [
        "",
        f"## Katalogda zaten var ({len(kataloakta)} oyun — eşleşenler)",
        "",
    ]
    for n2 in sorted(kataloakta):
        satirlar.append(f"- ✅ {kataloakta[n2]}")

    if hatalar:
        satirlar += ["", "## Kaynak hatası (bu turda taranamadı)", ""]
        for anahtar, baslik, url, mesaj in hatalar:
            satirlar.append(f"- **{anahtar}** — {baslik}: {mesaj}")

    satirlar.append("")
    cikti.write_text("\n".join(satirlar), encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description="Türkçe yama kaynaklarını tara, aday listesi üret.")
    parser.add_argument("--kaynak", help="Virgülle ayrılmış kaynak anahtarları (varsayılan: tümü)")
    parser.add_argument("--cikti", help=f"Çıktı dosyası (varsayılan: {VARSAYILAN_CIKTI.relative_to(KOK)})")
    args = parser.parse_args()

    if sys.stdout.encoding and sys.stdout.encoding.lower() != "utf-8":
        sys.stdout.reconfigure(encoding="utf-8", errors="replace")  # cp1254 konsolunda Türkçe karakter için

    kaynak_adlari = [k.strip() for k in args.kaynak.split(",")] if args.kaynak else list(KAYNAKLAR)
    bilinmeyen = [k for k in kaynak_adlari if k not in KAYNAKLAR]
    if bilinmeyen:
        parser.error(f"bilinmeyen kaynak(lar): {', '.join(bilinmeyen)} — geçerli olanlar: {', '.join(KAYNAKLAR)}")

    cikti = Path(args.cikti) if args.cikti else VARSAYILAN_CIKTI
    print(f"{len(kaynak_adlari)} kaynak taranıyor...")
    adaylar, kataloakta, hatalar = tara(kaynak_adlari)
    rapor_yaz(adaylar, kataloakta, hatalar, kaynak_adlari, cikti)

    print(f"Bitti: {len(adaylar)} aday (katalogda yok), {len(kataloakta)} oyun katalogda zaten vardı.")
    if hatalar:
        print(f"{len(hatalar)} kaynak hata verdi — ayrıntı rapor dosyasında.")
    print(f"Rapor: {cikti.relative_to(KOK)}")


if __name__ == "__main__":
    main()