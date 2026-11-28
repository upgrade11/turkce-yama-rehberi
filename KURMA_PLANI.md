# Kurma Planı — tek tıkla Türkçe yama kur / kaldır

Tarih: 2026-11-17 · Dayanak: `MIMARI.md`, `katalog\katalog.schema.json`, `NOTLAR.md` (GG yaması KUR.bat / GERI_AL.bat)
Kural: Bu belge kurma modülünün sözleşmesidir. `MIMARI.md` bölüm 3–4–7, uygulama adımında buna göre güncellenir.

---

## 0) GG yamasından alınanlar ve değiştirilenler

| GG betiği | Programda |
|---|---|
| Yedek yalnızca **yoksa** alınır (`if not exist ... .orijinal`), tekrar kurmak orijinali ezmez | **Aynen alınır.** |
| Yedek oyun klasörünün içinde (`pt.json.orijinal`) | Yedek **program veri klasöründe**. Oyun klasörü kirlenmez, Steam "dosyaları doğrula" yedeği silemez. |
| Geri alma = yedeği üstüne kopyala | Aynı, ayrıca yamanın **yeni eklediği** dosyalar silinir (GG'de yeni dosya yoktu). |
| Yönetici izni ister (`RunAs`) | **İstenmez** (bölüm 4.3). |
| Kayıt tutmaz | Her kurulumun kaydı tutulur (bölüm 3.1). |

---

## 1) Yama türleri ve v1 kapsamı

| Tür | Ne demek | v1 |
|---|---|---|
| `zip` | Arşivi açıp dosyaları oyun klasörüne kopyalamak | **Desteklenir** (tek tıkla kur/kaldır) |
| `exe` | Ekibin kurulum programı | Yalnızca link. Program çalıştırmaz (MIMARI 7.3 "hiçbir dosya çalıştırılmaz" korunur). |
| `mod_yukleyici` | BepInEx, MelonLoader, Unity Mod Manager vb. gerektirir | Yalnızca link + kartta "Mod yükleyici gerekir" uyarısı. |

Öneri onaylandı: önce `zip`. `exe` ve mod yükleyici ancak ileride, ayrı bir güvenlik denetiminden sonra.
`rar` / `7z` gelirse ekip izniyle **bizim tarafımızda zip'e çevrilip** barındırılır; programa yeni açıcı eklenmez.

---

## 2) Katalog şeması v2

`sema_surumu` 2 olur. Değişiklik **yalnızca ekleme**: eski program (v0.2) v2 kataloğu okuyabildiği için "katalog_surumu_yeni" uyarısıyla linkleri göstermeye devam eder (kod: `dogrulama.rs`, serde bilinmeyen alanı yok sayar). Bunu bir testle sabitle.

### 2.1 Yama'ya yeni isteğe bağlı alan: `kurulum`

```jsonc
"kurulum": {
  "tur": "zip",                          // "zip" | "exe" | "mod_yukleyici"
  "izin_tarihi": "2026-11-20",           // ekibin barındırma/kurma izni verdiği gün (kanıt)
  "dosya": {                             // tur = "zip" ise zorunlu
    "url": "https://dosya.<alan>/ekip-a/bg3-tr-1.4.zip",
    "sha256": "64 küçük onaltılık karakter",
    "boyut": 48211234                    // bayt; indirmede üst sınır olarak da kullanılır
  },
  "hedef": {
    "kok": "oyun_klasoru",               // v1'de tek değer; YukluOyun.klasor
    "alt_klasor": "Data/Localization",   // isteğe bağlı, göreli, ".." ve sürücü harfi yasak
    "kontrol_dosyasi": "bin/bg3.exe",    // oyun klasöründe bu yoksa kurulum başlamaz (yanlış klasör koruması)
    "zip_ic_kok": "TR_Yama"              // isteğe bağlı: zip'in içindeki bu klasörün içeriği kopyalanır
  },
  "izinli_uzantilar": [".dll"],          // isteğe bağlı: normalde reddedilen uzantılara açık izin (bölüm 4.2)
  "notlar": ["Kurduktan sonra oyunda dili İngilizce seçin."]   // isteğe bağlı, kullanıcıya gösterilir
}
```

### 2.2 Kurallar
- **İzin iki yerden kontrol edilir:** `Ekip.izin_durumu == "izin_verdi"` **ve** yamada `kurulum` var. Biri eksikse kart yalnızca "Ekip sayfasına git" gösterir. Ekip izni geri çekerse `kurulum` alanı silinir; daha önce kurulmuş yama kullanıcıda kalır, kaldırma her zaman çalışır.
- `tur` `exe` / `mod_yukleyici` ise `dosya` yazılmaz (yalnızca türü bilgi olarak taşır).
- `url` yalnızca `https`, ve izinli alan adlarından biri (bölüm 4.1). Şema `pattern` ile, program ayrıca kendi listesiyle denetler.
- `sha256` deseni `^[0-9a-f]{64}$`; `boyut` 1 bayt – 2 GB.
- Depolama yeri değişirse (ör. Cloudflare R2'ye geçiş) yalnızca `url` değişir; program depolamayı bilmez.
- Dosya adı yeni sürümde değişmeli (`...-1.4.zip`), aynı adın üstüne yazılmaz (önbellek ve sha256 karışmasın).

### 2.3 Yeni uygulama tipleri (MIMARI bölüm 3'e eklenecek)

```
KurulumDurumu = "kurulamaz" | "kurulabilir" | "kurulu" | "kurulu_eski" | "kurulu_bozulmus"
YamaKarti     += { kurulum_durumu: KurulumDurumu, kurulu_surum: Option<String> }
KurulumIlerleme { yama_id, asama: "indiriliyor" | "dogrulaniyor" | "yedekleniyor"
                  | "kopyalaniyor" | "bitti", yuzde: u8 }          // Tauri olayı (event)
```

---

## 3) Akışlar

### 3.1 Kurulum (`yama_kur(yama_id, oyun_kimlik)`)
1. **Ön kontrol:** izin var mı, oyun klasörü var mı, `kontrol_dosyasi` var mı, oyun çalışıyor mu (exe kilitliyse "Önce oyunu kapatın"), diskte boyut × 3 boş yer var mı, bu oyunda başka yama kurulu mu (varsa önce kaldırılması istenir; aynı oyuna iki yama üst üste kurulmaz).
2. **İndir:** `veri\indirilenler\<sha256>.zip.part` dosyasına, akış halinde (stream). `boyut`u aşan veri gelirse kesilir. **Kaldığı yerden sürer:** `.part` varsa `Range` ile devam edilir; sunucu `Range`'i yok sayarsa baştan başlanır. 60 sn hiç veri gelmezse zaman aşımı, yeniden deneme 1 kez. Aynı sha256 zaten varsa indirme atlanır.
3. **Doğrula:** SHA-256 tutmazsa dosya silinir, kurulum durur ("Dosya bozuk indi, tekrar deneyin"). Tutarsa `.part` → `.zip`.
4. **Plan çıkar:** zip'teki her girdi için hedef yol hesaplanır ve denetlenir (bölüm 4.2). Bir tanesi bile geçersizse **hiçbir şey yazılmadan** durur.
5. **Yedekle:** üzerine yazılacak her dosya `veri\yedekler\<oyun_kimlik>\<yama_id>\` altına aynı göreli yolla kopyalanır. Yeni eklenecek dosyalar listeye "yeni" diye yazılır. Önce **kayıt dosyası** (`kurulum.json`, durum `basladi`) yazılır, sonra kopyalama başlar.
6. **Kopyala:** her dosya önce `hedef.tr-yama-tmp` olarak yazılır, sonra yerine taşınır (yarım dosya kalmaz).
   Her dosya kopyalanmadan önce ve sonra `kurulum.json`'a işaretlenir (geri almada "hangi dosya yazıldı" tahmine kalmaz).
7. **Diskte doğrula:** yazılan her dosya gerçekten var mı ve sha256'sı zip'tekiyle aynı mı (antivirüs sessizce silebilir). Eksik/farklı varsa otomatik geri alınır, "Antivirüs dosyayı engellemiş olabilir" denir. Bu aynı zamanda "kurulum gerçekten değişiklik yaptı mı" ölçümüdür: hiçbir dosya değişmediyse kurulum başarılı sayılmaz.
8. **Kaydı kapat:** `kurulum.json` → durum `tamam`, içinde: yama_id, yama_surumu, sha256, tarih, Steam build_id, dosya listesi (göreli yol, yeni mi / değişti mi, kurulan dosyanın sha256'sı).

Kayıtlar: `veri\kurulumlar.json` (hangi oyunda ne kurulu, özet) + her yedek klasörünün içinde `kurulum.json` (ayrıntı). `kurulumlar.json` bozulur ya da silinirse yedek klasörlerindeki `kurulum.json`'lardan yeniden üretilir; tek bozuk dosya geri almayı kilitlemez. Yedek alınamazsa kurulum durur. Yedek (`veri`) ile oyun farklı sürücüdeyse boş yer iki sürücüde ayrı hesaplanır. İndirilen zip, kurulum başarılıysa silinir.

### 3.2 Kaldırma (`yama_kaldir(oyun_kimlik)`)
1. `kurulum.json` okunur. Oyun kapalı mı kontrol edilir. Kayıt yoksa ve dosyalar değişmişse kaldırma reddedilir (tahminle silme yapılmaz).
2. "değişti" dosyalar yedekten geri kopyalanır; "yeni" dosyalar silinir (yalnızca kayıttaki sha256 hâlâ aynıysa — kullanıcı sonradan değiştirdiyse dokunulmaz, raporda söylenir). Boşalan ve bizim açtığımız klasörler silinir.
3. Hepsi başarılıysa yedek klasörü ve kayıt silinir. Bir dosya geri yüklenemezse yedek **silinmez**, kullanıcıya hangi dosya olduğu söylenir, "Tekrar dene" sunulur.

### 3.3 Yarıda kalan kurulum (elektrik, çökme, kapatma)
- Açılışta `kurulum.json` durumu `basladi` olan kayıt aranır. Bulunursa kart **"Kurulum yarım kaldı"** gösterir ve tek seçenek sunar: **"Geri al"** (3.2'yi çalıştırır; yedeği alınmış ne varsa geri koyar, kopyalanmış yeni dosyaları siler). Yedek kopyalama bitmeden kopyalamaya geçilmediği için geri dönüş her zaman mümkündür.
- `.tr-yama-tmp` artıkları açılışta temizlenir; `.part` devam için 7 gün tutulur.
- **İptal ve yarım kalanlar günlüğe yazılır:** tarih, yama, hangi aşamada kaldı, geri alma sonucu (`veri\kurulum_gunlugu.jsonl`, yalnızca yerel).

### 3.4 Oyun güncellenince
- Steam güncellemesi yamalı dosyaların üstüne yazabilir. Program açılışta kurulu dosyaların sha256'sını (yalnızca kayıttakileri) kontrol eder:
  - Hepsi aynı → `kurulu`.
  - Bir kısmı değişmiş → `kurulu_bozulmus`: "Oyun güncellenmiş, yama bozulmuş olabilir. **Yeniden kur** / **Kaydı temizle**". Yeniden kurmadan önce eski yedek **atılır ve yeni yedek alınır** (oyunun yeni orijinal dosyaları artık bunlar; eski yedeği geri koymak oyunu bozar).
- Steam `build_id` kurulumdaki değerden farklıysa ve dosyalar sağlamsa yalnızca bilgi: "Oyun güncellendi, yama hâlâ kurulu".
- Katalogda daha yeni `yama_surumu` / sha256 varsa → `kurulu_eski`, kartta **"Güncelle"** (= kaldır + kur, tek işlem).
- Kullanıcıya kartta not: Steam "dosyaları doğrula" yamayı siler; program bunu bozulmuş olarak gösterir.

---

## 4) Güvenlik

### 4.1 İndirme kaynağı
- İzinli alan adları **programın içinde sabit** liste (ör. `dosya.<bizim-alan>`, ileride R2'nin özel alan adı). Katalog bu listeyi genişletemez. Liste değişirse program güncellenir.
- Yalnızca `https`, yönlendirme (redirect) en fazla 3 ve her adımda alan adı yine listede olmalı.
- SHA-256 asıl korumadır: katalog GitHub'dan HTTPS ile gelir, dosya başka yerde olsa bile sha256 tutmayan dosya kurulmaz. Katalog deposuna yazma yetkisi = kurulum yetkisi; depo 2 adımlı doğrulama ve korumalı dal ile kilitlenir.
- İleride (v2 sonrası): katalogu imzalamak (minisign) — GitHub hesabı ele geçse bile sahte dosya kurulmasın.

### 4.2 Zip içinden klasör dışına yazma (zip slip) ve diğer arşiv saldırıları
Her zip girdisi için, **hiçbir şey yazmadan önce**:
- Mutlak yol, sürücü harfi (`C:`), UNC (`\\`), `..` parçası, ters/düz eğik çizgi karışımıyla kaçış → **red**.
- Yol normalize edilir ve sonuç `hedef kök` + `alt_klasor` altında mı diye **bileşen bileşen** kontrol edilir (metin başlangıcı karşılaştırması değil).
- Windows'a özgü: `CON`, `NUL`, `AUX`, `COM1` vb. adlar, sondaki nokta/boşluk, `:` (alternatif veri akışı), 260+ karakter → red.
- Sembolik bağ (symlink) girdileri → red. Hedef yoldaki mevcut klasörlerden biri bağlantı (junction/symlink) ise → red.
- Sınırlar: en fazla 20.000 dosya, açılmış toplam boyut ≤ 4 GB ve sıkıştırma oranı ≤ 100 (zip bombası).
- Uzantı kara listesi uyarısı: zip içinde `.exe .dll .asi .bat .cmd .ps1 .vbs .scr .js .jar` varsa katalogda `kurulum.izinli_uzantilar` ile açıkça izinlenmemişse **red**; `.msi .msp .com .lnk .hta .reg .wsf .wsh .pif .cpl .jse .vbe .sys .drv .ocx` her durumda **red**. (Bazı yamalar `.dll`/`.asi` ister; bu durumda bilinçli onay katalogda görünür olur.)
- Kurulan dosyalar **çalıştırılmaz**.

### 4.3 Yönetici izni yok — Program Files
- Program hiçbir zaman yükseltme istemez (MIMARI 7.2 korunur).
- Yazma denemesi kurulumun 1. adımında yapılır (geçici boş dosya). Yazılamazsa (`C:\Program Files\...` gibi) kurulum başlamaz, kullanıcıya: "Bu oyun korumalı bir klasörde. Programı yönetici olarak açmadan kuramıyoruz. Seçenekler: oyunu Steam kütüphanesini `C:\Program Files` dışına (ör. `D:\SteamLibrary`) taşıyın, ya da ekip sayfasından elle kurun."
- Steam'in varsayılan `C:\Program Files (x86)\Steam` klasöründe çoğu kurulumda Steam kullanıcıya yazma izni verir; o yüzden "Program Files" yoluna bakarak değil, **gerçek yazma denemesiyle** karar verilir.
- "Yönetici olarak yeniden aç" düğmesi **v1'de yok** (bilinçli tercih; ileride ayrı denetimle düşünülür).

### 4.4 Antivirüs riskleri
- Program oyun klasörüne dosya yazdığı için Defender/antivirüs davranışsal uyarı verebilir. Önlemler: program kod imzalı olmalı (imza sertifikası ayrı karar — Ramazan'a sorulacak), indirilen dosyalar `veri` altında, rastgele değil anlaşılır adlarla tutulur, hiçbir dosya çalıştırılmaz.
- Antivirüs kopyalama sırasında dosyayı kilitleyebilir/silebilir → kopyalama hatası 3.2 ile otomatik geri alınır, kullanıcıya "Antivirüs dosyayı engellemiş olabilir" denir.
- Barındırılan her zip yüklenmeden önce VirusTotal'dan geçirilir (katalog denetim betiğine elle adım; sonuç `son_kontrol_tarihi` ile not edilir).

### 4.5 Arayüz sınırı
- Kurma/kaldırma yalnızca Rust'ta. Arayüz yalnızca `yama_id` + `oyun_kimlik` gönderir; **yol, adres veya sha256 arayüzden alınmaz**, hepsi Rust'taki geçerli katalogdan okunur. `fs` / `http` eklentileri yine arayüze açılmaz.

---

## 5) Arayüz akışı (Yama Pusulası kartı)

| Kurulum durumu | Kartta |
|---|---|
| `kurulamaz` | Bugünkü gibi "Ekip sayfasına git". `exe`/`mod_yukleyici` ise küçük not: "Kurulum programı / mod yükleyici gerekir". |
| `kurulabilir` | Birincil düğme **"Kur"** (boyutu yanında: "Kur · 46 MB") + ikincil "Ekip sayfası". |
| kuruluyor | Düğme yerine ilerleme çubuğu + aşama yazısı ("İndiriliyor %42", "Yedekleniyor", "Kopyalanıyor"). İndirme aşamasında "İptal" (iptal = 3.3 geri alma). Kopyalama sırasında iptal yok, kısa sürer. |
| `kurulu` | Yeşil rozet "Kurulu · v1.4" + **"Kaldır"** (ikincil). |
| `kurulu_eski` | "Güncelle" (birincil) + "Kaldır". |
| `kurulu_bozulmus` | Turuncu uyarı + "Yeniden kur" + "Kaydı temizle". |
| yarım kalmış | Kırmızı uyarı + tek düğme "Geri al". |

- "Kur"a basınca kısa onay penceresi: ekip adı, hedef klasör, "Değişen dosyaların yedeği alınır, istediğiniz zaman kaldırabilirsiniz", `kurulum.notlar` ve `uyarilar`. Sürüm uyarısı `farkli` ise ayrıca "Yama oyunun başka sürümü için yapılmış" uyarısı.
- Kaldır onayı: "Orijinal dosyalar geri konacak."
- Aynı anda tek kurulum; diğer kartlardaki "Kur" düğmeleri o sırada pasif.
- Zaman çizgisine yeni nokta: "Bu bilgisayarda kuruldu (tarih)".
- Oyun listesinde yamalı oyuna küçük "TR kurulu" işareti.

---

## 6) Uygulama adımları

Yeni Rust modülü: `src-tauri/src/kurulum/` (`mod.rs`, `indir.rs`, `zip_plan.rs`, `yedek.rs`, `kayit.rs`, `kontrol.rs`). Diğer modüller gibi saf ve test edilebilir; dosya sistemi gerçek geçici klasörlerde test edilir.

| # | İş | Model | Not |
|---|---|---|---|
| K1 | Şema v2: `kurulum` alanı, izinli alan adı deseni, sha256/boyut kuralları; `SEMA_NOTLARI.md`, MIMARI bölüm 3/4/7 güncelle | **Opus** | Sözleşme + güvenlik kuralı belirliyor. |
| K2 | `tipler.rs` / `tipler.ts` yeni tipler; `dogrulama.rs` sema 2'yi tanısın; "eski program v2'yi okur" testi; katalog örneklerine 1–2 sahte `kurulum` | **Sonnet** | |
| K3 | `indir.rs`: akışlı indirme, boyut sınırı, izinli alan adı + yönlendirme kontrolü, SHA-256, `.part`, **kaldığı yerden devam (`Range`)**, 60 sn veri gelmezse zaman aşımı | **Sonnet** | Sahte indiriciyle test; `Range`'i yok sayan sunucu vakası. |
| K4 | `zip_plan.rs`: zip girdilerinden yazma planı, zip slip / Windows adları / symlink / bomba / uzantı kontrolleri | **Sonnet** yazar, **Opus** denetler (K8) | En kritik dosya. Kötü niyetli örnek zip'lerle test (20+ vaka). |
| K5 | `yedek.rs` + `kayit.rs`: yedekle, kopyala (tmp → taşı), dosya dosya işaretli `kurulum.json`, **yazılanlar diskte mi + sha256 doğrulaması**, kaldırma, yarım kurulum geri alma, **`kurulumlar.json`'ı yedek klasörlerinden yeniden üretme**, **iptal/yarım kalanları günlüğe yazma**, açılış temizliği | **Sonnet** | Her adımda "burada elektrik kesilirse" testi; antivirüsün sildiği dosya vakası. |
| K6 | `kontrol.rs`: oyun çalışıyor mu, yazma denemesi, boş yer (iki sürücü ayrı), kurulu dosya sha256 kontrolü → `KurulumDurumu`, **kurulum sonrası "gerçekten değişti mi" ölçümü**; eşleştirmeye bağla | **Sonnet** | `exe` türü açılınca bu ölçüm klasör karşılaştırmasına genişler. |
| K7 | Komutlar `yama_kur`, `yama_kaldir`, `kurulum_iptal`, ilerleme olayı; arayüz: kart düğmeleri, onay pencereleri, ilerleme çubuğu, rozetler; `ornek_veri.ts`'e durumlar | **Sonnet** | Tasarım v2 diline uygun. |
| K8 | Güvenlik denetimi: K3–K7'nin tamamı, özellikle zip slip, yol kontrolü, alan adı listesi, arayüzden gelen parametreler, geri alınamaz durumlar | **Opus** | Bulguları düzelttir, tekrar denetle. |
| K9 | Uçtan uca deneme: gerçek küçük bir yamayla (izin veren ekipten) kur → oyunu aç → kaldır → dosyalar orijinal mi (sha256 karşılaştırma); Program Files'taki oyunda hata mesajı | **Sonnet** | Ramazan'ın bilgisayarında, elle. |
| K10 | Mekanik işler: kötü niyetli test zip'lerini üreten betik, Türkçe metinlerin listesi, `PLAN_V1.md` / `NOTLAR.md` güncellemesi, sürüm 0.3.0 | **Haiku** | |

Sıra: K1 → K2 → (K3, K4, K5, K6 aynı anda; hepsi yalnızca kendi dosyası) → K7 → K8 → K9. K10 araya serpiştirilir.

### Ramazan'ın kararı gereken yerler
1. Dosya sunucusunun alan adı (izinli listeye girecek) — R2 seçilirse özel alan adı bağlanmalı.
2. Ekiplerden yazılı izin: hangi ekip, hangi yama; `izin_tarihi` buna göre yazılır.
3. Kod imzalama sertifikası alınacak mı (antivirüs uyarılarını belirgin azaltır, ücretli).

## Yerel zip denemesi (yalnız geliştirme derlemesi, K9)

`TURKCE_YAMA_DENEME` ortam değişkeni yerel bir ayar dosyasını gösterirse, debug derlemesi kataloğa bellekte bir "Yerel deneme" kartı ekler ve zip’i ağ yerine diskten okur (`uygulama/src-tauri/src/deneme.rs`). İzinli alan listesi ve kurulum adımları aynıdır; yayın derlemesinde bu kod yoktur. Ayar ve zip `uygulama/araclar/deneme_hazirla.py` ile `%TEMP%` altında üretilir, depoya eklenmez.
