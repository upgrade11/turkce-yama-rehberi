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

## 9) Faz 6 Makine Çeviri — güncel durum (17 Ara, akis.rs makine dalı sıradaki)
Rehber: `YOL_HARITASI.md` §3-D. Format referansı: `veri/MAKINE_FORMAT.md`. Python prototip: `katalog/makine_ac.py`.

**Tamamlananlar:** 6a format çözümü, 6b indirme aracı, 6c Python prototipi (commit'li: `5090d0d`, `6d36454`, `0843930`).

**Rust motoru TAM YEŞİL (17 Ara):** `kurulum/makine.rs` (~1080 satır) + entegrasyon commit'lendi — `cargo test --lib`: **175 geçti, 0 failed, 2 ignored**. Entegre edilenler: tipler.rs (`KurulumTuru::Makine`, `KurulumMakine`, `MakineAdimi`), indir.rs (`indir_uzantili`, cdn.makineceviri.org izinli), zip_plan.rs (`PlanAyari.makine_paketi`), kayit.rs (`KurulumKaydi.makine`), yedek.rs (kaldir_ic → `makine::geri_al`; kur sonrası Stored zip yalnız `indirilenler/` altındaysa silinir, yedek.rs:311), akis/kontrol/deneme uyum alanları.

**makine.rs kararları:** Journal alanları `font_dizini`/`masaustu`/`steam_dizini` (Option, serde default+skip) — geri_al başarıda kayıtlı dizini kullanır, yoksa fallback; imza değişmedi (`geri_al(oyun_klasoru, yedek, &MakineKayit)`, çağrı yedek.rs:489). `hazirla` çıktısı `indirilenler/_gecici/makine_<guvenli_ad(id)>[.zip]`; başında eski kalıntıyı siler.

**Sıradaki: akis.rs makine dalı + gevşetmeler (plan hazır, kod yazılmadı):**
1) `kur_akisi`: `makine` bayrağı → `indir_uzantili(..., if makine {"makine"} else {"zip"}, ...)`; Dogrulaniyor sonrası **yenileme ön kontrolünden ÖNCE** `makine::hazirla(veri, &paket, yama.id)` → `gecici: Option<Hazirlik>`; `zip = gecici.zip_yolu veya paket`; `ayar.makine_paketi = makine`.
2) `yedek::kur` sonrası (Bitti'den önce): `yedek_dizini(...)` dönüşünü ÖNCE değişkene ata (borrow tuzağı), sonra `makine::Ortam::uret(&klasor, &h.kok, &yedek_klasoru, oyun.steam_appid)` + `adimlari_calistir`; hata → `kaldir_akisi(..., Some(&klasor))` + geçici zip/kok sil + Err; başarı → yalnız `h.kok` sil. `.makine` indirme dosyası SİLİNMEZ (sha önbellek).
3) `eslestirme/mod.rs baslangic_durumu`: Zip/Makine match'e çevir; Makine için `dosya+hedef+makine.is_some()`.
4) `kontrol.rs on_kontrol_ic`: dosya-varlık kontrolüne `!i.kontrol_dosyasi.is_empty()` koşulu ekle (boş = makine, atla; `oyun_calisiyor` boş string ile zaten güvenli).
5) akis.rs testi: FRAME_KUCUK_TAR + delete adımı (`b/c.txt`) → kur/kaldır doğrula. installFont/copyToDesktop adımlarını akis testinde KULLANMA (Ortam::uret gerçek sistem dizinlerine yazar).
6) 6d katalog üretimi (`veri/makine-api/*.json` → `kurulum.makine`; yalnız direct/overlay/script+boş steps; installer/forge_inject/d2r_mod link-only), denetle.py 0 hata → 6f E2E → belgeler + push onayı iste.

**Tuzaklar:** akis.rs test modülünde kendi `Ortam` struct'ı var → makine'ninki `makine::Ortam` path'iyle. winreg `#[cfg(windows)]`; testler Windows'ta çalışıyor. Gerçek paket: `veri/makine-paketler/814380.makine` (.gitignore'da).

**Test sabiti (ruzstd encoder yok; Python zstandard ile üretildi):** gömülü frame hex `28b52ffd200e7100006d6572686162612064756e79610a` → `b"merhaba dunya\n"`; FRAME_KUCUK_TAR (makine.rs test modülü) = a.txt "merhaba", b/c.txt "dunya". MKPK v1: magic(4)+version(1)+nonce(12)+ct+tag, min 33 bayt, AAD=`b"MKPK"`, anahtar `veri/makine-anahtar.txt` (MAKINE_FORMAT.md §3). Gerçek paket: `veri/makine-paketler/814380.makine` (.gitignore'da).
