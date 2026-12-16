# Devir notu — Türkçe Yama Rehberi (2026-12-14)

Projeyi devralan kişi ya da yapay zekâ önce bu dosyayı okusun.

> **Önce `YOL_HARITASI.md` okunmalı:** ne yapıldı, ne yapılacak ve hangi iş hangi dosyada — tek rehber orada.

## 1) Proje ne
Windows masaüstü programı (Tauri 2: Rust + React/TypeScript). Bilgisayardaki oyunları bulur, hangi ekibin Türkçe yaması olduğunu gösterir, yamayı tek tıkla kurar ve geri kaldırır. Yalnız resmî Türkçesi olmayan oyunlar hedeflenir.

- Klasör: `C:\AG_Local\turkce-yama`
- Depo: `github.com/upgrade11/turkce-yama-rehberi` (**public**, 16 Ara'da açıldı), dal `main`

## 2) Proje sahibiyle çalışma kuralları
- Proje sahibi Ramazan yazılımcı değil. Türkçe, sade, kısa ve dürüst anlatım; önce sonuç, tek öneri.
- Push, yayınlama, dosya silme ve ödeme gerektiren işler için önce onay alınır. Hesap, parola ve ödeme bilgisini kendisi girer.
- Gerçek oyun klasörüne kurulum denemesini kendisi yapar.
- Test geçmeden ve sonuç kontrol edilmeden "bitti" denmez.

## 3) Nerede kaldık (son güncelleme: 16 Ara gece — Faz 1–3 TAMAM, Faz 4a prototip hazır, Faz 5 pilot yama TAMAM)
| Bölüm | Durum |
|---|---|
| v1 + tek tıkla kurma (K1–K10) | Bitti. Yayın: **v0.3.0 ve v0.4.0** (GitHub Releases) |
| Spotlight keşfet sayfası + poster vitrin (Faz 1) | Kod bitti, testler yeşil; bir sonraki sürüm paketinde görünecek |
| Katalog genişletme (Faz 2): dublaj rozeti, beklenenler listesi, tarama hattı | Bitti. Katalog: **104 oyun, 16 ekip, 246 yama** |
| Özellik tamamlama (Faz 3): karşılaştırma tablosu, güncelleme rozeti, oyunu başlat, liste kopyalama | **TAMAM ve push edildi** |
| Açılış perdesi prototipi (Faz 4a) | Kod bitti: "Oyunu başlat" → logo + yükleme barı perdesi (`AcilisPerdesi.tsx`). Faz 4b/c ancak kullanıcı prototipi beğenirse |
| Pilot yama uçtan uca (Faz 5) | **TAMAM:** Mafia II DE / Oyun Çeviri paketi `paketle.py` ile üretildi, GitHub Releases'a yüklendi (tag `yama-mafia-ii-de-v1.0`), katalog girdisi eklendi (`katalog.json` şema 2). Program gerçek ağdan indirip kurup kaldırdı; E2E test yeşil. R2'ye geçiş ve alan adı bekliyor |

16 Aralık'ta yeniden kontrol edildi: `cargo test --lib` 166 geçti (+2 ağ testi ayrı çalıştırıldı, ikisi de yeşil), `npm test` 42 geçti, `denetle.py` 0 hata. Sıradaki aday: v0.5.0 sürüm paketi (Spotlight + vitrin + Faz 3/4a özellikleriyle) — kullanıcı onayıyla.

## 4) Yayından önce yapılacaklar (sırayla)
1. ~~**Katalog adresi yer tutucu.**~~ **Tamam (15 Ara):** `VARSAYILAN_ADRES` gerçek raw URL'e bağlandı; repo public yapıldı, program internetten listeyi güncelliyor.
2. **Dosya sunucusu ve alan adı yok.** **Karar verildi (16 Ara):** Cloudflare R2 + kendi alan adı; zip+SHA-256 modeli korunacak — detay ve rakip incelemesi `veri/DAGITIM_ARASTIRMA.md`. **Ara yol tamam (16 Ara):** pilot yama GitHub Releases üzerinden dağıtılıyor; `IZINLI_ALANLAR`'a GitHub release alanları geçici olarak eklendi (R2'ye geçince alınacaklar, bkz. `katalog/SEMA_NOTLARI.md`).
3. Gerçek sunucudan indirme hiç denenmedi; Program Files altındaki oyunda deneme de yapılmadı.
4. ~~0.3.0 `setup.exe` üretilmedi.~~ **Kısmen tamam:** v0.3.0 ve v0.4.0 paketleri üretildi, GitHub Releases'a yüklendi. VirusTotal'a yükleme yapılmadı (`uygulama/VIRUSTOTAL.md`; içindeki dosya adı hâlâ 0.1.0).
5. Açık karar: kod imzalama sertifikası (ücretli).

> **İzin takibi kararı (16 Ara):** Ekiplerden tek tek izin toplanmayacak; katalogdaki her yama doğrudan kurulabilir sayılır. `kurulum` alanı şemada isteğe bağlı kalır ama peşinden gidilmeyecek.

`veri/EKIP_MESAJI.md` eski bir taslaktır ve "dosya dağıtmıyoruz" der; barındırma isteniyorsa bu metin kullanılmamalı.

## 5) Bilinen sınırlar (bilerek açık)
- Kurulum kaydı (`kurulum.json`) bozulursa ya da oyun klasörü silinirse kaldırma yapılamaz.
- Kurulum sürerken pencere kapatılırsa uyarı yok; sonraki açılışta "Geri al" çıkar.
- Güncellemede yeni yama kurulamazsa oyun yamasız kalır.
- GitHub Actions otomatik denetimi kurulu ve çalışıyor: `.github/workflows/denetim.yml` (her push'ta; ilk run 16 Ara'da yeşil), `link-kontrolu.yml` (aylık, kırık link varsa Issue açar). Push için düz `git push origin main` yeterli (credential helper sadeleştirildi, token'a `workflow` yetkisi eklendi).
- İzin takibi yok (bilerek): her yama kurulabilir; `kurulum` alanı şemada isteğe bağlı, kullanılmıyor.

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
