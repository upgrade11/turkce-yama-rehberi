# Dağıtım ve Depolama Araştırması — Rapor ve Kararlar (16 Ara 2026)

## 0) Özet / Kararlar (TL;DR)

| Soru | Karar |
|---|---|
| Dosyalar nerede saklanacak? | **Cloudflare R2 + kendi alan adımız** (`dosya.turkceyama.com` gibi). GitHub Releases yalnızca program güncellemeleri (setup.exe) için kalır. |
| Yamaları biz mi paketleyeceğiz? | **Evet, zip olarak.** Mevcut `kurulum` şeması (zip + manifest + hedef klasör) aynen korunacak; Türkçe Oyna'daki .exe kurulumcu yaklaşımını benimsemeyeceğiz. |
| Koruma bütünlüğü olsun mu? | **Evet — SHA-256 parmak izi ile.** Bu altyapı zaten hazır: şema v2'de `dosya.sha256` + `dosya.boyut` zorunlu, `indir.rs` indirme sonrası doğruluyor. İmza (ed25519) opsiyonel ikinci katman olarak not edildi. |

Gerekçe kısa özet: R2'nın **çıkış trafiği (egress) ücretsiz ve limitsiz** olması yama dağıtımı için kritik; ilk 10 GB depolama + 10 milyon okuma/ay ücretsiz olduğu için başlangıçta maliyet sıfır. Alan adı deseni (`IZINLI_ALANLAR`) zaten koda gömülü şekilde hazırlandı, R2 yalnızca bu boşluğu doldurur.

---

## 1) Rakip incelemesi — Türkçe Oyna (yerel kurulum + site)

Yerel inceleme: `C:\Users\ramaz\AppData\Local\Programs\Türkçe Oyna` (~18 MB Tauri/WebView2 istemci) ve `%AppData%` verileri.

**Bulunan dağıtım mimarisi (doğrulandı):**
- Yamalar **zip olarak** indiriliyor: `Cache/Patches/<oyun-slug>/<sürüm>/<sha256>/TurkceOyna-gta6-v1.0.16.zip` + yanındaki `extracted/` klasörü ve `.to-package.json` meta verisi.
- Önbellek klasör adı **SHA-256 özeti** — yani onlar da parmak iziyle bütünlük/tekrar indirme önlemi almış; bizim `indir.rs` modelimizle (`<sha256>.zip`, `.part` devam desteği) birebir aynı kalıp.
- Gövde örneği: GTA VI yaması `winmm.dll` (klasik DLL proxy yöntemi) içeriyor — bizdeki "dosya değiştir" yaklaşımıyla aynı aile.
- Roaming'deki "…Türkçe Oyna v1.0.x.exe" klasörleri yama kurulumcusu değil, **ayrı WebView2 profilleri** (EBWebView); yani her yamanın kendi .exe başlaticısı var ama dağıtım yükü yine zip.
- Katalog API'si: `turkceoyna.com/api/v1/media/<hash>` — medya kendi backend'lerinden, hash adlı URL'ler.

**Siteden örnek alınacak özellikler:** otomatik oyun tespiti (folderNames listesiyle korsan sürüm dahil algılama), "doğrula ve onar" bütünlük kontrolü, yedekle & geri al, indirme kuyruğu (duraklat/devam/iptal), geliştirme aşamasındaki yamaları takip + **yama talebi oluşturma**, dublaj ayrı kategori.

## 2) Rakip incelemesi — AnonymousÇeviri (site)

- **Abonelik modeli:** iyzico ile ödeme, üyelik sayfası (`/uyelik`); kullanıcı yorumlarında abonelik memnuniyeti öne çıkıyor. 230+ "profesyonel el çevirisi" iddiası.
- Katalog `/ceviriler` altında sorgu parametreli arama (`?q=`), seri sayfaları, "Devam Eden Yamalar" bölümü (geliştirme aşaması takibi — bizdeki `beklenenler` ile aynı fikir).
- Ücretsiz/tavsiye edilen rozetleri; Discord + medya bölümleri. Lime or Lemon Digital Studios yapımı.
- **Bizden fark:** içerik ekibi + abonelik geliri modeli. Bizim hedefimiz açık katalog (tüm yamalar) olduğu için abonelik şart değil; ama "öne çıkan/desteklenen ekip" işareti fikir olarak kullanılabilir.

## 3) Depolama karşılaştırması (Ara: 16 Ara 2026)

| | Cloudflare R2 | Backblaze B2 | GitHub Releases |
|---|---|---|---|
| Depolama | $0,015/GB-ay; **ilk 10 GB ücretsiz** | $6,95/TB-ay (~$0,007/GB); ilk 10 GB ücretsiz | Asset başına ~2 GB pratik sınır |
| Çıkış trafiği (egress) | **Ücretsiz, limitsiz** | Depolamanın 3 katına kadar ücretsiz, sonrası $0,01/GB; Cloudflare/Fastly vb. ortak CDN'lere sınırsız ücretsiz | Resmî CDN değil; limitler belirsiz |
| İstek ücretleri | Class B (okuma) 10M/ay ücretsiz, sonrası $0,36/M | API çağrıları ücretsiz | Yok (ama rate-limit riski) |
| Uygunluk | ✅ **Birincil seçim** | Yedek/ikinci seçenek; trafik çok büyürse B2+Cloudflare ortaklığı ucuz olabilir | ❌ Yama dosyaları için değil; program güncellemeleri için kalsın |

Kaynaklar: [Cloudflare R2 pricing](https://developers.cloudflare.com/r2/pricing/), [Backblaze B2 pricing](https://www.backblaze.com/cloud-storage/pricing), [R2 vs B2 karşılaştırma (TechLogHub, Kas 2026)](https://techloghub.com/compare/cloudflare-r2-vs-backblaze-b2).

**Senaryo örneği:** 1 TB yama arşivi + ayda 3 TB indirme → R2 ≈ $15/ay (sadece depolama), B2 ≈ $7–20, GitHub'da hem limit hem bant genişliği belirsizliği var. Başlangıçta (katalogdaki gibi onlarca GB) ikisi de ücretsiz dilimde; karar **ölçek büyüyünce sürpriz fatura olmaması** üzerinden verildi: R2 egress'i hiç faturalanmıyor.

## 4) Paketleme kararı: zip + manifest, .exe kurulumcu değil

- Mevcut `kurulum` şeması (SEMA_NOTLARI.md): `zip` türü → `dosya.url` + `dosya.sha256` + `dosya.boyut` + `hedef` (`kok`/`kontrol_dosyasi`). Bu model Türkçe Oyna'nın kanıtladığı kalıpla aynı; **değiştirmeye gerek yok**.
- .exe kurulumcu avantajları (kullanıcıya çift tıklama, Windows arayüzü) bizim senaryoda gereksiz: program zaten tek tıkla kuruyor/kaldırıyor (geri alma + kontrol dosyası zaten var). .exe ayrıca her sürümde imza/imzalama derdi getirir.
- Paketleme hattı önerisi (uygulama fazı): `paketle.py` tarzı küçük araç → yama klasörünü zip'le, sha256+boyut hesapla, katalog girdisini otomatik üret; R2'ye yükleme tek komut (`rclone`/wrangler).

## 5) Koruma bütünlüğü: "kimse kurcalamasın" için gerçekçi cevap

1. **SHA-256 doğrulama (zaten hazır, yeterli):** Katalogda her yama dosyasının parmak izi var; `indir.rs` indirme sonrası diskteki dosyayı doğruluyor (`<sha256>.zip`, `.part` devam). Dosya bozulduysa/curruptedsa yeniden indirilir. Türkçe Oyna da aynı yöntemi kullanıyor — sektör standardı bu.
2. **Katalogun kendisi GitHub'da:** Herkes PR açabilir ama **onaysız merge olmaz** → insani denetim katmanı zaten var (Actions'taki "Katalog denetimi" yeşil şartı).
3. **Dürüst not — kriptografik imza neden şimdi değil:** ed25519/HMAC anahtarı programın içine gömülse bile, programı açan biri anahtarı çıkarabilir; yani "mutlak gizlik" sağlamaz, yalnızca otomatik doğrulamayı hızlandırır. SHA-256 + PR denetimi bu ölçekte yeterli. İleride istenirse `katalog_imza` alanı eklenir (şema geriye uyumlu ekleme kuralına uygun).

## 6) Maliyet yönetimi kuralları (16 Ara, kullanıcı endişesi üzerine)

Kullanıcı notu: "şu an para ödeyecek durumum yok; güncel yamalar sürekli yeni sürüm alacak." Cevap: R2'de pahalı kalem indirme trafiğidir ve orada sıfır ödenir (egress ücretsiz/limitsiz). Depolama ise şu iki kurala bağlanınca küçük kalır:

1. **Bedava dilim yeterli:** İlk 10 GB depolama + 10M okuma/ay ücretsiz. Gerçekçi senaryo: 300 yama × ~300 MB ≈ 90 GB → ~$1,4/ay (~45 TL). Kötümser tavan (1 TB, sesli paketler dahil): $15/ay.
2. **"Yalnızca güncel sürüm" politikası:** Yeni yama sürümü yayınlanınca eski zip bucket'tan silinir (opsiyonel: son 1 sürüm arşiv tutulur). Böylece "her güncelleme GB ekleniyor" birikmesi olmaz; R2'de oyun başına yalnızca en güncel dosya durur.
3. **Ölçüm vaadi:** Şu an katalogda kurulumlu yama yok (0 dosya); ilk `paketle.py` paketlemelerinden sonra gerçek toplam boyut ölçülüp raporlanacak.

Ara yol (para harcamadan uçtan uca test): patch zip'leri geçici olarak GitHub Releases'a yüklenir (setup.exe zaten orada); alan adı + R2 hazır olunca tek komutla taşınır. Google Drive dağıtım için uygun değil (virüs tarama ara sayfası, kota limitleri) — ekip içi paylaşım için kalır.

## 7) Sonraki adımlar (uygulama işleri — yol haritası Faz 5'te)

- [ ] Alan adı alınca: `IZINLI_ALANLAR`'a gerçek alan adını ekle (`dosya.turkceyama.invalid` → `dosya.turkceyama.com`), şema notunu güncelle.
- [ ] R2 bucket +wrangler/rclone ile yükleme hattı; ilk kurulumlu yamayı yayınla (botta uçtan uca test).
- [ ] Paketleme aracı (`paketle.py`) — zip + sha256 + katalog girdisi üretimi.
- [ ] Opsiyonel: ed25519 imza katmanı (yalnızca talep gelirse).
