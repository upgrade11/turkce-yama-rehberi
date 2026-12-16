#!/usr/bin/env python3
"""Makine Çeviri paketlerini CDN'den indirir (Faz 6b).

Kaynak: https://cdn.makineceviri.org/assets/index.json
Paketler: index.json içindeki her oyun için `dataUrl` (biçimi değişken olabilir,
bu yüzden kalıp kurmayız, doğrudan dataUrl kullanılır).

Yerel adlandırma: {steamAppId}.makine — kararlı isim; dataUrl'deki checksum ekli
adlar değişse bile yerel dosya adı değişmez. İndirilen her paket için hedef
klasöre `manifest.json` yazılır (appid -> dataUrl/boyut/checksum/sürüm).

Doğrulama: boyut + sha256 (index.json'daki `checksum` alanı, "sha256:<hex>").
Kesintiye dayanıklılık: yarım indirme `.part` dosyasında tutulur ve Range
istemleriyle kaldığı yerden devam eder; ağ hatalarında üstel geri çekilme ile
yeniden denenir. Boyut/sha256 uyuşmazlığında dosya silinip bir kez daha indirilir.

Kullanım:
    python katalog/makine_indir.py                      # tüm paketler (varsayılan hedef: veri/makine-paketler)
    python katalog/makine_indir.py --uygula 2630        # tek paket (test)
    python katalog/makine_indir.py --ornek 5            # ilk 5 paket (hızlı test)
    python katalog/makine_indir.py --zorla              # doğrulaması geçenleri de yeniden indir
"""

from __future__ import annotations

import argparse
import hashlib
import json
import sys
import time
import urllib.error
import urllib.request
from concurrent.futures import ThreadPoolExecutor, as_completed
from pathlib import Path

KOK = Path(__file__).resolve().parent.parent
VARSAYILAN_HEDEF = KOK / "veri" / "makine-paketler"
INDEX_URL = "https://cdn.makineceviri.org/assets/index.json"
USER_AGENT = "turkce-yama/1.0 (makine_indir.py)"
DENEME_SAYISI = 5


def log(mesaj: str) -> None:
    print(mesaj, flush=True)


def sha256_dosya(yol: Path) -> str:
    h = hashlib.sha256()
    with open(yol, "rb") as f:
        while True:
            parca = f.read(1 << 20)
            if not parca:
                break
            h.update(parca)
    return h.hexdigest()


def index_getir() -> dict:
    log(f"Katalog indiriliyor: {INDEX_URL}")
    istek = urllib.request.Request(INDEX_URL, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(istek, timeout=60) as yanit:
        veri = json.loads(yanit.read().decode("utf-8"))
    paketler = veri.get("packages", {})
    log(f"Katalogda {len(paketler)} paket var (sürüm {veri.get('version')}).")
    return paketler


def beklenen_sha256(checksum: str) -> str | None:
    if checksum.startswith("sha256:"):
        return checksum[len("sha256:"):]
    return None


def paket_indir(app_id: str, bilgi: dict, hedef: Path, zorla: bool = False) -> tuple[str, bool, str]:
    """Tek paketi indirir. Dönüş: (app_id, tamam_mi, mesaj)."""
    url = bilgi.get("dataUrl")
    if not url:
        return app_id, False, "dataUrl yok"
    beklenen_boyut = int(bilgi.get("size", 0))
    beklenen_sha = beklenen_sha256(bilgi.get("checksum", ""))
    yerel = hedef / f"{app_id}.makine"
    part = hedef / f"{app_id}.makine.part"

    # Zaten indirilmiş ve doğrulanmışsa atla.
    if yerel.exists() and not zorla:
        boyut = yerel.stat().st_size
        if beklenen_boyut and boyut != beklenen_boyut:
            log(f"[{app_id}] Boyut uyuşmuyor ({boyut} != {beklenen_boyut}); yeniden indiriliyor.")
        elif beklenen_sha and sha256_dosya(yerel) != beklenen_sha:
            log(f"[{app_id}] SHA256 uyuşmuyor; yeniden indiriliyor.")
        else:
            return app_id, True, "zaten var"

    son_hata = "?"
    for deneme in range(1, DENEME_SAYISI + 1):
        try:
            baslangic = part.stat().st_size if part.exists() else 0
            # Yarım dosya beklenen boyuttan büyükse bozulmuş sayılır.
            if beklenen_boyut and baslangic > beklenen_boyut:
                part.unlink(missing_ok=True)
                baslangic = 0
            istek = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
            if baslangic:
                istek.add_header("Range", f"bytes={baslangic}-")
            with urllib.request.urlopen(istek, timeout=120) as yanit:
                devam = yanit.status == 206 and baslangic > 0
                if not devam:
                    # Sunucu Range desteklemiyorsa baştan yaz.
                    part.unlink(missing_ok=True)
                    baslangic = 0
                with open(part, "ab" if devam else "wb") as f:
                    while True:
                        parca = yanit.read(1 << 20)
                        if not parca:
                            break
                        f.write(parca)
            # Boyut doğrulaması.
            gercek_boyut = part.stat().st_size
            if beklenen_boyut and gercek_boyut != beklenen_boyut:
                son_hata = f"boyut uyuşmadı ({gercek_boyut} != {beklenen_boyut})"
                log(f"[{app_id}] Deneme {deneme}: {son_hata}; .part korunuyor, devam edilecek.")
                time.sleep(min(2 ** deneme, 30))
                continue
            # SHA256 doğrulaması.
            if beklenen_sha:
                gercek_sha = sha256_dosya(part)
                if gercek_sha != beklenen_sha:
                    son_hata = "sha256 uyuşmadı"
                    log(f"[{app_id}] Deneme {deneme}: {son_hata}; .part siliniyor, baştan indirilecek.")
                    part.unlink(missing_ok=True)
                    time.sleep(min(2 ** deneme, 30))
                    continue
            part.replace(yerel)
            return app_id, True, f"indirildi ({gercek_boyut:,} bayt)"
        except (urllib.error.URLError, urllib.error.HTTPError, TimeoutError, OSError) as hata:
            son_hata = str(hata)
            bekle = min(2 ** deneme, 30)
            log(f"[{app_id}] Deneme {deneme} başarısız: {son_hata}; {bekle} sn sonra tekrar.")
            time.sleep(bekle)
    return app_id, False, f"başarısız: {son_hata}"


def manifest_yaz(hedef: Path, manifest: dict) -> None:
    gecici = hedef / "manifest.json.tmp"
    with open(gecici, "w", encoding="utf-8") as f:
        json.dump(manifest, f, ensure_ascii=False, indent=1, sort_keys=True)
    gecici.replace(hedef / "manifest.json")


def manifest_oku(hedef: Path) -> dict:
    yol = hedef / "manifest.json"
    if yol.exists():
        try:
            return json.loads(yol.read_text(encoding="utf-8"))
        except (json.JSONDecodeError, OSError):
            pass
    return {}


def main() -> int:
    ayrac = argparse.ArgumentParser(description="Makine Çeviri paketlerini CDN'den indirir.")
    ayrac.add_argument("--hedef", type=Path, default=VARSAYILAN_HEDEF, help="İndirme klasörü")
    ayrac.add_argument("--uygula", help="Yalnız bu Steam app id'sini indir (test)")
    ayrac.add_argument("--ornek", type=int, help="İlk N paketi indir (hızlı test)")
    ayrac.add_argument("--zorla", action="store_true", help="Doğrulanmış dosyaları da yeniden indir")
    ayrac.add_argument("--es-zamanlilik", type=int, default=4, help="Eşzamanlı indirme sayısı")
    args = ayrac.parse_args()

    hedef: Path = args.hedef
    hedef.mkdir(parents=True, exist_ok=True)

    try:
        paketler = index_getir()
    except Exception as hata:  # noqa: BLE001
        log(f"Katalog alınamadı: {hata}")
        return 1

    if args.uygula:
        if args.uygula not in paketler:
            log(f"app id {args.uygula} katalogda yok.")
            return 1
        secilen = {args.uygula: paketler[args.uygula]}
    else:
        secilen = dict(sorted(paketler.items(), key=lambda x: int(x[0]) if x[0].isdigit() else 0))
        if args.ornek:
            secilen = dict(list(secilen.items())[: args.ornek])

    manifest = manifest_oku(hedef)
    toplam = len(secilen)
    log(f"{toplam} paket indirilecek, hedef: {hedef}")

    baslangic = time.time()
    tamam = 0
    hatali: list[str] = []
    with ThreadPoolExecutor(max_workers=max(1, args.es_zamanlilik)) as havuz:
        isler = {havuz.submit(paket_indir, app_id, bilgi, hedef, args.zorla): app_id
                 for app_id, bilgi in secilen.items()}
        for isle in as_completed(isler):
            app_id, basarili, mesaj = isle.result()
            if basarili:
                tamam += 1
                bilgi = secilen[app_id]
                manifest[app_id] = {
                    "dataUrl": bilgi.get("dataUrl"),
                    "ad": bilgi.get("name") or bilgi.get("dirName"),
                    "surum": bilgi.get("v"),
                    "boyut": bilgi.get("size"),
                    "acilmisBoyut": bilgi.get("sizeBytes"),
                    "checksum": bilgi.get("checksum"),
                }
                manifest_yaz(hedef, manifest)
            else:
                hatali.append(app_id)
                log(f"[{app_id}] HATA — {mesaj}")
            log(f"İlerleme: {tamam + len(hatali)}/{toplam} (hata: {len(hatali)})")

    sure = time.time() - baslangic
    log(f"Bitti: {tamam}/{toplam} paket, {sure / 60:.1f} dakika.")
    if hatali:
        log("Başarısız olanlar: " + ", ".join(hatali))
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())