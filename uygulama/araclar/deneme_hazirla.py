"""RDR2 yerel yama denemesi için zip ve ayar dosyası hazırlar (yalnız geliştirme derlemesi okur).

Kullanım:
    python -I deneme_hazirla.py <yama_klasörü> [çıktı_klasörü]

Varsayılan çıktı: %TEMP%\\turkce-yama-deneme. Yama dosyaları yalnızca okunup zip'lenir, çalıştırılmaz.
Çıktı depoya eklenmez.
"""

import hashlib
import json
import os
import sys
import tempfile
import zipfile

DOSYALAR = ["dinput8.dll", "RDR2-TR-CriminaL-Deftones.asi", "RDR2-TR-CriminaL-Defto.font"]


def main():
    if len(sys.argv) not in (2, 3):
        print(__doc__)
        return 2
    kaynak = sys.argv[1]
    cikti = sys.argv[2] if len(sys.argv) == 3 else os.path.join(tempfile.gettempdir(), "turkce-yama-deneme")
    eksik = [a for a in DOSYALAR if not os.path.isfile(os.path.join(kaynak, a))]
    if eksik:
        print("Eksik dosya:", ", ".join(eksik))
        return 1
    os.makedirs(cikti, exist_ok=True)
    zip_yolu = os.path.abspath(os.path.join(cikti, "deneme.zip"))
    with zipfile.ZipFile(zip_yolu, "w", zipfile.ZIP_DEFLATED) as z:
        for ad in DOSYALAR:
            z.write(os.path.join(kaynak, ad), ad)
    with open(zip_yolu, "rb") as f:
        veri = f.read()
    ayar = {
        "oyun_id": "red-dead-redemption-2",
        "zip": zip_yolu,
        "sha256": hashlib.sha256(veri).hexdigest(),
        "boyut": len(veri),
        "kontrol_dosyasi": "RDR2.exe",
        "izinli_uzantilar": [".dll", ".asi"],
        "notlar": [
            "Yalnız hikâye modunda deneyin; Red Dead Online'a girmeyin, BattlEye kapalı olsun.",
            "Oyun klasöründeki dinput8.dll ve aynı adlı eski yama dosyaları yedeklenip değiştirilir.",
        ],
    }
    ayar_yolu = os.path.join(cikti, "deneme.json")
    with open(ayar_yolu, "w", encoding="utf-8") as f:
        json.dump(ayar, f, ensure_ascii=False, indent=2)
    print("Hazır:", ayar_yolu)
    return 0


if __name__ == "__main__":
    sys.exit(main())
