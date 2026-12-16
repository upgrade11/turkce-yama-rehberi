# Devir notu — Türkçe Yama Rehberi (2026-12-14)

Projeyi devralan kişi ya da yapay zekâ önce bu dosyayı okusun.

> **Önce `YOL_HARITASI.md` okunmalı:** ne yapıldı, ne yapılacak ve hangi iş hangi dosyada — tek rehber orada.

## 1) Proje ne
Windows masaüstü programı (Tauri 2: Rust + React/TypeScript). Bilgisayardaki oyunları bulur, hangi ekibin Türkçe yaması olduğunu gösterir, izinli yamayı tek tıkla kurar ve geri kaldırır. Yalnız resmî Türkçesi olmayan oyunlar hedeflenir.

- Klasör: `C:\AG_Local\turkce-yama`
- Depo: `github.com/upgrade11/turkce-yama-rehberi` (**public**, 16 Ara'da açıldı), dal `main`

## 2) Proje sahibiyle çalışma kuralları
- Proje sahibi Ramazan yazılımcı değil. Türkçe, sade, kısa ve dürüst anlatım; önce sonuç, tek öneri.
- Push, yayınlama, dosya silme ve ödeme gerektiren işler için önce onay alınır. Hesap, parola ve ödeme bilgisini kendisi girer.
- Gerçek oyun klasörüne kurulum denemesini kendisi yapar.
- Test geçmeden ve sonuç kontrol edilmeden "bitti" denmez.

## 3) Nerede kaldık
| Bölüm | Durum |
|---|---|
| v1 (tarama, katalog, arayüz, kurulum dosyası) | Bitti. 0.1.0 kurulup denendi |
| Tek tıkla kurma, K1–K10 (`KURMA_PLANI.md`) | Bitti, sürüm 0.3.0 |
| Gerçek oyunda deneme (RDR2) | Kur → oyun → kaldır sorunsuz; 3 dosya orijinaline döndü |
| Yayın | **v0.3.0 ve v0.4.0 yayınlandı** (GitHub Releases; son: 16 Ara — katalog düzeltme formu ile) |

14 Aralık 2026'da yeniden kontrol edildi: `cargo test` 164 geçti, `npm test` 26 geçti, `denetle.py` 0 hata. Katalog: 76 oyun, 8 ekip, 217 yama.

## 4) Yayından önce yapılacaklar (sırayla)
1. ~~**Katalog adresi yer tutucu.**~~ **Tamam (15 Ara):** `VARSAYILAN_ADRES` gerçek raw URL'e bağlandı; repo public yapıldı, program internetten listeyi güncelliyor.
2. **Dosya sunucusu ve alan adı yok.** `kurulum/indir.rs` → `IZINLI_ALANLAR` = `dosya.turkceyama.invalid`. Katalog şemasındaki desen aynı tutulmalı. Öneri Cloudflare R2 + kendi alan adı.
3. **İzinler kayıtlı değil.** Ramazan "izin işi tamam" dedi, ama katalogda hiçbir yamada `kurulum` alanı yok. Hangi ekip, hangi yama, hangi tarihte izin verdi: Ramazan'a sorulup `kurulum.izin_tarihi` (ve dosya bilgileri) yazılmalı. Yazılı izin olmadan dosya barındırılmaz.
4. Denemede kullanılan RDR2 yamasının ekibi (0xDeftones) katalogda yok; dağıtılacaksa ayrıca izin gerekir.
5. Gerçek sunucudan indirme hiç denenmedi; Program Files altındaki oyunda deneme de yapılmadı.
6. ~~0.3.0 `setup.exe` üretilmedi.~~ **Kısmen tamam:** v0.3.0 ve v0.4.0 paketleri üretildi, GitHub Releases'a yüklendi. VirusTotal'a yükleme yapılmadı (`uygulama/VIRUSTOTAL.md`; içindeki dosya adı hâlâ 0.1.0).
7. Açık karar: kod imzalama sertifikası (ücretli).

`veri/EKIP_MESAJI.md` eski bir taslaktır ve "dosya dağıtmıyoruz" der; barındırma isteniyorsa bu metin kullanılmamalı.

## 5) Bilinen sınırlar (bilerek açık)
- Kurulum kaydı (`kurulum.json`) bozulursa ya da oyun klasörü silinirse kaldırma yapılamaz.
- Kurulum sürerken pencere kapatılırsa uyarı yok; sonraki açılışta "Geri al" çıkar.
- Güncellemede yeni yama kurulamazsa oyun yamasız kalır.
- GitHub Actions otomatik denetimi kurulu ve çalışıyor: `.github/workflows/denetim.yml` (her push'ta; ilk run 16 Ara'da yeşil), `link-kontrolu.yml` (aylık, kırık link varsa Issue açar). Push için düz `git push origin main` yeterli (credential helper sadeleştirildi, token'a `workflow` yetkisi eklendi).
- Ekip düzeyinde izin takibi (`Ekip.izin_durumu`) 14 Aralık'ta katalogdan kaldırıldı; kurulabilirlik yalnızca yamadaki `kurulum` alanına bağlı.

## 6) Komutlar (PowerShell, proje kökünden)
```powershell
Set-Location uygulama; npm install; npm test; npm run tauri dev
```
```powershell
Set-Location uygulama\src-tauri; cargo test
```
```powershell
python katalog\denetle.py katalog\katalog.json
```
Kurulum dosyası: `uygulama` içinde `npm run tauri build`.

Gerçek sunucu olmadan kurma denemesi yalnız geliştirme derlemesinde yapılır: `KURMA_PLANI.md` sonundaki "Yerel zip denemesi" bölümü. Denemeyi Claude masaüstü gibi paketli bir uygulamanın içinden çalıştırma; yedekler yanlış klasöre gidebilir.

Kullanıcı verisi: `%APPDATA%\tr.yama.rehber` (yedekler, `kurulumlar.json`, günlük).

## 7) Okunacak dosyalar
| Dosya | İçerik |
|---|---|
| `PLAN_V1.md`, `KURMA_PLANI.md` | Planlar; kurma sözleşmesi ve güvenlik kuralları |
| `MIMARI.md` | Modüller, veri tipleri, güvenlik ilkeleri |
| `NOTLAR.md` | Fikir, kararlar, ileride belki listesi |
| `KURMA_METINLERI.md` | Kurmayla ilgili ekran metinleri |
| `katalog/README.md`, `katalog/SEMA_NOTLARI.md` | Kayıt ekleme ve şema |
| `devir-notlari/k5…k9-devir.md` | Alt oturumların teknik raporları. Tarihseldir: K5–K7'deki eksikler sonraki adımlarda, K8'deki `.asi` maddesi K9'da kapatıldı |
| `tasarim/` | Onaylı tasarım (`TASARIM_YONU.md`, taslaklar) |
| `veri/` | Ekip araştırmaları, aday oyunlar, rakip kurulum incelemesi |

## 8) Dosyaları taşırken
Proje belgeleri, tasarım ve devir notları GitHub deposunda; depoyu kopyalamak yeterli. Depoda olmayanlar: `node_modules`, `target`, `dist` (yeniden üretilir) ve kullanıcı verisi.
