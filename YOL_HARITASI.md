# YOL HARİTASI — Türkçe Yama Rehberi

Güncelleme: 19 Aralık 2026 (gece) · Bu dosya **tek rehberdir**: ne yapıldı, ne yapılacak, hangi iş hangi dosyada.
Yeni bir oturum/AI başlarsa önce `DEVIR.md`, sonra bu dosyayı okusun.

---

## 1) Hangi dosya ne işe yarar? (karışmasın diye)

| Dosya | Görevi | Kim günceller |
|---|---|---|
| `YOL_HARITASI.md` | Genel plan + durum özeti (BU DOSYA) | Her iş bittiğinde işaretlenir |
| `DEVIR.md` | Teknik devir notu: klasör yapısı, komutlar, kurallar | Mimari değişince |
| `katalog/katalog.json` | **Tek doğruluk kaynağı**: oyunlar, ekipler, yamalar | Sadece katalog işleri |
| `katalog/denetle.py` | Katalog doğrulayıcı (0 hata şart) | Değişmez |
| `veri/ADAY_OYUNLAR*.md` | Aday oyun listeleri + "eklendi" işaretleri | Araştırma sonrası |
| `PLAN_V1.md`, `MIMARI.md`, `KURMA_PLANI.md` | Tarihi tasarım belgeleri (sözleşme niteliğinde) | Sadece karar değişince |
| `NOTLAR.md`, `RAKIP_INCELEME.md` | Araştırma notları | Arşiv, dokunulmaz |

**Kural:** Yeni bir fikir/dosya açmadan önce buraya yaz. Aynı iş iki yere yazılmaz; katalog tek kaynak, plan tek kaynak.

---

## 2) Şu ana kadar TAMAMLANDI ✅

- [x] Katalog: **104 oyun, 16 ekip, 246 yama** (son değişiklik: 16 Ara — makineceviri BF6 sayfası siteden kaldırıldığı için o kayıt çıkarıldı)
- [x] Oyun bulma (Steam klasörleri) + elle oyun ekleme
- [x] Yama kartları: ücretsiz/ücretli, makine/elle, sürüm uyarısı, ekip linki
- [x] Tek tıkla kur/kaldır (zip yamaları): yedekleme, geri alma, iptal, kilitler, güvenlik denetimi (.asi/.js/.jar izin ister)
- [x] Kurulu Yamalar sayfası + ana sayfa vitrin karuseli + istatistik kartları
- [x] Filtreler, komut paleti, tema (koyu/açık), hareketi azaltma
- [x] Tasarım yenileme (modern görünüm) — 84c4dda
- [x] Kurulum paketi üretimi (NSIS, ~3,7 MB) + GitHub'a push
- [x] **Spotlight keşfet sayfası** (16 Ara): arama merkezli ana ekran — tek arama kutusu + hızlı çipler (Hepsi/Kurulu oyunlarım/Ücretsiz/Elle çeviri), EN→TR örnek cümle flipi (hover'da döner) ve KURULDU mührü. Varsayılan sayfa artık "Keşfet"; eski ana sayfa "Oyunlarım" olarak duruyor. Not: örnek cümleler şu an `uygulama/src/mantik/ornekCumleler.ts` içinde, ileride katalog şemasına `ornek_cumle` alanı olarak taşınabilir.

---

## 3) SIRADAKİ İŞLER (öncelik sırasıyla)

### A. Kısa vade — bu hafta
- [x] **Detay sayfalarını gözden geçir** — 15 Ara: hero + uyumluluk zaman çizgisi + Yama Pusulası + kurulum kartları sağlam; tek eksik "Yama eksik/yanlış mı? Bildirin" düğmesiydi → eklendi (GitHub Issues bağlantısı).
- [x] **Katalog güncelleme akışı** — 15 Ara: `VARSAYILAN_ADRES` gerçek raw URL'e bağlandı (`raw.githubusercontent.com/upgrade11/turkce-yama-rehberi/main/katalog/katalog.json`, repo public yapıldı); `cargo test --lib katalog` 18/18 geçti.
- [x] Yeni oyun adayı taraması — 15 Ara: **5 oyunun tamamında resmî Türkçe VAR** (Dead by Daylight, Warframe, Rust, PUBG, Marvel Rivals; Steam sayfalarından doğrulandı) → kataloga eklenmediler, `veri/ADAY_OYUNLAR_YENI.md`'de "elenenler"e taşındı. Aday listesi tükendi.

### B. Orta vade — 1. sürüm yayın
- [x] Hata bildirme formu — 15 Ara: `uygulama/src/mantik/bildirim.ts` → GitHub Issues "new issue" bağlantısı (başlık/gövde önceden dolu); Detay sayfası footer'ındaki düğme bunu açıyor.
- [x] Programın yeni sürümü çıkınca uyarı — 15 Ara: `surum.rs` varsayılan adreslerle bağlandı (`raw.githubusercontent.com/.../main/surum.txt` + `releases/latest`); ortam değişkeniyle geçersiz kılınabilir. cargo test 164/164.
- [x] exe türü yamalar — 15 Ara: `kurulum.tur` exe/mod_yukleyici olan yamalarda kurulum alanında rozet + açıklama + "Ekibin kurulumunu aç" düğmesi (yama.link'i açar). Detay ve Kurulu Yamalar sayfalarında. Katalogda henüz bu türde yama yok; eklenince otomatik görünür.
- [x] Yayına hazırlık — 15 Ara: **GitHub Releases v0.3.0 yayınlandı** (https://github.com/upgrade11/turkce-yama-rehberi/releases/tag/v0.3.0), kurulum paketi asset olarak yüklendi.
- [x] Katalog editörü görsel testi — 16 Ara: sahte veri modunda (`VITE_SAHTE_VERI=1`) headless Edge ile ekran görüntüsü alındı; form açılışı, oyun arama/seçimi (Skyrim SE), yama seçimi, "Mevcut → Önerilen" alanları ve canlı önizleme sorunsuz.
- [x] **v0.4.0 yayınlandı** — 16 Ara: sürüm 0.3.0→0.4.0 (package.json, tauri.conf.json, Cargo.toml, surum.txt); `npm run tauri build` → 3,7 MB NSIS paketi; GitHub Releases v0.4.0 + asset `Turkce_Yama_Rehberi_0.4.0_x64-setup.exe` (etiket: "Türkçe Yama Rehberi 0.4.0 (Kurulum)"). Sürüm notları: katalog düzeltme formu + Epic/GOG ve Xbox/EA/Ubisoft taramaları.
- [x] **BF6 link düzeltmesi** — 16 Ara: `makineceviri.org/oyunlar/battlefield-6` 404 veriyor; sayfa siteden kaldırılmış (sitemap'te de yok, launcher repo'sunda iz yok). Kaynak kayıt (`battlefield-6--makine-ceviri`) katalogdan çıkarıldı; BF6 Apex ekibiyle kapalı. Denetim: 0 hata.
- [x] **GitHub Actions otomatik denetimi kuruldu** — 16 Ara: `.github/workflows/denetim.yml` (her push/PR'da `denetle.py` + testler) ve `.github/workflows/link-kontrolu.yml` (aylık link kontrolü; kırık link varsa Issue açar, rapor artifact olarak yüklenir). Taslak klasörü `katalog/ci-taslak/` silindi (tek kaynak kuralı).

### C. Uzun vade — 2. sürüm
- [x] Epic / GOG oyun tarama — 16 Ara: **9 oyun doğrulandı ve kataloğa eklendi** (SOMA, Edith Finch, Enter the Gungeon, ULTRAKILL, Oxygen Not Included, Don't Starve, Bendy, BioShock Infinite, Mafia II DE) + "Oyun Çeviri" ekibi. Hepsi resmî Türkçesiz (Steam API ile teyit), yama sayfaları tek tek doğrulandı. Detay: `veri/ADAY_EPIC_GOG.md`. Not: gog_id/epic_id alanları bilinçli boş bırakıldı (GOG API erişilemezdi).
- [x] Xbox/Game Pass, EA app, Ubisoft Connect taraması — 16 Ara: **12 oyun doğrulandı ve kataloğa eklendi** (Far Cry 5/6, Battlefield V, NFS Heat, AC Unity/Syndicate, Star Wars Outlaws, PoP Lost Crown, MK11, Dishonored 2, Mafia III DE, Avowed) + 4 yeni ekip (Animus Projesi, PSYama, Türkçe Yamalı Ekibi, Rock Erdem). Hepsi resmî Türkçesiz (Steam API ile teyit), yama linkleri tek tek doğrulandı. MSFS 2020 şüpheli olarak bekletildi. Detay: `veri/ADAY_XBOX_EA_UBISOFT.md`.
- [x] Katalog editörü: kataloğu programın içinden düzeltme önerisi gönderme — 16 Ara: Detay sayfasındaki "Bildirin" düğmesi ve Ctrl+K'daki "Katalog düzeltme öner" komutu, yapılandırılmış öneri formunu açıyor (`OneriFormu.tsx`): tür seçimi (oyun bilgisi / yama bilgisi / eksik yama / yeni oyun) + katalogdan oyun/yama seçimi + alan alan karşılaştırma (Mevcut → Önerilen) + canlı GitHub Issues önizleme. Çıktı: önceden dolu issues bağlantısı; hesap gerekmez. Rust'a `katalog_ozet` komutu eklendi (`ozet_hesapla`, ağa gitmez); eski `bildirim.ts` kaldırıldı, kapsamı `mantik/oneri.ts` + testlerine taşındı. QC: tsc 0 hata, vitest 35/35, cargo test 165/165, denetle.py 0 hata, `tauri build` başarılı.

### D. Vizyon planı — poster vitrin + geniş katalog + imza özellikler (16 Ara beyin fırtınası)

**Kararlar (kullanıcı onayıyla):** Ana ekran = "önce senin oyunların, altında keşif" karışık vitrin · yama karşılaştırma bu döngüye girer · Steam dışı kütüphaneler zaten desteklendi (C bölümü) · önce özellik oturtulur, sonra görsel yenilik.

**Hedef:** Tüm Türkçe yamaları barındıran tek rehber + kurulumu tek tıkla yapan program.

#### Faz 1 — Görsel yenilik: poster vitrin (Steam/Netflix tarzı + özgünlük)
- [x] Poster duvarı/vitrin ana ekranı: en üstte "Sende kurulu ama yamalı değil" + "Kurulu oyunlar", altında katalog keşfi (çipler: Yeni yamalar / Resmi Türkçe / Ücretsiz / Dublaj var…) — ✅ yapıldı (OneCikarlar; dublaj çipi Faz 2'de `dublaj_var` ile gelecek)
- [x] Hero/öne çıkan oyun bandı (editör seçimi veya en çok indirilen) — ✅ "Haftanın seçimi" = en çok yamalı oyun
- [x] İmzalar korunur: KURULDU mührü, EN→TR flipi, "senin PC'n için" kişisel vurgu; Spotlight arama kutusu vitrinin üstünde kalır — ✅ (flip liste modunda duruyor; ince dizayn cilası kullanıcı onayıyla ilerleyen vakitlere ertelendi)

#### Faz 2 — Katalog genişletme ("tüm Türkçe yamalar" hedefi)
- [x] Kaynak tarama hattı — ✅ 16 Ara: `katalog/tarama.py` yazıldı (sadece standart kütüphane). 5 kaynak taranıyor: PCGamingWiki fan çeviri listesi, turkceyamali.com, hangartr.com/yamalar, turkyama.net, bizimyama.com. Katalogla ad eşleştirmesi yapıp `veri/ADAY_TARAMA.md` üretiyor (aday / katalogda zaten var / kaynak hatası bölümleriyle). İlk çalıştırma: 261 aday + 63 eşleşme. Nexus Mods/ModDB/Discord kaynakları site yapısı değişken olduğu için kapsam dışı — istenirse ayrıştırıcı eklenir.
- [x] Katalog şemasına `dublaj_var` alanı + kartlarda/detayda rozet — ✅ 16 Ara: yama düzeyine isteğe bağlı `dublaj_var` (boolean) eklendi; keşfet/spotlight kartlarında 🎙 Dublaj çipi, detay sayfasında rozet. Şema geriye uyumlu (sema_surumu değişmedi), denetle.py 0 hata. QC: tsc temiz, vitest 41/41, cargo test 165/165.
- [x] "Türkçesi beklenenler" listesi — 16 Ara: katalog şemasına `beklenenler` alanı eklendi (id/ad zorunlu, steam_appid/kaynak_link/not opsiyonel; yama çıkınca kayıttan silinir). Denetleyici id tekiliğini kontrol ediyor. Uygulamada "Öne Çıkanlar" sayfasında kompakt bölüm olarak görünüyor. İlk 4 kayıt: Undertale (çevriliyor %4), R.E.P.O. (testte, %100), Slime Rancher 2 (testte, %100), Welcome to the Game III (dublaj hazırlanıyor). QC: denetle.py 0 hata, vitest 41/41, tsc temiz, cargo test 165/165.

#### Faz 3 — Özellik tamamlama (TAMAMLANDI ✅ 16 Ara)
- [x] Yama karşılaştırma görünümü — ✅ 16 Ara: detay sayfasında 2+ yamalı oyunlarda Zaman Çizgisi ile Pusula arasında "Hızlı karşılaştırma" tablosu (ücret, yöntem+dublaj, sürüm, son güncelleme, kurulum). ⭐ Önerilen sütunu Pusulası sıralamasının birincisiyle aynı; öncelik seçiliyken vurgulanıyor. QC: tsc temiz, vitest 41/41, headless ekran görüntüsüyle doğrulandı.
- [x] Yama güncelleme uyarıları — ✅ 16 Ara: Kurulu Yamalar sayfasında eski sürüm kuruluysa sarı "Güncelleme var" rozeti; yanındaki "Güncelle" düğmesi tek tıkla yeniden kuruyor (altyapı zaten hazırdı, eksik olan görünür uyarıydı). QC: tsc temiz, vitest 41/41.
- [x] Programdan oyunu başlat — ✅ 16 Ara: detay sayfasının başlığına "Oyunu başlat" düğmesi eklendi. Steam appid varsa `steam://run/APPID` ile Steam başlatır; Steam dışı/elle eklenen oyunlarda (ya da Steam açılmazsa) oyun klasörünü açar. Rust'ta yeni `oyunu_baslat` komutu. QC: tsc temiz, vitest 41/41, cargo test 165/165.
- [x] Kurulu yama listesi dışa aktarma — ✅ 16 Ara: Kurulu Yamalar sayfasına "Listeyi kopyala" düğmesi eklendi; numaralı, paylaşılabilir düz metin üretir (oyun — ekip · sürüm · kurulum tarihi). Pano kullanılamazsa .txt olarak indirir. QC: tsc temiz, vitest 42/42.

#### Faz 4 — Deneysel imza özellik: açılış perdesi (logomuz + yükleme barı)
- [x] 🎬 **Faz 4a — Açılış perdesi prototipi** — ✅ 16 Ara: "Oyunu başlat" düğmesi artık tam ekran açılış perdesini gösteriyor: bulanık arka plan üzerinde logo halkası (dönen ışık), oyun adı, animasyonlu yükleme barı. ~6 sn sonra veya tıklayınca/Esc ile kapanır; "hareketi azalt" açıkken animasyonlar devre dışı. Evrensel: oyun başına dosya değişimi gerektirmez. Yeni bileşen `AcilisPerdesi.tsx` + `.acilis-*` CSS. QC: tsc temiz, vitest 42/42, headless ekran görüntüsüyle doğrulandı.
- [ ] Eşlikçi başlatıcı modu (deneysel): Rust oyun sürecini doğrudan başlatıp oyun penceresi belirlenince perdenin kapandığı mod; ek bağımlılık gerektirebilir. Prototip tutarsa.
- [ ] Oyun başına dosya değişimi fikirleri (uzun vade): Unity/Unreal gibi motor bazlı enjeksiyon; yalnızca prototip tutarsa genişletilir.

#### Faz 5 — Dağıtım ve barındırma
- [x] 📦 **Dağıtım/depolama araştırması + kararlar** — ✅ 16 Ara: Rakipler incelendi (Türkçe Oyna: zip dağıtımı + SHA-256 önbellek, yerel kurulumdan doğrulandı; AnonymousÇeviri: abonelik modeli). Kararlar: dosyalar **Cloudflare R2 + kendi alan adı** (egress ücretsiz/limitsiz, ilk 10 GB bedava), paketleme **zip+manifest olarak devam** (.exe kurulumcu gerekmiyor), koruma = **SHA-256 doğrulama** (şema v2'de `dosya.sha256` + `indir.rs` doğrulaması zaten hazır; imza opsiyonel ikinci katman). Tam rapor: `veri/DAGITIM_ARASTIRMA.md`.
- [ ] Alan adı alınca `IZINLI_ALANLAR`'a gerçek alan adını ekle (`dosya.turkceyama.invalid` → gerçek alan); şema notunu güncelle.
- [ ] R2 yükleme hattı (wrangler/rclone) + ilk kurulumlu yamayı yayınlama, uçtan uca test. **Maliyet kuralı:** R2'de yalnız güncel sürüm durur (yeni sürüm çıkınca eskisi silinir); para harcamadan test için zip'ler geçici olarak GitHub Releases'a yüklenir — detay `veri/DAGITIM_ARASTIRMA.md` §6.
- [x] 📦 **Paketleme aracı (`paketle.py`)** — ✅ 16 Ara: yama klasöründen deterministik zip + sha256 üretir; `--haric DESEN` ile dosya dışlama. İlk çıktı: Mafia II DE paketi (14 dosya, 2,5 MB).
- [x] 🚀 **Pilot yama uçtan uca test** — ✅ 16 Ara: Pilot **Mafia II DE / Oyun Çeviri** olarak belirlendi (diğer adaylar elendi: Lethal Company istemci ister, AC Unity/Apex JS ara sayfa, Anonymous üyelik ister, rockerdem şifreli RAR, Calypso exe kurulumcu içerir). Adımlar tamam: `paketle.py` ile paketlendi → GitHub Releases'a yüklendi (tag `yama-mafia-ii-de-v1.0`, asset 2,5 MB) → katalog girdisi eklendi (`katalog.json` şema **2**'ye çıkarıldı; `kurulum` bloğu: zip, hedef `pc/Mafia II Definitive Edition.exe`, `.exe` izni). Program tarafı: `IZINLI_ALANLAR`'a GitHub release alanları geçici olarak eklendi + imzalı 302 yönlendirmeleri için gevşek denetim (`yonlendirme_izinli`). Uçtan uca test yazıldı ve geçti (`akis.rs`, `#[ignore = "ağ gerekir"]`): gerçek katalogdan yama bulundu, gerçek ağdan indirildi (14 dosya birebir doğrulandı), kurulum + kaldırma test edildi (orijinal içerik geri geldi). QC: cargo 166/166 + E2E, tsc temiz, vitest 42/42, denetle.py 0 hata.

#### Faz 6 — Makine Çeviri entegrasyonu (199 yama) — planlandı 17 Ara

**Karar (kullanıcı onayıyla):** Yamaların tümü kendi PC'mize indirilecek (inceleme/düzenleme için) · program kurulumda yamaları **doğrudan onların CDN'inden** çekecek · GitHub'daki açık kaynak launcher'ları (özellikle `.makine` çözümü) okunup **kendi araçlarımız** yazılacak.

**Ölçüm (17 Ara):** 199 paket, toplam ~6,2 GB indirme (~13 GB açılmış). Adresler herkese açık: `cdn.makineceviri.org/data/{steamAppId}.makine`. Paketler "MKPK" imzalı özel kaplama + şifreli (AES-GCM); içerideki adılar düz okunmuyor. Kaynak kod: github.com/MakineCeviri/Makine-Launcher (AGPL-3.0, C++).

- [x] **6a — `.makine` formatını çöz:** GitHub kaynak kodundan kaplama yapısı, şifreleme ve adım türlerini (copy/copyDir/run/delete/installFont/setSteamLanguage/rename) çıkar; `veri/MAKINE_FORMAT.md` yaz. ✅ 17 Ara (commit `5090d0d`).
- [x] **6b — Toplu indirme aracı:** CDN kataloğunu çekip 199 paketi yerel klasöre indiren script (`katalog/makine_indir.py`); boyut+sha256 doğrulamalı, kesintiye dayanıklı (var olanları atla). Hedef klasör `.gitignore`'a eklenir (~6,2 GB; diskte yer kontrol edilecek). ✅ 17 Ara (commit `6d36454`).
- [x] **6c — Açma aracı:** Önce Python prototipi (bir paketi aç, içeriği oyun klasörüyle karşılaştır), sonra Rust'a taşı (`kurulum/makine.rs`). ✅ 17 Ara: Python prototipi commit `0843930`; Rust motoru + entegrasyon commit'lendi, testler yeşil (175 geçti).
- [ ] ~~**6d — Katalog entegrasyonu**~~ → 17 Ara: **6d-A + 6d-B olarak ikiye bölündü** (aşağıda).
- [x] **6e — Kurulum akışı:** İndir (CDN) → çöz → adım listasını çalıştır (exe/font/dil adımları dahil) → yedek al / geri kaldır. `IZINLI_ALANLAR`'a `cdn.makineceviri.org` eklenir. ✅ 17 Ara: akis.rs makine dalı (`.makine` indirme → `hazirla` → Stored zip → adımlar; hatada tam geri alma) + eslestirme/kontrol gevşetmeleri (boş kontrol dosyası = makine); testler yeşil (176 geçti).
- [x] **6d-A — Katalog üretim script'i:** `veri/makine-api/*.json` → `katalog.json`'a `kurulum.makine` blokları üreten Python script'i (`katalog/makine_katalog.py`). Kural: yalnız direct/overlay/script+boş steps kurulabilir; installer/forge_inject/d2r_mod link-only. ✅ 18 Ara: script yazıldı + çalıştırıldı → `katalog/makine-kurulumlar.json` (21 kurulabilir, 29 link-only, 5 katalogda eşleşmeyen). Önemli bulgu: detay API JSON'larındaki checksum BAYAT (MK1'de CDN doğruladı) — sha/boyut/url artık **manifest esas**; script'e kalıcı manifest doğrulama bloğu eklendi (0 uyumsuzluk).
- [x] **6d-B — Katalog birleştirme + denetim:** Üretilen bloklar mevcut `katalog.json`'a eklenir; `denetle.py` yeni şemayı denetler → 0 hata; testler yeşil. ✅ 18 Ara: `makine_katalog.py --birlestir` ile 21 yamaya kurulum bloğu işlendi; şema güncellendi (`tur:"makine"` enum, `cdn.makineceviri.org` izinli alan, boş kontrol_dosyasi, `makine_kurulum`/`makine_adimi` tanımları); denetle.py .zip kuralı makine için muaf; denetim 0 hata + testler yeşil (176 Rust, 42 npm).
- [ ] **6f — Uçtan uca test** → parçalara bölündü (19 Ara kararı; bağlam limiti nedeniyle her parça ayrı oturumda bitecek):
  - **Bulgu (19 Ara):** Gerçek katalog verisinde adım türleri yalnız `copy` (3) + `copyDir` (7); `run/installFont/setSteamLanguage/delete` veri tarafında YOK (bunlar birim testlerinde sentetik adımla zaten kapsandı). 6f bu yüzden "3 farklı adım türü" değil, **3 farklı kurulum türü** ile test edecek.
  - **Test oyunları (küçük paketler, hızlı ağ testi):** Lies of P `1627720` (direct, 0,5 MB) · Sekiro `814380` (script+copy, 1,7 MB) · Kena `1954200` (overlay, 0,1 MB). Plague Tale (450 MB) opsiyonel.
  - [x] **6f-1** ✅ (19 Ara): Plan + oyun seçimi bu satıra işlendi.
  - [x] **6f-2:** ✅ (19 Ara): E2E testi #1 — Lies of P yazıldı ve yeşil (`akis.rs`, `gercek_lies_of_p_yamasi_indir_kur_kaldir`, #\[ignore]). Gerçek CDN'den indi → kurulum → kaldırma uçtan uca doğrulandı: TR_P.pak birebir, dosya listesi paketle aynı, .makine sha önbelleği korundu, geçici kalıntılar silindi, kaldırma sonrası klasör boş. QC: cargo test --lib 176 geçti + 3 ağ testi ayrı çalıştırıldı (üçü de yeşil).
  - [x] **6f-3:** ✅ (19 Ara): E2E testi #2 — Sekiro yazıldı ve yeşil (`akis.rs`, `gercek_sekiro_yamasi_indir_kur_kaldir`, #\[ignore]). Script+copy türü doğrulaması: katalogdaki 3 adımın hedefleri (dinput8.dll, modengine.ini, mods/ içeriği) kurulum sonrası birebir doğrulanıyor; kaldırma sonrası klasör yeniden boş; .makine sha önbelleği kur ve kaldırma sonrası korunuyor; `_gecici` kalıntıları siliniyor. QC: cargo test --lib 176 geçti + 4 ağ testi `--ignored` ile birlikte yeşil.
  - [x] **6f-4:** ✅ (19 Ara): E2E testi #3 — Kena yazıldı ve yeşil (`akis.rs`, `gercek_kena_yamasi_indir_kur_kaldir`, #\[ignore]). Overlay türü doğrulaması: katalog kaydı overlay + boş adım listesi olarak denetleniyor; paket tamamen zip planıyla yazıldığından kurulum sonrası dosya listesi birebir, kaldırma sonrası klasör yeniden boş; .makine sha önbelleği kur VE kaldırma sonrası korunuyor; `_gecici` kalıntıları siliniyor. QC: cargo test --lib 176 geçti + **5 ağ testi** `--ignored` ile birlikte yeşil (tarama, Mafia II, Lies of P, Sekiro, Kena).
  - [x] **6f-5:** ✅ (19 Ara): Belgeler güncellendi (DEVIR.md §9 + bu dosya), QC yeniden yeşil (cargo test --lib 176 geçti / 0 failed / 5 ignored; npm test 42; tsc temiz; denetle.py 0 hata), commit+push yapıldı. **6f zinciri TAMAM** → sıradaki: v0.5.0 taslak release.
- [x] **6g — Arayüz: kurulularda yöntem rozeti:** "Kurulu Yamalar" listesinde ekip adının yanına ⚙/✍ yöntemi etiketi ekle. ✅ 17 Ara: `kurulu.ts`'e `yontem` alanı (kartsız kayıt = "bilinmiyor"), `KuruluYamalar.tsx`'te `YontemRozeti`; testler yeşil (42 geçti).

#### Gece zinciri (19 Ara gece — kullanıcı onayı)
Kullanıcı uyurken parçalar sırayla bitecek şekilde otomatik devir kuruldu. Zincir: **6f-3 (Sekiro) → 6f-4 (Kena + üç testin birlikte yeşilliği) → 6f-5 (belge+push) → v0.5.0 taslak release** — ✅ zincirin dördü de tamamlandı (19 Ara gece); yeni sohbet açılmadı. Her parça: iş → test yeşil → belgeler güncel → commit+push (genel onay var) → sıradaki parçayı içeren hazır istemle yeni sohbet oluştur. Bir parça takılırsa DEVIR.md'ye "BURADA KALDIM" notu yazılır ve zincir durur.
- [x] **v0.5.0 taslak release:** ✅ (19 Ara gece): sürüm 0.4.0→0.5.0 yükseltildi (Cargo.toml, tauri.conf.json, package.json, surum.txt); QC yeşil (cargo test --lib 176 geçti / 0 failed / 5 ignored; npm test 42; tsc temiz; denetle.py 0 hata); `npm run tauri build` → 3,86 MB NSIS paketi; GitHub Releases'a **DRAFT** olarak yüklendi (tag `v0.5.0`, başlık "Türkçe Yama Rehberi 0.5.0 (Taslak)", asset `Turkce_Yama_Rehberi_0.5.0_x64-setup.exe` + Türkçe label). **Yayınlanmadı** — kullanıcı "yayınla" diyene kadar halka açık olmaz. Sürüm notları: Spotlight keşfet sayfası, poster vitrin, Faz 3 özellikleri (karşılaştırma tablosu / güncelleme rozeti / oyunu başlat / liste kopyalama), açılış perdesi prototipi, Makine Çeviri kurulum entegrasyonu + E2E testleri. Detay: DEVIR.md §9.
- Not: 4b (eşlikçi başlatıcı) ve Anonymous Çeviri incelemesi bu zincirde bilinçli olarak YOK; gerekçe ve Türkçe Oyna/GTA6 bulguları DEVIR.md §9'da.

(Kullanıcı kararı 17 Ara: ekiple iletişim adımı kaldırıldı; lisans sorusu gerekirse kendi paketleme aşamasında gündeme gelir.)

**Notlar:** Onların kataloğu 30 dakikada bir güncellenir; yerel kopyalarımız inceleme/düzenleme içindir, program kurulumda CDN'den çeker. URL değişirse veya engellerse yedek plan: paketleri açıp kendi formatımıza (R2/Releases) paketlemek — 6c bunu zaten mümkün kılacak.

---

## 4) Çalışma kuralları (her oturum için)

1. **Test şart:** `npx tsc --noEmit` + `npm test`; katalog değişirse `python katalog/denetle.py katalog/katalog.json` → 0 hata.
2. **Commit küçük, Türkçe, tek iş.** Push'tan önce haber ver (genel onay varsa yap).
3. **Katalog değişikliği** = araştırma + denetle + commit. Aday listelerine ✅ EKLENDİ işareti koymayı unutma.
4. **Yeni özellik** = önce bu dosyaya madde ekle, sonra kodla, sonra işaretle.
5. Detay sayfaları, kurulum akışı gibi büyük konular bitince `DEVIR.md` güncellenir.
6. **Otomatik devir (19 Ara):** Net tanımlı bir parça bitince agent, Bionic oturum kontrolüyle sıradaki parçayı içeren hazır istemle yeni sohbeti kendisi oluşturur ve başlatır (kullanıcıya sormaz). Karar/onay gerektiren işlerde önce sorulur. Yeni sohbet bu konuşmayı görmez; hafızası `DEVIR.md` + bu dosya → belge güncellemesi atlanmaz.

---

## 5) Bilinen notlar / tuzaklar

- Lethal Company: turkyama.net hâlâ "test ediliyor" diyor, Hangar yayında → çelişki notu yamada duruyor.
- Skyrim: Bethesda.net'teki eski yama güncellenmiyor; Nexus sürümü (70113) esas.
- GTA V Online: yamalı oyunla Online'a girmek ban riski tartışmalı — uyarı kartlarda.
- Hangar Premium yamalarında fiyat sayfada yok → "fiyat_notu" alanına yazılıyor.
- Discord şeması `discord.gg/...` kalıbını kabul eder; özel alanlar (ör. discord.elderscrolls.com.tr) "not"a yazılır.
- **Yeni sürüm yayınlama iş akışı** (0.4.0+ için): 1) `Cargo.toml` + `tauri.conf.json` sürümünü yükselt, 2) kökteki `surum.txt`'yi yeni sürümle güncelle, 3) `uygulama` içinde `npm run tauri build`, 4) GitHub'da `v0.x.0` release oluştur + setup.exe'i asset olarak yükle. **Not:** GitHub API asset adlarındaki boşluk/Türkçe karakteri noktaya çeviriyor; ASCII ad (`Turkce_Yama_Rehberi_...`) ver, Türkçe olanı `label` alanına yaz (release sayfasında label görünür).
- ~~Workflow push için token'da `workflow` yetkisi şart~~ **Çözüldü (16 Ara):** "AT-Sync" token'ına `workflow` yetkisi eklendi; workflow commit'leri push edildi, Actions'daki ilk "Katalog denetimi" run'ı yeşil geçti.
- **Git credential helper sadeleştirildi:** global `.gitconfig`'de sistemden gelen "manager" helper sıfırlandı, yalnız "store" kaldı (çift hesap penceresi çıkmıyor). Artık düz `git push origin main` yeterli; token'ı URL'ye yazmaya gerek yok.
- Sürüm kontrolü yalnızca bilgi verir: `surum.txt`'deki numara kurulu sürümden büyükse "Yeni sürüm var" yazısı çıkar; indirme bağlantısı `releases/latest`'e gider.