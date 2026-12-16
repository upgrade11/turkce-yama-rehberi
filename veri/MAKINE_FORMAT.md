# `.makine` Formatı — Makine Çeviri Paket Yapısı

Kaynak inceleme: `github.com/MakineCeviri/Makine-Launcher` (AGPL-3.0, C++/Qt) + release binary analizi.
Tarih: 17 Aralık 2026 · Faz 6a çıktısı.

## 1) Dosya kaplaması (MKPK)

Her `.makine` dosyası **MKPK** imzalı bir kaplama taşır. İki sürüm var:

### MKPK v1 — şifreli (çeviri paketleri, `cdn.makineceviri.org/data/{steamAppId}.makine`)

```
Bayt ofseti  İçerik
0..3         Magic: "MKPK" (4 byte)
4            Version: 0x01
5..16        Nonce/IV: 12 byte (AES-GCM için rastgele, paket başına)
17..         Ciphertext + AuthTag (son 16 byte = GCM etiketi)
```

- Şifreleme: **AES-256-GCM**, AAD (associated data) = `b"MKPK"` (4 bayt).
- Çözüm: `plaintext = AESGCM(anahtar).decrypt(nonce=raw[5:17], ct_tag=raw[17:], aad=b"MKPK")`
- HEADER_SIZE = 17, TAG_SIZE = 16. Minimum boyut kontrolü: `size >= 17 + 16`.

### MKPK v2 — şifresiz (eklenti paketleri)

```
0..3   Magic: "MKPK"
4      Version: 0x02
5..    Düz zstd(tar) verisi (şifreleme YOK)
```

## 2) İç yük: tar + zstd

Çözülen ham veri, **zstd ile sıkıştırılmış bir tar arşividir** (sıkıştırma seviyesi 19).
Zstd frame magic'i `28 B5 2F FD` ile başlar — çözümü doğrulamanın en kolay yolu budur.

## 3) AES-256-GCM anahtarı

```
Hex: bea8f73c9e54c2b20707b6f9efa4127b66d1487092e757ef5fe5ee755ccbca33
```

- Kaynak: launcher binary içindeki `ENC_KEY[32]` dizisi + `generate_key_header.py` (dev dalı) mantığı.
- Türetilme: `ENC_KEY[i] = key[i] ^ key_mask(i)`; burada
  `key_mask(idx)`: `h = 0x7A3B9E1D ^ (idx*0x9E3779B9); h ^= h>>13; h *= 0x5BD1E995; h ^= h>>15; return h & 0xFF`
  (tüm işlemler 32-bit maskeli). Binary'de sabitler `6524356/6524372` ofsetlerinde.
- Repo'ya kopyası: `veri/makine-anahtar.txt` (yalnızca hex + satır sonu; Python `load_encryption_key` 64 hex karakter bekler).
- Doğrulandı: `1.makine` çözüldüğünde ilk baytlar `28 B5 2F FD` çıktı.

## 4) Kurulum adımları (InstallStep)

Paket içindeki manifest, sıralı bir adım listesi taşır (`package_catalog.hpp`, satır ~39).
Alanlar: `action`, `src` (paket klasörüne göreli), `dest` (oyun klasörüne göreli), `exe`, `args[]`,
`fallback`, `workDir` ("game" varsayılan / "package"), `language`.

| action | Ne yapar | Notlar |
|---|---|---|
| `copy` / `copyFile` | Tek dosyayı kopyalar (`src` → `dest`) | Hedef oyun klasörü dışına çıkamaz (path traversal denetimi) |
| `copyDir` | Klasör içeriğini özyinelemeli kopyalar | Hedefte aynı adla klasör oluşur |
| `run` | Bir exe çalıştırır (`exe`, `args`, `workDir`) | Genelde kurulum/derleyici betikleri; `fallback` exe denenir |
| `delete` | Oyun içindeki bir dosyayı siler (`dest`) | Yoksa sessiz geçer; hedef oyun klasörü dışına çıkamaz |
| `installFont` | `.ttf/.otf` fontları Windows kullanıcı font klasörüne kopyalar | **Sadece Windows**: `%LOCALAPPDATA%\Microsoft\Windows\Fonts`; journal'a `_font:<ad>` yazar (geri alma = dosyayı sil) |
| `setSteamLanguage` | Steam ACF dosyasındaki `"language"` değerini değiştirir | `appmanifest_<appid>.acf` düzenlenir; eski değer journal'a `_steamlang:<appid>:<eski>` olarak yazılır, geri alma eskiyi yazar |
| `copyToDesktop` | Dosyayı masaüstüne kopyalar (`%USERPROFILE%\Desktop`) | Genelde kısayol/başlatıcı senaryoları |
| `rename` | Oyun içinde dosyayı yeniden adlandırır | Journal'a `_rename:<eski>:<yeni>` yazar; geri alma ters çevirir |

Bilinmeyen action → soft error (kurulum durmaz, uyarı loglanır).

## 5) Yedekleme / geri alma (journal)

- Kopyalanan her dosya için önce hedef varsa yedek alınır (`FileBackupStorage`, patch_engine tarafı);
  `.bak/.bak2/.orig` uzantılı dosyalar kopyalama dışında tutulur.
- Journal kayıtları: `_font:<ad>` (sil), `_steamlang:<appid>:<eskiDil>` (geri yaz), `_rename:<eski>:<yeni>` (ters çevir).
- Geri alma sırası journal'ın tersidir; kopyalanan dosyalar yedekten geri konur, yenileri silinir.

## 6) İndirme akışı (referans: `translationdownloader.cpp`)

- CDN kataloğu: `https://cdn.makineceviri.org/assets/index.json`
  (`{"version":N,"totalPackages":200,"packages":{"<steamAppId>":{name,v,dirName,exe[],dataUrl,size,sizesBytes,checksum:"sha256:<hex>"}}}`)
- Yarım indirmeler `.part` dosyasında tutulur; HTTP `Range` istemleriyle kaldığı yerden devam eder.
- 1 saatten eski `.part` dosyaları atılır; diskte ~3x paket + 200 MB boş yer kontrol edilir.
- Doğrulama: boyut + sha256 (`checksum` alanı).

## 7) Bizim araçlarımız (Faz 6c/6e)

- İndirme: `katalog/makine_indir.py` → `veri/makine-paketler/{steamAppId}.makine` (+ `manifest.json`).
- Açma prototipi: `katalog/makine_ac.py` (Python; zstandard + cryptography).
- Üretim: `uygulama/src-tauri/src/kurulum/makine.rs` (Rust; aes-gcm + zstd + tar) — indir → çöz → adım çalıştır → yedek/geri al.