# Katalog şeması — notlar

Dosyalar: `katalog.schema.json` (kurallar), `katalog.ornek.json` (3 oyunluk uydurma deneme verisi, `"ornek": true`).
Şema standardı: JSON Schema 2020-12. Şema sürümü: **1 ve 2** (`sema_surumu`: 1 | 2).

## Şema 2: `kurulum` alanı (2026-11-17)

Yamaya isteğe bağlı `kurulum` nesnesi eklendi (tek tıkla kur; ayrıntı `KURMA_PLANI.md`). **Yalnızca ekleme:** her v1 dosyası aynen geçerli. İlk kurulumlu yama 16 Aralık'ta yayımlandı (Mafia II DE / Oyun Çeviri); `katalog.json` şema 2'ye çıkarıldı.
- `tur`: `zip` (program kurar) | `exe` | `mod_yukleyici` (yalnızca bilgi, link verilir). `izin_tarihi` zorunlu (ekibin izin kanıtı).
- `zip` ise `dosya` + `hedef` zorunlu; diğer türlerde `dosya`, `hedef`, `izinli_uzantilar` yazılamaz.
- `dosya.url`: yalnızca `https`, **izinli alan adı** (şemada `izinli_dosya_adresi`). Port, kullanıcı adı, `?`, `#`, `..` yok. Bu liste programdaki sabit listeyle aynı tutulur; katalog listeyi genişletemez.
  - **Geçici durum (16 Ara):** Alan adları `dosya.turkceyama.invalid` + GitHub release alanları (`github.com`, `objects.githubusercontent.com`, `release-assets.githubusercontent.com`). GitHub alanları yalnızca R2'ye geçene kadar duracak; R2'ye geçince alınacaklar. GitHub'a imzalı yönlendirmeler (302 zinciri) programda gevşek denetimle karşılanıyor (`indir.rs` → `yonlendirme_izinli`).
- `dosya.sha256`: 64 küçük onaltılık karakter. `dosya.boyut`: 1 bayt – 2 GB.
- `hedef`: `kok` = `oyun_klasoru`; `kontrol_dosyasi` zorunlu; `alt_klasor`, `zip_ic_kok` isteğe bağlı. Hepsi `goreli_yol`: `/` ile ayrılır; mutlak yol, `C:`, `\`, `.`/`..` parçası, sonu nokta/boşluk yasak.
- `izinli_uzantilar`: normalde reddedilen `.exe .dll .asi .bat .cmd .ps1 .vbs .scr .js .jar`'dan bilinçli izin verilenler. `.msi .msp .com .lnk .hta .reg .wsf .wsh .pif .cpl .jse .vbe .sys .drv .ocx` izinle bile kurulmaz (liste programda: `zip_plan.rs`).

`denetle.py` ek kuralları: `kurulum` varsa `sema_surumu` 2 olmalı · ekip `izin_verdi` olmalı · `izin_tarihi` gelecekte olamaz · hedef yollarda Windows'a ayrılmış ad (`CON`, `NUL`, `COM1`…) olamaz · zip adresi `.zip` ile bitmeli · aynı dosya adresi iki yamada olamaz.

Neden `sema_surumu` 2 (ekleme olduğu hâlde): eski program (v0.2) v2 dosyayı okuyabiliyor (serde bilinmeyen alanı yok sayar), yalnızca "programı güncelleyin" uyarısı gösterip linklerle devam eder. Kurulumlu yama yayımlanınca dosya 2 yapılır; böylece eski sürüm kullanıcıları güncellemeye yönlendirilir. Not: bu, aşağıdaki "eklemede 1 kalır" kuralına bilinçli bir istisnadır; uygulamadaki `dogrulama.rs` `TANINAN_SEMA` K2 adımında 2 yapılacak.

## `dublaj_var` alanı (2026-12-16)

Yamaya isteğe bağlı `dublaj_var: boolean` eklendi: yama Türkçe seslendirme (dublaj) içeriyorsa `true` yazılır. **Geriye uyumlu ekleme** — "Sürüm nasıl artırılır" kuralı gereği `sema_surumu` değişmedi; eski programlar alanı yok sayar.
- Kural: bilgi uydurulmaz. Ekip sitesinde dublajdan açıkça söz edilmiyorsa alan hiç yazılmaz (şema `additionalProperties: false` olduğu için "bilinmiyor" değeri yok; alanın olmaması = bilinmiyor).
- Alan **yama** düzeyindedir, oyun değil: dublajı yama ekler (resmî Türkçe + seslendirme desteği oyunun kendi özelliğidir, `resmi_turkce` zaten var).
- `denetle.py`'de ek kural yok; JSON Schema yeterli.

## `beklenenler` alanı (2026-12-16)

Top-level isteğe bağlı `beklenenler` dizisi eklendi: duyurulmuş/ beklenip henüz yaması çıkmamış oyunlar. Kullanıcı programda takip edebilsin diye; YOL_HARITASI.md Faz 2 madde 3.
- **Geriye uyumlu ekleme** — `sema_surumu` değişmedi (hâlâ 2); eski programlar alanı yok sayar.
- Zorunlu alanlar yalnızca `id` ve `ad`. `steam_appid`, `duyuru_tarihi`, `kaynak_link`, `not` biliniyorsa yazılır, bilinmiyorsa hiç yazılmaz (katalog kuralı: olmayan bilgi alanı hiç yazılmaz).
- Yaşam döngüsü: yama çıkınca kayıt `beklenenler`den silinir ve oyun normal şekilde `oyunlar`+`yamalar`a eklenir. Aynı oyun iki yerde birden bulunamaz (`denetle.py` kontrol eder).

## Neden bu yapı

- **Üç düz liste (`oyunlar`, `ekipler`, `yamalar`), yamalar id ile bağlanır.** Ekip bilgisi (site, Discord) tek yerde durur; ekip sitesini değiştirince 20 yamayı tek tek düzeltmek gerekmez. Program dosyayı açınca listeleri kendisi birleştirir.
- **Kimlikler (`id`) okunur yazı:** `baldurs-gate-3`, `ekip-a`. Yama kimliği `<oyun_id>--<ekip_id>` (iki tire). Böylece aynı ekibin aynı oyuna ikinci yaması aynı kimliği alır ve tekrar kontrolünde hemen yakalanır. Bir kez verilen kimlik değiştirilmez (program kullanıcının seçtiği oyunu bununla hatırlar).
- **Olmayan bilgi alanı hiç yazılmaz** (`null` kullanılmaz). Örneğin Epic'te olmayan oyunda `epic_id` satırı yoktur.
- **Oyunda en az bir tanıtıcı zorunlu:** `steam_appid`, `epic_id`, `gog_id` veya `exe_adlari`ndan biri. Yoksa program o oyunu hiçbir zaman eşleştiremez.
- **Ekipte en az `site` veya `discord` zorunlu.** Kullanıcıyı yönlendirecek bir yer olmalı.
- **Ücretli/erken erişim yamada `fiyat_notu` zorunlu.** Fiyat yazı olarak durur ("249,9 TL", "Patreon aylık 50 TL") çünkü ekiplerin fiyat modelleri sayıya sığmıyor.
- **Linkler yalnızca `https://`.** Tarihler `YYYY-AA-GG`. Bilinmeyen alan adı (yazım hatası, örn. `ucert`) reddedilir.
- **`izin_durumu`'na `bilgilendirilmedi` eklendi.** Plandaki üç değer (bilgilendirildi / izin verdi / istemiyor) mesaj atılmadan önceki durumu karşılamıyordu; veri toplama mesajdan önce yapılıyor. Değerler: `bilgilendirilmedi`, `bilgilendirildi`, `izin_verdi`, `istemiyor`. Bu alan **14 Aralık 2026'da şemadan tamamen kaldırıldı**; kurulabilirlik yalnızca yamadaki `kurulum` alanına bağlı.

İzin verilen değerler: `ucret`: `ucretsiz`, `ucretli`, `erken_erisim_ucretli` · `yontem`: `makine`, `elle`, `karisik`, `bilinmiyor`.

## Sitede yazmayan bilgi (2026-11-17)

Bilgi uydurulmaz. Ekip sitesinde gerçekten yazmayan iki alan için:
- `yontem: "bilinmiyor"` — örn. TG Yama'nın yöntemi sitede belirtilmiyor.
- `guncelleme_tarihi` **isteğe bağlı**, bilinmiyorsa alan hiç yazılmaz (örn. PATRIOTS'un tarihi). `denetle.py` tarih karşılaştırmasını (son_kontrol ≥ güncelleme, gelecek tarih) yalnız alan varsa yapar.
- `ucret` değerine `bilinmiyor` **eklenmedi** (ücret her sitede bulunabiliyor; fiyatsız ücretli kayıt `fiyat_notu`'nda "fiyat sitede yok" der).

Uyumluluk: `yontem` listesine yeni değer eklemek ve `guncelleme_tarihi`'ni zorunluluktan çıkarmak yukarıdaki kurala göre uyumsuz değişikliktir. Katalog henüz yayımlanmadığı için `sema_surumu` 1 bırakıldı; **yayımdan önce** uygulamadaki okuyucu (`uygulama/src-tauri/src/tipler.rs`: `Yontem` enum'una `Bilinmiyor`, `guncelleme_tarihi: Option<String>`; `src/api/tipler.ts` aynısı) güncellenmeli, yoksa program bu kayıtları reddeder.

## Sürüm nasıl artırılır

- **Geriye uyumlu ekleme** (yeni isteğe bağlı alan, örn. v2'de `kurulum_izni`): şemaya alan eklenir, `sema_surumu` **1 kalır**. Program yeni alanı bilmiyorsa yok sayar. Bu yüzden programın okuyucusu bilinmeyen alanları **hata saymamalı** (şemadaki "bilinmeyen alan reddedilir" kuralı yalnızca GitHub denetimi içindir).
- **Uyumsuz değişiklik** (alan silme/yeniden adlandırma, yeni zorunlu alan, değer listesinden değer çıkarma): `sema_surumu` 2 yapılır ve dosya **yeni bir adla** yayımlanır (`katalog.v2.json`). Eski `katalog.json` bir süre daha güncellenir ki programını güncellemeyen kullanıcılar boş liste görmesin. Program, tanımadığı bir `sema_surumu` görürse indirileni kullanmaz, elindeki son kopyayla devam eder ve "programı güncelleyin" der.
- Değer listesine **yeni değer eklemek** (örn. `ucret`'e `bagis`) eski programı bozar → uyumsuz sayılır.

## Şemanın kontrol edemediği kurallar

JSON Schema tek tek kayıtlara bakar; kayıtlar arası ilişkiyi göremez. Bunlar GitHub denetiminde **ayrı küçük bir betikle** (adım 7) kontrol edilmeli:

1. Aynı listede **tekrar eden `id`** olmamalı.
2. `yamalar[].oyun_id` ve `ekip_id` gerçekten var olan bir oyun/ekibe işaret etmeli.
3. **Aynı ekip aynı oyuna tek yama.** (Yama id kuralı bunu kolaylaştırır ama tek başına garanti etmez; ayrıca `id` gerçekten `oyun_id--ekip_id`'ye eşit olmalı.)
4. `son_kontrol_tarihi` ≥ `guncelleme_tarihi`; ikisi de bugünden ileri olmamalı.
5. `steam_build_id` yalnızca oyunun `steam_appid`'si varsa anlamlı.
6. `resmi_turkce: true` olan oyun listeye girmemeli (plan kararı) — uyarı olarak.
7. Aynı `steam_appid` / `epic_id` / `gog_id` iki farklı oyunda olmamalı.
8. Linklerin gerçekten açılması — aylık link kontrolünün işi.
9. Gerçek katalogda `"ornek": true` olmamalı.

**Dikkat:** Tarih ve link "biçim" kontrolü (`format`) çoğu araçta varsayılan kapalıdır. Denetim aracında açılmalı (Python `jsonschema`: `FormatChecker()`, ajv: `ajv-formats`). Açılmazsa `2026-02-30` gibi olmayan bir gün geçer; yanlış biçim (`16.11.2026`) ve `http://` ise yine de desen kuralıyla yakalanır.

## Doğrulama sonucu (2026-11-16)

Araç: Python 3.12 + `jsonschema` 4.26 (Draft 2020-12, `FormatChecker` açık).

- `katalog.ornek.json` → **geçti** (0 hata). Yukarıdaki 1–4. kurallar da ek betikle denendi → geçti.
- Bilerek bozulmuş 13 kopyanın **hepsi reddedildi**: yanlış `ucret`/`yontem`/`izin_durumu` değeri, `2026-02-30`, `16.11.2026`, `http://` link, link olmayan yazı, fiyatsız ücretli yama, eksik link, tanıtıcısız oyun, yazım hatalı alan adı, `sema_surumu: 2`, büyük harfli id.
- Aynı ekip–oyun çiftine ikinci yama: şema **yakalamadı** (beklenen), ek betik yakaladı.
