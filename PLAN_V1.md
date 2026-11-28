# İlk Sürüm Planı (v1) — Türkçe Yama Rehberi

Tarih: 2026-11-16 · Dayanak: `NOTLAR.md`, `RAKIP_INCELEME.md`

**Tek cümle:** Program bilgisayardaki oyunları bulur, her oyun için Türkçe yaması olan **tüm ekipleri yan yana** gösterir ve oyuncuyu ekibin kendi sayfasına yönlendirir. Rakip (Makine Launcher) yalnızca kendi yamalarını gösteriyor; asıl farkımız bu.

---

## 1) Kapsam

**v1'de olacaklar**
- Steam, Epic ve GOG'da yüklü oyunları otomatik bulma. Bulunamayan oyun için "klasör seçerek elle ekle".
- Her oyun için yama kartları, yan yana: ekip adı, **ücretsiz / ücretli / erken erişim ücretli**, **makine / elle / karışık** çeviri, uyumlu oyun sürümü, son güncelleme tarihi, ekip sayfası linki.
- Sürüm uyarısı (yalnızca Steam): "Yama X sürümüyle test edildi, sizdeki sürüm farklı" uyarısı. Steam her oyunun sürüm numarasını (build id) dosyada tutuyor, bunu okuyabiliyoruz.
- Filtre: "sadece ücretsiz", "sadece elle çeviri".
- Katalog internetten kendiliğinden güncellenir; internet yoksa son indirilen kopya kullanılır.
- "Bu oyunun yaması eksik/yanlış" bildirimi: bir form linki (hesap veya giriş yok).
- Programın yeni sürümü çıkınca "yeni sürüm var" uyarısı.
- 20–30 popüler oyun.

**Bilerek dışarıda bırakılanlar (sonraki sürümlere)**
- **Programın içinden kurma/kaldırma.** v1 yalnızca link verir. Dosya dağıtmıyoruz, böylece izin sorunu ve antivirüs yanlış alarmı riski çok küçülür. İzin veren ekipler için kurma özelliği v2'de gelir (GG yamasındaki yedekle-kur-geri al mantığıyla).
- Xbox/Game Pass, EA app, Ubisoft Connect taraması.
- Kullanıcı hesabı, forum, oylama, yorum.
- Epic ve GOG için sürüm karşılaştırması (bu mağazalar sürüm bilgisini düzenli tutmuyor).
- "Oyun güncellendi" bildirimini program kapalıyken gönderme.
- Linux/Mac, kendi çevirimizi yapmak, reklam veya ücretli özellik.

---

## 2) Teknoloji seçimi

**Öneri: Tauri 2** (Windows masaüstü uygulaması yapma aracı). Görünen arayüz web teknolojisiyle (**React + TypeScript**), dosya ve kayıt defteri okuma gibi arka plan işleri **Rust** diliyle yazılır.

**Gerekçe:** Kurulum dosyası küçük olur (~5–10 MB; benzer araç Electron'da ~100 MB), Windows 10/11'de gereken tarayıcı motoru (WebView2) zaten yüklü gelir, modern ve hızlı arayüz kolay yapılır, Python ile paketlenen programlara göre antivirüs yanlış alarmı daha az görülür. Yapay zekâ modelleri bu araçlarla iyi kod yazıyor.

---

## 3) Katalog (yama listesi)

**Nerede tutulur:** Herkese açık bir GitHub deposunda (kod/dosya saklama sitesi) tek bir `katalog.json` dosyası. JSON, programların kolay okuduğu düz metin bir liste biçimidir.

**Nasıl güncellenir:**
1. Bir yama eklenince veya değişince `katalog.json` düzenlenir (elle veya bir model tarafından).
2. GitHub kaydetmeden önce dosyayı otomatik denetler: eksik alan, bozuk link, yanlış tarih varsa kaydı reddeder.
3. Program her açılışta güncel dosyayı indirir, bilgisayarda saklar. İnternet yoksa saklanan kopyayı, o da yoksa programla gelen kopyayı kullanır.
4. Ayda bir "link kontrolü": tüm linkler otomatik denenir, kırık olanlar listelenir.

Program güncellemesi gerekmeden katalog güncellenir. Sunucu parası yok.

**Alanlar:**

| Kayıt | Alanlar |
|---|---|
| **Oyun** | `id`, `ad`, `steam_appid`, `epic_id`, `gog_id`, `exe_adlari` (elle eklenen oyunu tanımak için), `resmi_turkce` (oyunun kendi Türkçesi var mı) |
| **Ekip** | `id`, `ad`, `site`, `discord`, `iletisim`, `izin_durumu` (bilgilendirildi / izin verdi / istemiyor), `not` |
| **Yama** | `id`, `oyun_id`, `ekip_id`, `ucret` (ucretsiz / ucretli / erken_erisim_ucretli), `fiyat_notu` (örn. "249,9 TL"), `yontem` (makine / elle / karisik), `oyun_surumu` (yazı olarak, örn. "1.16"), `steam_build_id` (varsa), `yama_surumu`, `link`, `guncelleme_tarihi`, `son_kontrol_tarihi`, `uyarilar` (örn. "çevrimiçi mod kapanır") |

Bir oyunun birden çok yaması olabilir; aynı ekibin aynı oyuna tek yaması olur. Fiyatların yanında "son kontrol tarihi" görünür, böylece eski bilgi yanıltmaz.

---

## 4) Yüklü oyunları bulma

| Mağaza | Nereden okunur | Ne verir |
|---|---|---|
| **Steam** | Kayıt defterinde (Windows'un ayar veritabanı) Steam klasörü → `steamapps\libraryfolders.vdf` tüm kütüphane klasörlerini listeler → her klasörde `appmanifest_*.acf` dosyaları | Oyun no (appid), ad, klasör, **sürüm no (buildid)** |
| **Epic** | `C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests\*.item` dosyaları (JSON) | Ad, klasör, Epic oyun kimliği, sürüm yazısı |
| **GOG** | Kayıt defteri `HKLM\SOFTWARE\WOW6432Node\GOG.com\Games\` + oyun klasöründeki `goggame-*.info` | GOG oyun no, ad, klasör |

Eşleştirme mağaza kimliğiyle yapılır (ada göre değil; adlar mağazadan mağazaya değişiyor). Elle eklenen oyun `.exe` adına göre tanınır. Yalnızca okuma yapılır, hiçbir dosya değiştirilmez; yönetici izni gerekmez.

---

## 5) İlk 20–30 oyun ve ekip listesini toplama

1. **Ekip listesi:** Makine Çeviri, Calypso, Sinnerclown, Apex, Anonymous Çeviri ile başla. Techolay rehberi ve Technopat/DonanımHaber forumlarından aktif diğer ekipleri ekle. Her ekip için site, Discord, ücret modeli not edilir.
2. **Her ekibin yama listesi:** Ekiplerin kendi sitelerinden oyun adı, ücret, yöntem, sürüm, tarih, link toplanır. Her ekip ayrı bir iş, aynı anda yapılabilir.
3. **Oyun seçimi:** Öncelik, **2 veya daha çok ekibin yaması olan** popüler oyunlarda (yan yana gösterme farkı en iyi orada görünür). Steam popülerliği ve Türk forumlarında en çok sorulanlar ikinci ölçüt. Resmî Türkçesi olan oyunlar listeye girmez.
4. **Ramazan onayı:** Aday liste (~35 oyun) Ramazan'a sunulur, 20–30'u seçilir.
5. **Doğrulama:** Her yama linki açılıp kontrol edilir; ücret ve sürüm bilgisi sitedekiyle karşılaştırılır.
6. **Ekipleri bilgilendirme:** Yayından önce her ekibe kısa bir mesaj: "Yamanızı kendi sayfanıza link vererek, adınızla gösteriyoruz; istemezseniz kaldırırız." Mesajı Ramazan gönderir.

---

## 6) Uygulama adımları

Her adım ayrı bir oturuma verilebilir. "Önce" sütunu, hangi adımın bitmesi gerektiğini söyler; önkoşulu olmayan adımlar aynı anda yürütülebilir.

| # | Adım | Önce | Model | Bitti sayılır |
|---|---|---|---|---|
| 1 | Ekiplerin yama kataloglarını topla (ekip başına bir iş) | — | **Sonnet** | Her ekip için tablo: oyun, ücret, yöntem, sürüm, tarih, link |
| 2 | Katalog yapısını kesinleştir: `katalog.json` biçimi + otomatik denetim kuralları (JSON Schema) | — | **Opus** | Şema dosyası + 3 örnek oyunluk deneme verisi |
| 3 | Genel mimari: klasör yapısı, tarama → eşleştirme → ekran veri akışı, hata durumları | — | **Opus** | Kısa mimari notu (`MIMARI.md`) |
| 4 | Aday oyun listesini çıkar (2+ ekibi olan popüler oyunlar) | 1 | **Sonnet** | ~35 oyunluk liste; **Ramazan 20–30'unu seçer** |
| 5 | Seçilen oyunları `katalog.json`'a aktar | 2, 4 | **Haiku** | Denetimden geçen dosya |
| 6 | Linkleri ve bilgileri doğrula | 5 | **Sonnet** | Kırık/yanlış kayıt listesi düzeltilmiş |
| 7 | GitHub deposu + otomatik denetim + aylık link kontrolü | 2 | **Sonnet** | Hatalı kayıt reddediliyor, link raporu çalışıyor |
| 8 | Tauri proje iskeleti (boş pencere açılıyor, kurulum dosyası üretiliyor) | 3 | **Sonnet** | Çalışan boş uygulama |
| 9 | Oyun tarayıcı: Steam, Epic, GOG + elle ekleme | 8 | **Sonnet** | Ramazan'ın bilgisayarındaki oyunları doğru listeler; testleri var |
| 10 | Katalog indirme, saklama, internetsiz çalışma | 7, 8 | **Sonnet** | İnternet kesikken de liste görünür |
| 11 | Eşleştirme + Steam sürüm uyarısı | 9, 10 | **Sonnet** | Yüklü oyunlar kendi yamalarıyla eşleşiyor |
| 12 | Arayüz: "Oyunlarım" listesi, yan yana yama kartları, filtreler | 11 | **Sonnet** | Gerçek veriyle çalışan ekran |
| 13 | Mimari ve kod denetimi (tarayıcı, eşleştirme, güvenlik) | 12 | **Opus** | Bulunan sorunlar düzeltilmiş |
| 14 | Kurulum dosyası, "yeni sürüm var" uyarısı, antivirüs testi (VirusTotal) | 12 | **Sonnet** | İndirilip kurulabilen `.exe` |
| 15 | Ekiplere bilgilendirme mesajı taslağı | 4 | **Haiku** | Mesaj metni; **Ramazan gönderir** |
| 16 | Ramazan'ın bilgisayarında son deneme + hata listesi | 13, 14 | **Sonnet** | Deneme listesi tamam, kalan hatalar yazılı |

**Aynı anda başlatılabilecekler:** 1, 2 ve 3. Ardından 7 ve 8 paralel gider.

**Kurma (v2) durumu (2026-11-28):** Tek tıkla kurma için `KURMA_PLANI.md` K1–K8 ve K10 tamam (sürüm 0.3.0). K9 (gerçek yamayla elle deneme) henüz yapılmadı, ekip izni bekleniyor; gerçek oyunda denenmedi. Kurma metinleri: `KURMA_METINLERI.md`. Kötü niyetli test zip'leri: `uygulama/araclar/kotu_zip_uret.py`.

**Model mantığı:** Haiku = elle kopyalama gibi mekanik işler (ucuz). Sonnet = standart kod ve araştırma. Opus = her şeyin dayandığı kararlar (veri yapısı, mimari) ve son denetim.

---

## Riskler (kısa)
- **Ekip tepkisi:** Ücretli yamaları olan ekipler (Apex, Anonymous) gösterilmekten hoşlanmayabilir. Çözüm: yalnızca link + ekip adı; isteyen ekip kaldırılır.
- **Bilgi eskimesi:** Fiyat ve sürüm değişir. Çözüm: "son kontrol tarihi" alanı + aylık link kontrolü + kullanıcı bildirim formu.
- **Rakip büyük:** 207 yama vs. bizim 30 oyun. Tek savunmamız çok ekipli gösterim; v1 bunu net göstermeli.
