#!/usr/bin/env python3
"""Makine Çeviri .makine paketlerini açar (Faz 6c prototipi).

Format: veri/MAKINE_FORMAT.md
- MKPK v1: [Magic "MKPK"][Version 0x01][Nonce 12B][AES-256-GCM ciphertext+tag], AAD=b"MKPK"
- MKPK v2: [Magic "MKPK"][Version 0x02][zstd(tar)] (şifresiz)
İç yük her iki durumda da zstd ile sıkıştırılmış tar arşividir.

Kullanım:
    python katalog/makine_ac.py veri/makine-paketler/1.makine --liste     # içerik listesi
    python katalog/makine_ac.py veri/makine-paketler/1.makine --cikti DIR # klasöre aç
"""

from __future__ import annotations

import argparse
import io
import sys
import tarfile
from pathlib import Path

try:
    from cryptography.hazmat.primitives.ciphers.aead import AESGCM
except ImportError:  # pragma: no cover
    AESGCM = None

try:
    import zstandard as zstd
except ImportError:  # pragma: no cover
    zstd = None

MAGIC = b"MKPK"
HEADER_SIZE = 17   # magic(4) + version(1) + nonce(12)
TAG_SIZE = 16


def yukle_anahtar(yol: Path) -> bytes:
    """makine-anahtar.txt (64 hex karakter) veya ham 32 bayt okur."""
    veri = yol.read_bytes().strip()
    if len(veri) == 64 and all(c in b"0123456789abcdefABCDEF" for c in veri):
        return bytes.fromhex(veri.decode())
    if len(veri) == 32:
        return veri
    raise SystemExit(f"Anahtar biçimi tanınmıyor: {yol}")


def coz(mkpk: bytes, anahtar: bytes | None) -> bytes:
    """MKPK kaplamasını çözer; düz zstd(tar) baytlarını döndürür."""
    if len(mkpk) < HEADER_SIZE + TAG_SIZE or mkpk[:4] != MAGIC:
        raise SystemExit("Geçersiz MKPK dosyası (imza/boyut)")
    surum = mkpk[4]
    if surum == 1:
        if anahtar is None:
            raise SystemExit("v1 paket için anahtar gerekli (--anahtar)")
        aesgcm = AESGCM(anahtar)
        ham = aesgcm.decrypt(mkpk[5:HEADER_SIZE], mkpk[HEADER_SIZE:], MAGIC)
    elif surum == 2:
        ham = mkpk[5:]
    else:
        raise SystemExit(f"Desteklenmeyen MKPK sürümü: {surum}")
    if not ham.startswith(b"\x28\xb5\x2f\xfd"):
        raise SystemExit("Çözülen veri zstd frame magic ile başlamıyor — anahtar yanlış olabilir")
    return ham


def tar_ac(ham_zstd: bytes) -> tarfile.TarFile:
    dcompressor = zstd.ZstdDecompressor()
    tar_bayt = dcompressor.decompress(ham_zstd, max_output_size=8 * 1024**3)
    return tarfile.open(fileobj=io.BytesIO(tar_bayt), mode="r:")


def guvenli_hedef(cikti: Path, uyelik_ad: str) -> Path | None:
    """Path traversal denetimi; güvenliyse hedef yol, değilse None."""
    kok = cikti.resolve()
    hedef = (kok / uyelik_ad).resolve()
    if hedef != kok and kok not in hedef.parents:
        return None
    return hedef


def ac(makine_yolu: Path, cikti: Path, anahtar: bytes | None) -> int:
    mkpk = makine_yolu.read_bytes()
    ham = coz(mkpk, anahtar)
    sayac = 0
    with tar_ac(ham) as tar:
        for uyelik in tar.getmembers():
            hedef = guvenli_hedef(cikti, uyelik.name)
            if hedef is None:
                print(f"ATLANDI (güvenlik): {uyelik.name}")
                continue
            if uyelik.issym() or uyelik.islnk():
                continue  # sembolik bağlar kopyalanmıyor (Windows uyumu)
            tar.extract(uyelik, path=cikti, filter="data")
            sayac += 1
    return sayac


def main() -> None:
    parser = argparse.ArgumentParser(description=".makine paket açma aracı")
    parser.add_argument("paket", type=Path)
    parser.add_argument("--cikti", type=Path, help="Çıkış klasörü (varsayılan: yanına _ac)")
    parser.add_argument("--liste", action="store_true", help="Sadece içerik listesini yazdır")
    parser.add_argument("--anahtar", type=Path, default=Path(__file__).resolve().parent.parent / "veri" / "makine-anahtar.txt")
    args = parser.parse_args()

    mkpk = args.paket.read_bytes()
    surum = mkpk[4] if len(mkpk) > 4 else None
    anahtar = yukle_anahtar(args.anahtar) if (surum == 1 and args.anahtar.exists()) else None
    ham = coz(mkpk, anahtar)

    with tar_ac(ham) as tar:
        uyelikler = tar.getmembers()
        if args.liste:
            for u in uyelikler:
                tur = "D" if u.isdir() else str(u.size)
                print(f"{tur:>10}  {u.name}")
            print(f"\nToplam {len(uyelikler)} kayıt, MKPK v{surum}, tar boyutu: "
                  f"{sum(u.size for u in uyelikler if not u.isdir()):,} bayt")
            return
        cikti = args.cikti or args.paket.with_name(args.paket.stem + "_ac")
        cikti.mkdir(parents=True, exist_ok=True)
        sayac = ac(args.paket, cikti, anahtar)
    print(f"Açıldı: {sayac} dosya -> {cikti}")


if __name__ == "__main__":
    sys.exit(main())