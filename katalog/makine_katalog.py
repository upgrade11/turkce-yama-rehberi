#!/usr/bin/env python3
"""Makine Çeviri kurulum blokları üretir (Faz 6d-A).

Girdiler (hepsi yerel, ağ erişimi yok — tekrarlanabilirlik için):
    veri/makine-api/*.json          oyun başına API meta verisi (installMethod, dataUrl...)
    veri/makine-paketler/manifest.json  makine_indir.py'nin yazdığı indirme kaydı (boyut/checksum)
    katalog/katalog.json            yama eşleştirmesi (steam_appid -> yama_id) için

Çıktı:
    katalog/makine-kurulumlar.json  birleştirilmeye hazır kurulum blokları + link-only listesi
    (6d-B bu dosyayı katalog.json'a işleyecek; denetle.py de o aşamada güncellenecek.)

Kurallar (17 Ara kararı):
    - Kurulabilir türler: direct, overlay, script (adımları desteklenen action'larla).
      adimlar boşsa "paketteki her şey üstüne yazılır" (akis.rs davranışı).
    - Link-only bırakılanlar: installer, forge_inject, d2r_mod ve tipi boş olanlar
      (bilinmeyen tür — bilgi uydurmayız; API verisi bulunca yeniden denenecek).
    - Desteklenmeyen action/adım alanı görürse o oyun da link-only olur + rapora yazılır.

Kullanım:
    python katalog/makine_katalog.py                 # üret + rapor yaz (katalog.json'a DOKUNMAZ)
    python katalog/makine_katalog.py --birlestir     # üret + kurulum bloklarını katalog.json'a işle (6d-B)
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

KOK = Path(__file__).resolve().parent.parent
API_KLASORU = KOK / "veri" / "makine-api"
MANIFEST = KOK / "veri" / "makine-paketler" / "manifest.json"
KATALOG = KOK / "katalog" / "katalog.json"
CIKTI = KOK / "katalog" / "makine-kurulumlar.json"

EKIP_ID = "makine-ceviri"
IZIN_TARIHI = "2026-12-17"  # CDN'den doğrudan çekme kararı (YOL_HARITASI Faz 6)

KURULABILIR_TURLER = {"direct", "overlay", "script"}
DESTEK_ACTION = {
    "copy", "copyDir", "overlay", "delete", "run",
    "installFont", "setSteamLanguage", "rename", "copyToDesktop",
}
ADIM_ALANLARI = {"action", "src", "dest", "exe", "fallback", "args", "work_dir", "language"}
SHA_DESEN = re.compile(r"^[0-9a-f]{64}$")


def sha_ayikla(deger: str | None) -> str | None:
    """'sha256:<hex>' veya düz hex -> yalnız hex; geçersizse None."""
    if not deger:
        return None
    hex_str = deger.split(":", 1)[1] if deger.startswith("sha256:") else deger
    return hex_str if SHA_DESEN.match(hex_str) else None


def adimlari_donustur(steps: list) -> tuple[list, str | None]:
    """API adımlarını Rust MakineAdimi alanlarına çevir. Hata varsa (None, sebep)."""
    sonuc = []
    for s in steps:
        action = s.get("action")
        if not action:
            return [], "adımda 'action' yok"
        if action not in DESTEK_ACTION:
            return [], f"desteklenmeyen action: {action}"
        adim: dict = {"action": action}
        for alan in ADIM_ALANLARI - {"action"}:
            if alan in s and s[alan] is not None:
                adim[alan] = s[alan]
        sonuc.append(adim)
    return sonuc, None


def birlestir(kurulumlar: list) -> tuple[int, list]:
    """Kurulum bloklarını katalog.json'daki yamalara işler (6d-B). Yinelebilir:
    aynı blok yeniden yazılır. Sadece 'kurulum' alanına dokunur."""
    from datetime import date
    veri = json.loads(KATALOG.read_text(encoding="utf-8"))
    by_id = {y["id"]: y for y in veri["yamalar"]}
    eklenen, atlanan = 0, []
    for k in kurulumlar:
        y = by_id.get(k["yama_id"])
        if y is None:
            atlanan.append(k["yama_id"])
            continue
        y["kurulum"] = k["kurulum"]
        eklenen += 1
    veri["katalog_tarihi"] = date.today().isoformat()
    # katalog.json biçimi: girinti 1 boşluk, çok satırlı diziler (dosyanın mevcut stili).
    with open(KATALOG, "w", encoding="utf-8", newline="\n") as f:
        f.write(json.dumps(veri, ensure_ascii=False, indent=1) + "\n")
    return eklenen, atlanan


def main() -> int:
    if not API_KLASORU.is_dir():
        print(f"HATA: {API_KLASORU} yok.", file=sys.stderr)
        return 1
    manifest = json.loads(MANIFEST.read_text(encoding="utf-8")) if MANIFEST.exists() else {}
    katalog = json.loads(KATALOG.read_text(encoding="utf-8"))

    # steam_appid -> (oyun_id, yama_id) : yalnızca Makine Çeviri ekibinin yamaları.
    oyun_ad = {o["id"]: o for o in katalog["oyunlar"]}
    eslesme: dict[str, tuple[str, str]] = {}
    for y in katalog["yamalar"]:
        if y.get("ekip_id") != EKIP_ID:
            continue
        appid = oyun_ad.get(y["oyun_id"], {}).get("steam_appid")
        if appid is not None:
            eslesme[str(appid)] = (y["oyun_id"], y["id"])

    kurulumlar, link_only, eslesmeyen = [], [], []
    for dosya in sorted(API_KLASORU.glob("*.json")):
        appid = dosya.stem
        d = json.loads(dosya.read_text(encoding="utf-8"))
        ad = d.get("gameName", appid)
        if appid not in eslesme:
            eslesmeyen.append((appid, ad))
            continue

        oyun_id, yama_id = eslesme[appid]
        im = d.get("installMethod") or {}
        tur = (im.get("type") or "").strip()
        steps = im.get("steps") or []

        # 1) Tür kurulabilir mi?
        if not tur:
            link_only.append({"yama_id": yama_id, "oyun": ad, "sebep": "tip bilgisi yok (API'de boş)"})
            continue
        if tur not in KURULABILIR_TURLER:
            link_only.append({"yama_id": yama_id, "oyun": ad, "sebep": f"tip: {tur}"})
            continue

        # 2) Adımlar destekleniyor mu?
        adimlar, hata = adimlari_donustur(steps)
        if hata:
            link_only.append({"yama_id": yama_id, "oyun": ad, "sebep": hata})
            continue

        # 3) Dosya bilgisi: MANIFEST esas (indirme anında doğrulanmış); detay API önbelleği
        #    bayıyor olabilir (17 Ara: 1971870'de kanıtlandı — CDN manifest sha'sını doğruladı).
        m = manifest.get(appid)
        if not m:
            link_only.append({"yama_id": yama_id, "oyun": ad, "sebep": "manifest'te yok (paket doğrulanmamış)"})
            continue
        url = m.get("dataUrl") or d.get("dataUrl")
        sha = sha_ayikla(m.get("checksum")) or sha_ayikla(d.get("compressedChecksum"))
        boyut = m.get("boyut") if isinstance(m.get("boyut"), int) else d.get("compressedSize")
        if not (url and sha and isinstance(boyut, int)):
            link_only.append({"yama_id": yama_id, "oyun": ad, "sebep": "dosya bilgisi eksik (url/sha/boyut)"})
            continue

        kurulumlar.append({
            "steam_appid": int(appid),
            "oyun_id": oyun_id,
            "yama_id": yama_id,
            "kurulum": {
                "tur": "makine",
                "izin_tarihi": IZIN_TARIHI,
                "dosya": {"url": url, "sha256": sha, "boyut": boyut},
                "hedef": {"kok": "oyun_klasoru", "kontrol_dosyasi": ""},
                "makine": {"tur": tur, "adimlar": adimlar},
            },
        })

    # newline="\n": Windows'ta write_text varsayılan olarak \r\n yazar; depo LF kullanıyor.
    with open(CIKTI, "w", encoding="utf-8", newline="\n") as f:
        f.write(
            json.dumps(
                {
                    "aciklama": "Makine Çeviri kurulum blokları (6d-A çıktısı); 6d-B katalog.json'a işleyecek.",
                    "izin_tarihi": IZIN_TARIHI,
                    "kurulumlar": kurulumlar,
                    "link_only": link_only,
                },
                ensure_ascii=False, indent=2,
            ) + "\n"
        )

    # Kalıcı doğrulama: her kurulabilir kayıt manifest ile birebir uyuşmalı.
    # (Detay API önbelleğinin bayat olduğu 17 Ara'da kanıtlandı; manifest esas.)
    uyumsuz = []
    for k in kurulumlar:
        m = manifest.get(str(k["steam_appid"])) or {}
        if sha_ayikla(m.get("checksum")) != k["kurulum"]["dosya"]["sha256"]:
            uyumsuz.append((k["yama_id"], "sha256"))
        elif m.get("boyut") != k["kurulum"]["dosya"]["boyut"]:
            uyumsuz.append((k["yama_id"], "boyut"))
        elif m.get("dataUrl") and m["dataUrl"] != k["kurulum"]["dosya"]["url"]:
            uyumsuz.append((k["yama_id"], "url"))
    if uyumsuz:
        for yid, alan in uyumsuz:
            print(f"  MANIFEST UYUMSUZLUĞU: {yid} — {alan}", file=sys.stderr)
        return 2

    print(f"Kurulabilir: {len(kurulumlar)} | Link-only: {len(link_only)} | Katalogda eşleşmeyen API dosyası: {len(eslesmeyen)}")
    print("Manifest dogrulamasi: tum kurulabilir kayitlar uyusuyor (0 hata)")
    for x in link_only:
        print(f"  link-only: {x['yama_id']} — {x['sebep']}")
    for appid, ad in eslesmeyen:
        print(f"  eşleşmeyen: {appid} ({ad}) — katalogda makine-ceviri yaması/appid yok")
    print(f"Çıktı: {CIKTI.relative_to(KOK)}")

    if "--birlestir" in sys.argv:
        eklenen, atlanan = birlestir(kurulumlar)
        print(f"Birleştirme: {eklenen} yamaya kurulum bloğu işlendi (katalog.json güncellendi)")
        for yid in atlanan:
            print(f"  BİRLEŞTİRME ATLANDI: '{yid}' katalogda yok", file=sys.stderr)
        if atlanan:
            return 3
    return 0


if __name__ == "__main__":
    raise SystemExit(main())