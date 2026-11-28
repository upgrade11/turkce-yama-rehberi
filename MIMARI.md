# Mimari (v1) — Türkçe Yama Rehberi

Tarih: 2026-11-16 · Dayanak: `PLAN_V1.md` (adım 3) · Okuyucu: 8–12. adımları yapacak oturumlar.

**Kural:** Bu belge modüller arasındaki sözleşmedir. Bir modülün girdi/çıktısı değişecekse önce bu belge güncellenir; modüller birbirinin içini bilmez, yalnızca buradaki tiplerle konuşur.

> **Not — katalog şeması (adım 8'de düzeltildi, 2026-11-16):** Bölüm 3 artık `katalog\katalog.schema.json`'a göre. Önceki taslaktan farklar: kök alan `guncelleme_tarihi` → `katalog_tarihi`; kökte isteğe bağlı `ornek: bool` var; `Ekip.izin_durumu` dört değerli (`bilgilendirilmedi` eklendi); `Yama.steam_build_id` metin değil **sayı** (`u64`), bu yüzden `YukluOyun.build_id`, `YamaKarti.beklenen_build/mevcut_build` de sayı; `Oyun.epic_id` yalnızca Epic `AppName` (bu yüzden `YukluOyun.epic_kimlikleri` → tek `epic_id`, `CatalogNamespace`/`CatalogItemId` taşınmaz); `exe_adlari` ve `Yama.uyarilar` katalogda isteğe bağlı (`Option<Vec>`); linkler yalnızca `https`. Şema ile bu belge çelişirse **şema kazanır**. Kod: `uygulama\src-tauri\src\tipler.rs` + `uygulama\src\api\tipler.ts`.

> **Not — şema 2 (K1, 2026-11-17):** `sema_surumu` 1 veya 2. Şema 2 yamaya isteğe bağlı `kurulum` alanı ekler (tek tıkla kur/kaldır). Sözleşme ve akışlar `KURMA_PLANI.md`'de; kurallar `katalog\SEMA_NOTLARI.md`'de. Uygulama tarafı (tipler, `dogrulama.rs`, `kurulum/` modülü) K2–K7 adımlarında yapılır; aşağıdaki bölüm 3 ve 7'deki şema 2 satırları o adımların hedefidir.

---

## 1) Klasör yapısı

Uygulama, katalog ve veri klasörlerinden ayrı durur: `C:\AG_Local\turkce-yama\uygulama\`.

```
uygulama/
├─ package.json, vite.config.ts, tsconfig.json
├─ src/                          ← React + TypeScript (arayüz)
│  ├─ main.tsx, App.tsx
│  ├─ api/
│  │  ├─ tipler.ts               ← Rust tiplerinin birebir TS karşılığı (bölüm 3)
│  │  ├─ komutlar.ts             ← invoke() çağrılarının TEK yeri
│  │  └─ ornek_veri.ts           ← Rust hazır olmadan arayüzü besleyen sahte veri
│  ├─ bilesenler/                ← OyunListesi, OyunSatiri, YamaKarti, Filtreler, DurumCubugu, ElleEkle
│  ├─ mantik/filtre.ts           ← "sadece ücretsiz", "sadece elle" (saf fonksiyon)
│  └─ __testler__/
├─ src-tauri/                    ← Rust (arka plan)
│  ├─ Cargo.toml, tauri.conf.json, build.rs
│  ├─ capabilities/varsayilan.json   ← izinler (bölüm 7)
│  ├─ (katalog_gomulu yok: build.rs katalog/katalog.json dosyasını derlemede gömer)
│  ├─ src/
│  │  ├─ main.rs, lib.rs         ← komut kaydı, durum (state) kurulumu
│  │  ├─ komutlar.rs             ← Tauri command'ları: ince katman, iş yapmaz, modülleri çağırır
│  │  ├─ tipler.rs               ← ortak veri tipleri (bölüm 3)
│  │  ├─ hata.rs                 ← UygulamaHatasi
│  │  ├─ tarayici/  mod.rs, steam.rs, vdf.rs, epic.rs, gog.rs, elle.rs, kayit_defteri.rs
│  │  ├─ katalog/   mod.rs, indirme.rs, saklama.rs, dogrulama.rs
│  │  └─ eslestirme/ mod.rs, surum.rs
│  └─ tests/ornekler/            ← sahte manifest dosyaları (bölüm 6)
│     ├─ steam/ epic/ gog/ elle/
│     └─ katalog/                ← geçerli, bozuk, eksik alanlı örnek kataloglar
```

`tipler.rs` ve `api/tipler.ts` **adım 8'de** bu belgedeki haliyle yazılır. Böylece 9, 10, 11, 12 aynı anda başlayabilir.

---

## 2) Modüller ve sınırları

| Modül | Ne yapar | Girdi | Çıktı | Başka modül çağırır mı? |
|---|---|---|---|---|
| **tarayici** (adım 9) | Yüklü oyunları bulur | Kayıt defteri, mağaza klasörleri, elle eklenenler listesi | `TaramaSonucu` | Hayır |
| **katalog** (adım 10) | İndirir, doğrular, saklar, internetsiz çalışır | Katalog adresi, uygulama veri klasörü, gömülü kopya | `KatalogDurumu` | Hayır |
| **eslestirme** (adım 11) | Oyunları yamalarla eşler, sürüm uyarısı verir | `Vec<YukluOyun>` + `Katalog` | `Vec<OyunEslesmesi>` | Hayır (saf fonksiyon, dosya/ağ yok) |
| **komutlar** (adım 8 iskelet, 11 doldurur) | Üçünü sırayla çağırır, arayüze verir | Arayüzden gelen çağrı | Bölüm 4'teki dönüş tipleri | Evet, üçünü |
| **arayuz** (adım 12) | Listeyi, kartları, filtreleri gösterir | Komut sonuçları | Ekran | Yalnızca `api/komutlar.ts` |

### tarayici
- Her mağaza ayrı dosya, aynı imza: `fn tara(kok: &Path) -> MagazaSonucu`. Mağazanın **nerede** olduğunu bulmak (kayıt defteri) ayrı fonksiyondur: `fn konum_bul(kd: &dyn KayitDefteri) -> Option<PathBuf>`. Testler sahte klasör ve sahte kayıt defteri verir.
- **Steam:** `HKCU\Software\Valve\Steam\SteamPath` (yoksa `HKLM\SOFTWARE\WOW6432Node\Valve\Steam\InstallPath`) → `steamapps\libraryfolders.vdf` → her kütüphanede `steamapps\appmanifest_*.acf`. Okunan: `appid`, `name`, `installdir`, `buildid`. VDF küçük bir metin biçimi; `vdf.rs` içinde basit okuyucu.
- **Epic:** `C:\ProgramData\Epic\EpicGamesLauncher\Data\Manifests\*.item` (JSON). Okunan: `DisplayName`, `InstallLocation`, `AppName`, `CatalogNamespace`, `CatalogItemId`, `AppVersionString`. Hangisinin katalogdaki `epic_id` olduğuna şema karar verir; tarayıcı üçünü de taşır.
- **GOG:** `HKLM\SOFTWARE\WOW6432Node\GOG.com\Games\<id>` (`gameID`, `gameName`, `path`); klasördeki `goggame-*.info` varsa adı oradan doğrular.
- **Elle:** kullanıcı klasör seçer → klasör ve 2 alt seviyede `.exe` adları toplanır → `elle_oyunlar.json`'a (uygulama veri klasörü) kaydedilir. Tanıma eşleştirmenin işidir; tarayıcı yalnızca exe adlarını verir.
- Aynı oyun iki mağazada çıkarsa ikisi de listelenir (birleştirme yok).

### katalog
- Sıra: **internet → saklanan kopya → gömülü kopya.** Her açılışta bir kez internete bakar; kullanıcı "Yenile" ile tekrar ister.
- İndirilen dosya önce doğrulanır, **geçerliyse** saklanan kopyanın yerine yazılır (geçici dosyaya yaz → yeniden adlandır; yarım dosya kalmaz). Geçersizse eski kopya korunur.
- Doğrulama (`dogrulama.rs`): JSON okunuyor mu, `sema_surumu` programın tanıdığı sürüm mü, zorunlu alanlar dolu mu, yamaların `oyun_id`/`ekip_id`'si gerçekten var mı. Tam şema denetimi GitHub tarafında (adım 7); program yalnızca çökmemek için gereken kadarını yapar.
- Adres sabit, kodda: `https://raw.githubusercontent.com/<depo>/main/katalog.json` (depo adı adım 7'de belli olur). Zaman aşımı 10 sn, boyut sınırı 5 MB.
- Son geçerli katalog Tauri durumunda (`Mutex<Option<Katalog>>`) tutulur; her komutta diskten tekrar okunmaz.

### eslestirme
- Mağaza kimliğiyle eşleşir, **ada göre asla**: Steam → `steam_appid`, Epic → `epic_id`, GOG → `gog_id`. Elle eklenen → `exe_adlari` (büyük/küçük harf duyarsız).
- Oyun katalogda var, `resmi_turkce = true` → durum `ResmiTurkce`, yama gösterilmez.
- Sürüm uyarısı (`surum.rs`), **yalnızca Steam:** yamada `steam_build_id` var ve oyunun `build_id`'si farklı → `Farkli`; aynı → `Uyumlu`; yamada yok → `Bilinmiyor`. Epic/GOG/elle → `Desteklenmiyor` (ekranda gösterilmez).
- Kartların sırası: ücretsiz önce, sonra son güncelleme tarihi yeni olan önce. Filtre arayüzdedir.

### arayuz
- Rust'a yalnızca `api/komutlar.ts` üzerinden ulaşır; bileşenler `invoke` çağırmaz.
- Rust hazır değilken `ornek_veri.ts` ile çalışır (tek satır anahtarla değişir).
- Ekranlar: Oyunlarım listesi (yamalı olanlar üstte), oyun seçilince yan yana yama kartları, üstte filtreler, altta durum çubuğu ("Katalog: 16 Kasım, internetten" / "İnternet yok, son kopya kullanılıyor").
- Kartta: ekip adı, ücret rozeti + `fiyat_notu`, yöntem rozeti, `oyun_surumu`, `guncelleme_tarihi`, `son_kontrol_tarihi`, `uyarilar`, sürüm uyarısı, "Ekip sayfasına git" düğmesi.

---

## 3) Veri tipleri

Rust'ta `serde` ile, TS'de birebir aynı adlarla (snake_case, çeviri yok). İsteğe bağlı alan Rust'ta `Option<T>`, TS'de `T | null`.

**Katalog tipleri** (`katalog.schema.json` ile uyumlu):

```
Katalog      { sema_surumu: u32, katalog_tarihi: String, ornek: Option<bool>,
               oyunlar: Vec<Oyun>, ekipler: Vec<Ekip>, yamalar: Vec<Yama> }
Oyun         { id, ad, steam_appid: Option<u32>, epic_id: Option<String>, gog_id: Option<String>,
               exe_adlari: Option<Vec<String>>, resmi_turkce: bool }
Ekip         { id, ad, site: Option, discord: Option, iletisim: Option,
               izin_durumu: "bilgilendirilmedi" | "bilgilendirildi" | "izin_verdi" | "istemiyor",
               not: Option }
Yama         { id, oyun_id, ekip_id, ucret: "ucretsiz" | "ucretli" | "erken_erisim_ucretli",
               fiyat_notu: Option, yontem: "makine" | "elle" | "karisik" | "bilinmiyor",
               oyun_surumu: Option, steam_build_id: Option<u64>, yama_surumu: Option,
               link, guncelleme_tarihi: Option<String> (sitede yazmıyorsa yok), son_kontrol_tarihi, uyarilar: Option<Vec<String>>,
               kurulum: Option<Kurulum> }                       // şema 2
Kurulum      { tur: "zip" | "exe" | "mod_yukleyici", izin_tarihi: String,
               dosya: Option<KurulumDosyasi>, hedef: Option<KurulumHedefi>,
               izinli_uzantilar: Option<Vec<String>>, notlar: Option<Vec<String>> }
KurulumDosyasi { url: String, sha256: String, boyut: u64 }
KurulumHedefi  { kok: "oyun_klasoru", alt_klasor: Option<String>, kontrol_dosyasi: String,
                 zip_ic_kok: Option<String> }
```
Kurulabilirlik: `kurulum.tur == "zip"` **ve** `Ekip.izin_durumu == "izin_verdi"`; değilse kart yalnızca link gösterir.
`izin_durumu = "istemiyor"` olan ekibin yamaları eşleştirmede **atlanır**.

**Uygulama tipleri:**

```
Magaza        = "steam" | "epic" | "gog" | "elle"
YukluOyun     { kimlik: String,            // "steam:570", "epic:<AppName>", "elle:<sıra no>"
                magaza: Magaza, ad: String, klasor: String,
                steam_appid: Option<u32>, build_id: Option<u64>,
                epic_id: Option<String>, gog_id: Option<String>,
                exe_adlari: Vec<String> }
MagazaDurumu  { magaza, durum: "bulundu" | "yuklu_degil" | "okunamadi",
                oyun_sayisi: u32, atlanan_dosya: u32 }
TaramaSonucu  { oyunlar: Vec<YukluOyun>, magazalar: Vec<MagazaDurumu> }

KatalogKaynagi = "internet" | "saklanan" | "gomulu"
KatalogDurumu { katalog: Katalog, kaynak: KatalogKaynagi,
                indirme_tarihi: Option<String>, uyari: Option<UyariKodu> }

SurumUyarisi  = "uyumlu" | "farkli" | "bilinmiyor" | "desteklenmiyor"
YamaKarti     { yama: Yama, ekip: Ekip, surum_uyarisi: SurumUyarisi,
                beklenen_build: Option<u64>, mevcut_build: Option<u64> }
EslesmeDurumu = "yama_var" | "yama_yok" | "resmi_turkce" | "katalogda_yok"
OyunEslesmesi { oyun: YukluOyun, katalog_oyun_id: Option<String>,
                durum: EslesmeDurumu, kartlar: Vec<YamaKarti> }

OyunlarimSonucu { eslesmeler: Vec<OyunEslesmesi>, magazalar: Vec<MagazaDurumu>,
                  katalog_kaynagi: KatalogKaynagi, katalog_tarihi: String,
                  uyarilar: Vec<UyariKodu>, kartsiz_kurulumlar: Vec<KartsizKurulum> }

// Kurma (ayrıntı: KURMA_PLANI.md)
YamaKarti      += { kurulum_durumu: KurulumDurumu, kurulu_surum: Option<String>,
                    kurulum_tarihi: Option<String>, oyun_guncellendi: bool }
KartsizKurulum  { oyun_kimlik, oyun_adi, yama_id, ekip_adi: Option<String>,
                  yama_surumu: Option<String>, tarih, durum: KurulumDurumu }  // kartı kalmayan kurulu yama
KaldirmaSonucu  { dokunulmayan: Vec<String> }
KurulumIlerleme { yama_id, asama, yuzde: u8 }          // `kurulum_ilerleme` olayı

UyariKodu       = "internet_yok" | "indirilen_katalog_bozuk" | "saklanan_katalog_bozuk"
                | "katalog_surumu_yeni"          // program güncellenmeli
                | "katalog_adresi_yok"           // çevrimiçi adres henüz ayarlanmadı (adım 13)
UygulamaHatasi  { kod: String, mesaj: String }   // mesaj Türkçe, kullanıcıya gösterilebilir
```

---

## 4) Veri akışı ve komutlar

```
Açılış ──► oyunlarim(guncelle=true)
              ├─ katalog::yukle()      → KatalogDurumu   (internet / saklanan / gömülü)
              ├─ tarayici::hepsini_tara() → TaramaSonucu (steam + epic + gog + elle)
              └─ eslestirme::eslestir(oyunlar, katalog) → Vec<OyunEslesmesi>
           ◄── OyunlarimSonucu ──► Arayüz: liste + kartlar + durum çubuğu
```

| Komut (Rust → TS) | Parametre | Dönüş | Not |
|---|---|---|---|
| `oyunlarim` | `guncelle: bool` | `OyunlarimSonucu` | Ana komut. `guncelle=false` → internete gitmez. |
| `katalogu_yenile` | — | `KatalogDurumu` | "Yenile" düğmesi; ardından arayüz `oyunlarim(false)` çağırır. |
| `elle_oyun_ekle` | `klasor: String` | `YukluOyun` | Klasörü arayüz, dialog eklentisiyle seçtirir. |
| `elle_oyun_sil` | `kimlik: String` | `()` | Yalnızca kendi listemizden siler, oyuna dokunmaz. |
| `yama_kur` | `yama_id, oyun_kimlik` | `()` | Kurar / günceller / yeniden kurar. İlerleme `kurulum_ilerleme` olayıyla. |
| `yama_kaldir` | `yama_id, oyun_kimlik` | `KaldirmaSonucu` | Kaldır / "Geri al" / "Kaydı temizle". Katalog gerekmez. |
| `kurulum_iptal` | — | `()` | Süren kurulumun indirmesini keser. Aynı anda tek işlem. |
| `link_ac` | `url: String` | `()` | Bölüm 7'deki denetimden geçerse varsayılan tarayıcıda açar. |
| `program_surumu` | — | `{ mevcut, en_yeni: Option }` | Adım 14 doldurur; 8'de boş iskelet. |

Tüm komutlar `Result<T, UygulamaHatasi>` döner. Kısmi sorunlar (bir mağaza yok, bir dosya bozuk) **hata değildir**; sonucun içinde durum/uyarı olarak gelir.

---

## 5) Hata durumları

| Durum | Ne olur | Kullanıcı ne görür |
|---|---|---|
| Mağaza yüklü değil (kayıt yok / klasör yok) | `MagazaDurumu.durum = yuklu_degil`, tarama sürer | Ayarlar/durum alanında "Epic bulunamadı" (gri, hata değil) |
| Mağaza var ama okunamıyor (izin, kilitli dosya) | `okunamadi`, diğer mağazalar sürer | "GOG listesi okunamadı" |
| Tek manifest dosyası bozuk | Dosya atlanır, `atlanan_dosya += 1`, günlüğe dosya adı yazılır | Hiçbir şey (sayı durum alanında) |
| Elle eklenen klasör silinmiş | Oyun listede kalır, "klasör bulunamadı" işaretiyle | Satırda uyarı + "Listeden çıkar" |
| Katalog adresi henüz ayarlanmadı (yer tutucu) | İnternete gidilmez, saklanan/gömülü kopya, uyarı `katalog_adresi_yok` | "Çevrimiçi liste henüz ayarlanmadı, programla gelen liste kullanılıyor" |
| İnternet yok / zaman aşımı | Saklanan kopya, uyarı `internet_yok` | "İnternet yok, 12 Kasım tarihli liste gösteriliyor" |
| İndirilen katalog bozuk | Eski kopya korunur, uyarı `indirilen_katalog_bozuk` | "Yeni liste alınamadı, önceki liste gösteriliyor" |
| Saklanan katalog da bozuk | Gömülü kopya, saklanan silinip bir sonraki geçerli indirmede yeniden yazılır | "Programla gelen liste gösteriliyor" |
| Katalog `sema_surumu` programdan yeni | Okunabiliyorsa kullanılır, okunamıyorsa saklanan/gömülü; uyarı `katalog_surumu_yeni` | "Programın yeni sürümünü indirin" |
| Gömülü katalog bozuk | Olmamalı: derleme öncesi test bunu yakalar | — |
| `link_ac` reddedildi | `UygulamaHatasi` | "Bu bağlantı açılamadı" |

Program hiçbir durumda çökmemeli; en kötü ihtimalle boş liste + açıklayıcı mesaj.
Günlük: `tauri-plugin-log`, uygulama günlük klasörüne; yalnızca yerel, dışarı gönderilmez.

---

## 6) Test yaklaşımı

- **Tarayıcı (adım 9):** Gerçek bilgisayara bağlı test yok. `tests/ornekler/` altında sahte klasörler:
  - `steam/`: 2 kütüphaneli `libraryfolders.vdf`, 3 `appmanifest_*.acf` (biri bozuk, biri `buildid`siz), boş kütüphane.
  - `epic/`: 2 geçerli `.item`, 1 bozuk JSON, 1 `InstallLocation`ı olmayan.
  - `gog/`: sahte `goggame-*.info`; kayıt defteri `KayitDefteri` arayüzünün sahte sürümüyle verilir.
  - `elle/`: iç içe klasörlerde `.exe` adlı boş dosyalar.
  - Her mağaza için ayrıca "klasör yok" testi → `yuklu_degil`.
  - Gerçek bilgisayarda deneme ayrı bir `#[ignore]` test olarak durur, elle çalıştırılır.
- **Katalog (adım 10):** İndirme `Indirici` arayüzüyle soyutlanır; testte sahte indirici. Senaryolar: internet var/yok, indirilen bozuk → eski kalır, saklanan bozuk → gömülü, yarım yazma olmaz. Ayrıca `katalog_gomulu.json` doğrulamadan geçer testi.
- **Eşleştirme (adım 11):** Saf fonksiyon; adım 2'nin 3 oyunluk örnek kataloğu + elle kurulmuş `YukluOyun` listeleri. Kenar durumlar: `resmi_turkce`, ekip `istemiyor`, build farklı/aynı/yok, exe büyük/küçük harf, aynı oyun iki mağazada.
- **Arayüz (adım 12):** Vitest ile `filtre.ts`; bileşenler `@tauri-apps/api/mocks` (`mockIPC`) ve `ornek_veri.ts` ile.
- `cargo test` ve `npm test` tek komutla çalışabilir olmalı (adım 8 kurar).

---

## 7) Güvenlik ilkeleri

1. **Yalnızca okuma.** Oyun ve mağaza klasörlerine, kayıt defterine hiçbir şey yazılmaz. Program yalnızca kendi uygulama veri klasörüne yazar (`katalog.json`, `elle_oyunlar.json`, günlük).
2. **Yönetici izni yok.** Kurulum kullanıcı düzeyinde (`asInvoker`, Tauri varsayılanı); HKLM yalnızca okunur. Hiçbir işlem yükseltme istemez.
3. **Bulunan hiçbir dosya çalıştırılmaz.** `.exe` adları yalnızca tanıma için okunur.
4. **Dış linkler varsayılan tarayıcıda açılır**, program penceresinde asla. `link_ac` Rust'ta denetler: şema `https`/`http`, adres geçerli; ardından `tauri-plugin-opener` ile açar. Arayüze opener izni verilmez; tek yol bu komuttur.
5. **En az izin (capabilities):** `core:default` + dialog'da yalnızca klasör seçme. `fs`, `shell`, `http` eklentileri arayüze **açılmaz**; dosya ve ağ işleri Rust'ta.
6. **Ağ:** Yalnızca katalog adresine (ve adım 14'te sürüm kontrolüne) HTTPS ile gidilir. Kişisel bilgi, oyun listesi veya kullanım verisi gönderilmez.
7. **Katalog verisi güvenilmez sayılır:** Metinler arayüzde düz metin gösterilir (HTML olarak yorumlanmaz); linkler 4. maddedeki denetimden geçer.
8. **Sıkı CSP:** Pencere yalnızca programın kendi dosyalarını yükler; uzak betik/sayfa yok.
9. **Şema 2 kurulum istisnası (K3–K7):** Madde 1'in "oyun klasörüne yazılmaz" kuralı yalnızca kullanıcının "Kur" / "Kaldır" düğmesiyle başlattığı, `KURMA_PLANI.md` bölüm 3–4'e uyan işlemler için gevşer: yalnızca izinli alan adından indirme, SHA-256 doğrulaması, zip içi yol denetimi, önce yedek, yönetici izni yok, hiçbir dosya çalıştırılmaz. Arayüz yalnızca `yama_id` + `oyun_kimlik` gönderir; yol/adres/özet Rust'ta katalogdan okunur.

---

## 8) Paralel çalışma özeti

- **Adım 8** iskeleti kurar: klasörler, `tipler.rs` / `tipler.ts`, boş komutlar (sahte veri döner), `ornek_veri.ts`, test komutları, capabilities.
- Ardından **9 (tarayici)**, **10 (katalog)**, **11 (eslestirme)**, **12 (arayuz)** aynı anda yürüyebilir: her biri yalnızca kendi klasörüne ve bölüm 3'teki tiplere bağlı. 11 sahte `YukluOyun` + örnek katalogla, 12 `ornek_veri.ts` ile çalışır.
- `komutlar.rs` içindeki gerçek bağlantıyı (sahte veri yerine modülleri çağırmak) 11. adım yapar.
- Tip değişikliği gerekirse: önce bu belge, sonra `tipler.rs` + `tipler.ts` birlikte.

---

## 9) Steam son güncelleme tarihi (uyumluluk zaman çizgisi)

Komut: `steam_son_guncelleme(klasor: string, steam_appid: number) -> number | null`
(`invoke("steam_son_guncelleme", { klasor, steamAppid })`). `klasor` = `YukluOyun.klasor`. Dönen değer: `appmanifest_<appid>.acf` içindeki `LastUpdated` (Unix saniyesi, oyunun bu bilgisayarda en son güncellenmesi); alan yok/bozuksa `null`. Yalnızca yerel okuma, ağ yok. Kod: `tarayici/steam_tarih.rs`.
