#!/usr/bin/env python3
r"""Yama paketleme aracı: kaynak klasörü → dağıtıma hazır .zip + katalog girdisi.

Kullanım:  python paketle.py <kaynak_klasor> <cikti_zip> [--haric DESEN]...
  --haric : dışlanacak dosya deseni (fnmatch, yinelenabilir). Örnek: --haric "*.url"

Kurallar (KURMA_PLANI.md §2 ile uyumlu):
- Zip içi yollar '/' ile ayrılır; her parçanın SONU nokta/boşluk olamaz (Windows kuralı),
  parça başına fazla nokta/boşluk kırpılır.
- Windows'a ayrılmış adlar (CON, NUL…) ve geçersiz karakterler (\:*?"<>| ve kontrol) hata verir.
- ÇIKTI BELİRLEYİCİDİR: sabit zaman damgası (1980-01-01) + sıralı girdiler kullanılır;
  aynı kaynak iki kez paketlenirse aynı SHA-256 çıkar → katalog sha'sı güvenle kilitlenebilir.
- stdout'a JSON yazılır: {zip, boyut, sha256, dosya_sayisi, dosyalar}. Bu değerleri
  katalog.json'daki yamanın "kurulum.dosya" alanına yapıştırın.

Örnek (Mafia II DE pilotu):
  python paketle.py "../mafia_extract/Mafia II Definitive Edition" \
      "../paketler/mafia-ii-definitive-edition-turkce-yama-v1.0.zip" --haric "*.url"
"""
import argparse
import fnmatch
import hashlib
import json
import sys
import zipfile
from pathlib import Path

AYRILMIS = {"con", "prn", "aux", "nul", *(f"com{i}" for i in range(1, 10)), *(f"lpt{i}" for i in range(1, 10))}
GECERSIZ_KARAKTERLER = set('\\:*?"<>|') | {chr(c) for c in range(32)}


def parca_duzelt(parca: str) -> str:
    """Windows uyumu için parça adını düzeltir; düzeltilmezse hata verir."""
    duz = parca.strip(". ")
    if not duz:
        raise ValueError(f"Geçersiz yol parçası: '{parca}'")
    if any(c in GECERSIZ_KARAKTERLER for c in duz):
        raise ValueError(f"'{duz}' geçersiz karakter içeriyor (\\:*?\"<>| ve kontrol karakterleri yasak)")
    if duz.split(".")[0].lower() in AYRILMIS:
        raise ValueError(f"'{duz}' Windows'a ayrılmış bir ad")
    return duz


def topla(kaynak: Path, haricler: list[str]) -> list[tuple[str, Path]]:
    """Kaynak klasördeki (dışlananlar hariç) tüm dosyaları [(zip_yolu, disk_yolu)] olarak toplar."""
    sonuc = []
    for yol in sorted(kaynak.rglob("*")):
        if not yol.is_file():
            continue
        goreli = yol.relative_to(kaynak).as_posix()
        parcalar = [parca_duzelt(p) for p in goreli.split("/")]
        zip_yolu = "/".join(parcalar)
        if any(fnmatch.fnmatch(zip_yolu, h) or fnmatch.fnmatch(yol.name, h) for h in haricler):
            continue
        sonuc.append((zip_yolu, yol))
    return sonuc


def paketle(kaynak: Path, cikti: Path, haricler: list[str]) -> dict:
    dosyalar = topla(kaynak, haricler)
    if not dosyalar:
        raise ValueError(f"{kaynak} içinde pakelenecek dosya yok (hepsi --haric ile mi dışlandı?)")
    cikti.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(cikti, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as z:
        for zip_yolu, disk_yolu in dosyalar:
            # Sabit zaman damgası → aynı içerik = aynı baytlar = aynı SHA-256.
            bilgi = zipfile.ZipInfo(zip_yolu, date_time=(1980, 1, 1, 0, 0, 0))
            bilgi.compress_type = zipfile.ZIP_DEFLATED
            with open(disk_yolu, "rb") as f:
                z.writestr(bilgi, f.read())
    ozet = hashlib.sha256(cikti.read_bytes()).hexdigest()
    return {
        "zip": str(cikti),
        "boyut": cikti.stat().st_size,
        "sha256": ozet,
        "dosya_sayisi": len(dosyalar),
        "dosyalar": [ad for ad, _ in dosyalar],
    }


def main() -> int:
    p = argparse.ArgumentParser(description="Yama klasörünü dağıtıma hazır zip'e paketler.")
    p.add_argument("kaynak", type=Path)
    p.add_argument("cikti", type=Path)
    p.add_argument("--haric", action="append", default=[], metavar="DESEN",
                   help="dışlanacak dosya deseni (yinelenabilir), ör. '*.url'")
    a = p.parse_args()
    if not a.kaynak.is_dir():
        print(f"HATA: kaynak klasör yok: {a.kaynak}", file=sys.stderr)
        return 1
    try:
        sonuc = paketle(a.kaynak, a.cikti, a.haric)
    except ValueError as e:
        print(f"HATA: {e}", file=sys.stderr)
        return 1
    print(json.dumps(sonuc, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    sys.exit(main())