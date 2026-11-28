"""Kötü niyetli / sorunlu test zip dosyaları üretir (K10).

Kullanım:
    python kotu_zip_uret.py <çıktı_klasörü>

Üretilen zip'ler test amaçlıdır; zip_plan.rs'in reddetmesi beklenen durumları içerir.
Çıktı klasörü depoya eklenmemelidir (bkz. .gitignore). Betik hiçbir zip'i açmaz,
yalnızca oluşturur.
"""

import os
import stat
import sys
import zipfile

# Bir zip girdisi için dosya adı ve isteğe bağlı Unix izin/symlink biti
SYMLINK_MODU = (stat.S_IFLNK | 0o777) << 16


def girdi_ekle(zf, ad, veri=b"x", symlink=False):
    bilgi = zipfile.ZipInfo(ad)
    bilgi.compress_type = zipfile.ZIP_DEFLATED
    if symlink:
        bilgi.external_attr = SYMLINK_MODU
    zf.writestr(bilgi, veri)


def zip_yaz(klasor, ad, girdiler):
    yol = os.path.join(klasor, ad + ".zip")
    with zipfile.ZipFile(yol, "w") as zf:
        for g in girdiler:
            if isinstance(g, tuple):
                girdi_ekle(zf, *g)
            else:
                girdi_ekle(zf, g)
    return yol


def vakalar():
    """(zip adı, girdi listesi) çiftleri. Her biri belirli bir kuralı sınar."""
    v = []
    # Zip slip ve yol kaçışları
    v.append(("01_zip_slip_yukari", ["../dis.exe"]))
    v.append(("02_zip_slip_derin", ["a/../../dis.dll"]))
    v.append(("03_ters_egik_kacis", ["..\\dis.exe"]))
    v.append(("04_mutlak_yol", ["/etc/passwd.dll"]))
    v.append(("05_surucu_harfi", ["C:\\Windows\\evil.exe"]))
    v.append(("06_unc_yolu", ["\\\\sunucu\\pay\\evil.exe"]))
    # Windows'a özgü adlar
    v.append(("07_windows_ozel_ad", ["CON.exe"]))
    v.append(("08_nul_ad", ["klasor/NUL.dll"]))
    v.append(("09_sonda_nokta", ["oyun.exe."]))
    v.append(("10_sonda_bosluk", ["oyun.exe "]))
    v.append(("11_ads_iki_nokta", ["oyun.exe:gizli"]))
    # Yasak / riskli uzantılar
    v.append(("12_msi_yasak", ["kurulum.msi"]))
    v.append(("13_lnk_yasak", ["kisayol.lnk"]))
    v.append(("14_bat_izinli_degil_kok", ["calistir.bat.exe"]))
    v.append(("15_cift_uzanti", ["oyun.txt.exe"]))
    v.append(("16_izinsiz_uzanti_yama", ["belge.pdf"]))
    # Açık izin isteyen kod dosyaları (izinli_uzantilar boşken reddedilmeli)
    v.append(("24_asi_izinsiz", ["yama.asi"]))
    v.append(("25_js_izinsiz", ["js/eklenti.js"]))
    v.append(("26_jar_izinsiz", ["mod.jar"]))
    # İzinle bile reddedilmeli
    v.append(("27_surucu_sys", ["surucu.sys"]))
    v.append(("28_activex_ocx", ["denetim.ocx"]))
    # Symlink
    v.append(("17_symlink", [("link.dll", b"../../../hedef", True)]))
    v.append(("18_klasor_symlinki", [("klasor_link", b"C:\\", True), "klasor_link/x.dll"]))
    # Yol uzunluğu ve tekrar eden girdi
    v.append(("19_cok_uzun_yol", ["k/" + "a" * 250 + ".dll"]))
    v.append(("20_ayni_ad_iki_kez", ["ayni.dll", "ayni.dll"]))
    # Sıkıştırma bombası: 200 MB sıfır, oran çok yüksek
    v.append(("21_bomba_orani", [("bomba.dll", b"\0" * (200 * 1024 * 1024))]))
    # Girdi sayısı sınırı (20.000 üstü)
    v.append(("22_cok_girdi", ["f%05d.dll" % i for i in range(20001)]))
    # Boş arşiv
    v.append(("23_bos_arsiv", []))
    # Normal yama (karşılaştırma için): izinli_uzantilar [".dll"] ile kabul edilmeli
    v.append(("00_normal_yama", ["oyun/yama.dll", "oyun/metin.txt"]))
    return v


def main():
    if len(sys.argv) != 2:
        print(__doc__)
        return 2
    klasor = sys.argv[1]
    os.makedirs(klasor, exist_ok=True)
    for ad, girdiler in vakalar():
        yol = zip_yaz(klasor, ad, girdiler)
        print(f"{os.path.getsize(yol):>12}  {yol}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
