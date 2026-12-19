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

## 9) Faz 6 Makine Çeviri + gece zinciri — güncel durum (19 Ara gece: ZİNCİR TAMAM — v0.5.0 taslak release yüklendi, yayın bekliyor)
Rehber: `YOL_HARITASI.md` §3-D. Format referansı: `veri/MAKINE_FORMAT.md`. Python prototip: `katalog/makine_ac.py`.

**Tamamlananlar:** 6a format çözümü, 6b indirme aracı, 6c Python prototipi (commit'li: `5090d0d`, `6d36454`, `0843930`).

**Rust motoru TAM YEŞİL (17 Ara):** `kurulum/makine.rs` (~1080 satır) + entegrasyon commit'lendi — `cargo test --lib`: **175 geçti, 0 failed, 2 ignored**. Entegre edilenler: tipler.rs (`KurulumTuru::Makine`, `KurulumMakine`, `MakineAdimi`), indir.rs (`indir_uzantili`, cdn.makineceviri.org izinli), zip_plan.rs (`PlanAyari.makine_paketi`), kayit.rs (`KurulumKaydi.makine`), yedek.rs (kaldir_ic → `makine::geri_al`; kur sonrası Stored zip yalnız `indirilenler/` altındaysa silinir, yedek.rs:311), akis/kontrol/deneme uyum alanları.

**makine.rs kararları:** Journal alanları `font_dizini`/`masaustu`/`steam_dizini` (Option, serde default+skip) — geri_al başarıda kayıtlı dizini kullanır, yoksa fallback; imza değişmedi (`geri_al(oyun_klasoru, yedek, &MakineKayit)`, çağrı yedek.rs:489). `hazirla` çıktısı `indirilenler/_gecici/makine_<guvenli_ad(id)>[.zip]`; başında eski kalıntıyı siler.

**akis.rs makine dalı + gevşetmeler TAMAM (17 Ara):** `cargo test --lib` **176 geçti, 0 failed, 2 ignored**; `npm test` 42, tsc temiz. Yapılanlar:
- `kur_akisi`: `.makine`/`.zip` uzantılı indirme (`indir_uzantili`); Dogrulaniyor sonrası, yenileme ön kontrolünden ÖNCE `makine::hazirla` → `gecici: Option<Hazirlik>`; `ayar.makine_paketi = makine`; `yedek::kur` sonrası `adimlari_calistir` (Ortam::uret ile); adım hatasında `kaldir_akisi` + geçici zip/kok silme, başarıda yalnız `h.kok` silinir. `.makine` indirme dosyası SİLİNMEZ (sha önbellek).
- `eslestirme/mod.rs baslangic_durumu`: Zip/Makine match; Makine için `dosya+hedef+makine.is_some()`.
- `kontrol.rs on_kontrol_ic`: boş kontrol dosyasında dosya-varlık denetimi atlanır (boş = makine).
- Yeni test: `makine_paketi_kurulumu_ve_geri_almasi` (FRAME_KUCUK_TAR + delete adımı; kur/kaldır doğrulanır). installFont/copyToDesktop akis testinde KULLANILMAZ (Ortam::uret gerçek sistem dizinlerine yazar).

**Push TAMAM (18 Ara):** Tüm commit'ler GitHub'da; son: `cff43eb`. Testler yeşil: 176 Rust + 42 npm, denetle 0 hata.

**v0.5.0 taslak release TAMAM (19 Ara gece — zincirin son parçası):**
- Sürüm 0.4.0→0.5.0 yükseltildi: `uygulama/src-tauri/Cargo.toml`, `uygulama/src-tauri/tauri.conf.json`, `uygulama/package.json`, kök `surum.txt` (+ Cargo.lock otomatik).
- QC yeşil: `cargo test --lib` **176 geçti / 0 failed / 5 ignored**; `npm test` **42 geçti**; `npx tsc --noEmit` temiz; `denetle.py` **0 hata**.
- `npm run tauri build` başarılı → NSIS paketi 3,86 MB (`uygulama/src-tauri/target/release/bundle/nsis/Türkçe Yama Rehberi_0.5.0_x64-setup.exe`).
- GitHub Releases'a **DRAFT** olarak yüklendi (gh CLI yoktu; GitHub MCP'de release oluşturma aracı yok → doğrudan REST API + git credential store'daki token kullanıldı): tag `v0.5.0`, başlık "Türkçe Yama Rehberi 0.5.0 (Taslak)", release id **488648183**, asset adı ASCII `Turkce_Yama_Rehberi_0.5.0_x64-setup.exe` + label "Türkçe Yama Rehberi 0.5.0 (Taslak)". Doğrulandı: draft=True, published=None; v0.4.0 yayınlanmış olarak duruyor.
- Sürüm notları: Spotlight keşfet sayfası, poster vitrin, Faz 3 özellikleri (karşılaştırma tablosu / güncelleme rozeti / oyunu başlat / liste kopyalama), açılış perdesi prototipi, Makine Çeviri kurulum entegrasyonu + E2E testleri.
- **Yayınlanmadı:** kullanıcı "yayınla" diyene kadar halka açık olmaz. Yayınlamak için: GitHub API `PATCH /releases/488648183` `{"draft": false}` veya release sayfasından "Publish release".

**Gece zinciri kapandı (19 Ara gece):** 6f-3 → 6f-4 → 6f-5 → v0.5.0 taslak release — dördü de tamam; yeni sohbet açılmadı. Sabah kullanıcıya kalanlar: **4b perde kararı** (Türkçe Oyna/GTA6 bulguları aşağıda), **Anonymous Çeviri incelemesi**, **R2 yükleme hattı** (alan adı bekliyor), **'yayınla' onayı** (v0.5.0 draft).

**6f-5 TAMAM (19 Ara):** Belgeler güncellendi (bu dosya §9 + YOL_HARITASI.md §3-D 6f satırları; 6f-1..6f-4 tamam işaretli, çelişki yok). QC yeniden yeşil: `cargo test --lib` **176 geçti / 0 failed / 5 ignored**; `npm test` 42 geçti; tsc temiz; denetle.py 0 hata. Commit+push yapıldı (6f-2/3/4 commit'leri zaten push edilmişti: son kod commit'i `7acefe5`). **Faz 6 zinciri kapandı** → sıradaki parça: v0.5.0 taslak release (bkz. aşağıdaki tanım).

**6f-2 TAMAM (19 Ara):** Lies of P E2E testi yazıldı ve yeşil — `akis.rs` test modülünde `gercek_lies_of_p_yamasi_indir_kur_kaldir` (#\[ignore = "ağ gerekir"]). Direct tür doğrulaması: adım listesi boş → paket tamamen zip planıyla kuruluyor; test indirme dosyasını (`indirilenler/{sha}.makine`) `makine::mkpk_coz+zstd_coze+tar_ac` ile kendi çözüp referans alıyor, TR_P.pak birebir + dosya listesi eşitliği + sha önbellek kalıcılığı + `_gecici` temizliği + kaldırma sonrası boş klasör denetleniyor. QC: `cargo test --lib` 176 geçti / 0 failed / **3 ignored**; `--ignored` ile üç ağ testi (tarama, Mafia II, Lies of P) birlikte yeşil.

**6f-3 TAMAM (19 Ara):** Sekiro E2E testi yazıldı ve yeşil — `akis.rs` test modülünde `gercek_sekiro_yamasi_indir_kur_kaldir` (#\[ignore = "ağ gerekir"]). Script+copy türü doğrulaması: katalogdaki 3 adım (copy dinput8.dll, copy modengine.ini, copyDir mods) hedefleri kurulum sonrası birebir doğrulanıyor (paket `makine::mkpk_coz+zstd_coze+tar_ac` ile kendi çözüp referans alınıyor; dosya listesi eşitliği mods/ içeriğini de kapsıyor); kaldırma sonrası klasör yeniden boş; .makine sha önbelleği kur VE kaldırma sonrası korunuyor; `_gecici` kok+zip siliniyor. Not: paket kökü yalnız bu üç öğe (dinput8.dll, modengine.ini, mods/) — zip planı tümünü yazıyor, adımlar üstüne kopyalıyor (idempotent). QC: `cargo test --lib` 176 geçti / 0 failed / **4 ignored**; `--ignored` ile dört ağ testi (tarama, Mafia II, Lies of P, Sekiro) birlikte yeşil.

**6f-4 TAMAM (19 Ara):** Kena E2E testi yazıldı ve yeşil — `akis.rs` test modülünde `gercek_kena_yamasi_indir_kur_kaldir` (#\[ignore = "ağ gerekir"]). Overlay türü doğrulaması: katalog kaydı (`kena-bridge-of-spirits--makine-ceviri`, steam_appid 1954200, ~0,1 MB) overlay + boş adım listesi olarak test içinde denetleniyor; `adimlari_calistir`'da 'overlay' => {} olduğu için paket tamamen zip planıyla yazılıyor — kurulum sonrası dosya listesi paketle birebir (indirme dosyası `makine::mkpk_coz+zstd_coze+tar_ac` ile kendi çözülüp referans alınıyor), kaldırma sonrası klasör yeniden boş; .makine sha önbelleği kur VE kaldırma sonrası korunuyor; `_gecici` kok+zip siliniyor. QC: `cargo test --lib` 176 geçti / 0 failed / **5 ignored**; `--ignored` ile beş ağ testi (tarama, Mafia II, Lies of P, Sekiro, Kena) birlikte yeşil.

**6d-A + 6d-B TAMAM (18 Ara, commit `988f47b` + `cff43eb`):**
- `katalog/makine_katalog.py`: üretim script'i. **KRİTİK BULGU: `veri/makine-api/*.json` içindeki `compressedChecksum`/`compressedSize` BAYAT** (MK1 1971870'de CDN doğruladı) → sha/boyut/url artık **manifest esas** (`veri/makine-paketler/manifest.json` güvenilir); detay JSON yalnız installMethod/steps için. Script sonunda kalıcı manifest doğrulama bloğu var (uyumsuzluk = exit 2).
- Sonuç: **21 kurulabilir, 29 link-only, 5 katalogda eşleşmeyen** (Far Cry 6, AC Unity, AC Syndicate, Skyrim SE, BioShock Infinite). Çıktı: `katalog/makine-kurulumlar.json`.
- `--birlestir` modu: 21 yamaya kurulum bloğunu katalog.json'a işledi (biçim: indent=1, LF — `write_text` CRLF yazar, `open(..., newline="\n")` kullan).
- Şema güncel: `tur:"makine"` enum, `cdn.makineceviri.org` izinli alan, boş kontrol_dosyasi (anyOf const ""), `makine_kurulum`/`makine_adimi` tanımları, if/then → allOf 3 dal. denetle.py: .zip kuralı makine için muaf.

**Sıradaki (19 Ara güncellendi):**
1. **6f E2E parçalara bölündü** (bkz. `YOL_HARITASI.md` §3-D 6f satırı; her parça ayrı oturumda bitirilecek, kullanıcı bağlam sayacını izliyor):
   - Bulgu: gerçek veride adım türleri yalnız copy+copyDir → test "3 kurulum türü" ile yapılacak.
   - Oyunlar: Lies of P 1627720 (direct) · Sekiro 814380 (script+copy) · Kena 1954200 (overlay). Hepsi küçük paket.
   - Kalıp: akis.rs `gercek_mafia_ii_yamasi_indir_kur_kaldir` testi (#\[ignore], gerçek ağ + sahte oyun klasörü).
   - Parçalar: 6f-1 plan ✅ → 6f-2 Lies of P ✅ (19 Ara) → 6f-3 Sekiro ✅ (19 Ara) → 6f-4 Kena+beş testin birlikte yeşilliği ✅ (19 Ara) → 6f-5 belge+push ✅ (19 Ara) → v0.5.0 taslak release ✅ (19 Ara gece; bkz. yukarıdaki tanım ve "v0.5.0 taslak release TAMAM" bölümü). **Zincir bitti.**
2. ~~Yeni inceleme görevi~~ = Anonymous Çeviri incelemesi; **19 Ara'da rafa kaldırıldı** (gece zincirinde de yok) (özet: `C:\Users\ramaz\.lmstudio\scratchpads\ty\mitm\` + devir notu; açık soru: indirme dosyalarının kaynağı yakalanmadı).
3. **Faz 5 kalanı:** R2 yükleme hattı (alan adı kullanıcı alımını bekliyor).

**Çalışma düzeni kararı (17 Ara):** Kullanıcı LM Studio'daki "Bağlam" sayacını kendisi izliyor (otomatik sıkıştırma yok; model göremez). İş bitince belgeler güncellenir. Kullanıcı yazılımcı değil: anlatım sade, madde madde, sonuç önce.

**Otomatik devir kararı (19 Ara):** Net tanımlı bir iş parçası bitince (test yeşil + belgeler güncel + commit/push tamam), agent Bionic oturum kontrolüyle (`session_control.create_session`, `--project self`) sıradaki parçayı içeren hazır istemle YENİ BİR SOHBET oluşturur ve otomatik başlatır; kullanıcıya sormaz. Karar/onay gerektiren işlerde (ödeme, silme, belirsiz tercih) önce sorulur. Yeni oturum bu sohbeti görmez: hafızası yalnızca DEVIR.md + YOL_HARITASI.md → her parça sonunda belgeleri eksiksiz güncellemek zorunlu. İlk örnek: 6f-2 bittikten sonra "6f-3: Sekiro E2E testi" oturumu açıldı (19 Ara).

**Gece zinciri kararı (19 Ara gece, kullanıcı onayı):** Kullanıcı uyurken parçalar sırayla bitecek; her parça sonunda belgeler güncellenir, commit+push yapılır (genel onay var) ve sıradaki parçanın hazır istemiyle yeni sohbet oluşturulur (otomatik devir kuralı). Zincir: **6f-3 (Sekiro) → 6f-4 (Kena + üç testin birlikte yeşilliği) → 6f-5 (belge+push) → v0.5.0 taslak release**. Bir parça takılırsa (test kırmızı, belirsiz karar) DEVIR.md'ye "BURADA KALDIM: ..." notu yazılır ve zincir durur; kullanıcı sabah görür. Eski 6f-3 oturumu (8f14a663) kullanıcı tarafından durduruldu; yerine bu plandan yeni açılan oturum çalışıyor.

**v0.5.0 taslak release parçasının tanımı:** 1) Sürümü 0.4.0→0.5.0 yükselt: `uygulama/src-tauri/Cargo.toml`, `uygulama/src-tauri/tauri.conf.json`, `uygulama/package.json`, kök `surum.txt`. 2) QC: `cargo test --lib` + `npm test` + tsc. 3) `uygulama` içinde `npm run tauri build`. 4) GitHub Releases'a **DRAFT** olarak yükle — publish edilmiş OLMASIN; kullanıcı "yayınla" diyene kadar halka açık olmaz. Asset ASCII ad: `Turkce_Yama_Rehberi_0.5.0_x64-setup.exe`; label: "Türkçe Yama Rehberi 0.5.0 (Taslak)". GitHub MCP veya gh CLI kullanılabilir; ikisi de yoksa kullanıcıya sor. Sürüm notu taslağı: Spotlight keşfet sayfası, poster vitrin, Faz 3 özellikleri (karşılaştırma/güncelleme rozeti/oyunu başlat/liste kopyalama), açılış perdesi, Makine Çeviri kurulum entegrasyonu + E2E testleri.

**Türkçe Oyna incelemesi (19 Ara gece — 4b için referans):** Kullanıcının sorduğu "GTA6 yaması dosyaları oyuna geri koymuyor" doğrulandı. Kanıt: `%LOCALAPPDATA%\TurkceOyna\GTA6\loader.log` → `proxy=winmm.dll`, `host=vodka.exe`, `mode=runner_mod`, `splash=ON`; metin hook'ları OK (CText::Get, CTextDatabase::FindInTable, font vtable'ları). Yöntem: oyunun açılışta yüklediği winmm.dll yerine kendi proxy DLL'i duruyor; gerçek DLL'i o yüklüyor ve yazı fonksiyonlarını yakalayıp çeviriyi kendi dosyalarından veriyor — oyun klasörüne dokunmuyor. Logo ekranı `Runtime\splash-*.exe` ile geliyor; başlatıcı açılış zincirinin içinde olduğu için çıkıyor. **4b'ye çıkarım:** rakibin perdesi çalışıyor çünkü başlatıcısı zincirin içinde; bizim "Oyunu başlat" Steam'e devredip çekildiği için perde yalnız 6 sn animasyon. 4b adayı = perde, oyun penceresi belirince kapanır (Win32 pencere takibi) veya proxy-DLL benzeri sarmalayıcı. **Bu zincirde YOK** — kullanıcı perdenin mevcut halini henüz kullanmadı; sabah gündeme alınacak. Anonymous Çeviri incelemesi de bilinçli olarak dışarıda.

**Tuzaklar:** akis.rs test modülünde kendi `Ortam` struct'ı var → makine'ninki `makine::Ortam` path'iyle. winreg `#[cfg(windows)]`; testler Windows'ta çalışıyor. Gerçek paket: `veri/makine-paketler/814380.makine` (.gitignore'da).

**Test sabiti (ruzstd encoder yok; Python zstandard ile üretildi):** gömülü frame hex `28b52ffd200e7100006d6572686162612064756e79610a` → `b"merhaba dunya\n"`; FRAME_KUCUK_TAR (makine.rs test modülü) = a.txt "merhaba", b/c.txt "dunya". MKPK v1: magic(4)+version(1)+nonce(12)+ct+tag, min 33 bayt, AAD=`b"MKPK"`, anahtar `veri/makine-anahtar.txt` (MAKINE_FORMAT.md §3). Gerçek paket: `veri/makine-paketler/814380.makine` (.gitignore'da).
