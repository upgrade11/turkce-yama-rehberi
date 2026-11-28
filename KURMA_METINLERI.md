# Kurma ile ilgili Türkçe metinler

Tek tıkla yama kurma özelliğinde (K1–K8) kullanıcıya görünen ve hata mesajlarında geçen Türkçe metinlerin listesi. Metin değiştirilecekse önce buradan bulun, sonra ilgili dosyada düzeltin. Metin değişince ilgili testler de (`cargo test`, `npm test`) güncellenmeli.

Durum: K9 (gerçek yamayla elle deneme) henüz yapılmadı. Aşağıdaki metinler kodda ve testlerde var; oyun içinde görünümleri henüz denenmedi.

## 1. Düğme ve eylem adları

| Metin | Dosya |
|---|---|
| Kur / Güncelle / Yeniden kur / Kaldır / Kaydı temizle / Geri al | `uygulama/src/mantik/kurulum.ts` (EYLEM_YAZI) |
| Yedekleniyor / Kopyalanıyor / İndiriliyor / Doğrulanıyor (aşama adları) | `uygulama/src/mantik/kurulum.ts` |

## 2. Kart ve bilgi notları (arayüz)

| Metin | Dosya |
|---|---|
| Kurulum programı / mod yükleyici gerekir. | `uygulama/src/bilesenler/Kurulum.tsx` |
| Oyun güncellendi, yama hâlâ kurulu. | `uygulama/src/bilesenler/Kurulum.tsx` |
| Steam “dosyaları doğrula” yamayı siler. | `uygulama/src/bilesenler/Kurulum.tsx` |
| Oyun güncellenmiş, yama bozulmuş olabilir. | `uygulama/src/bilesenler/Kurulum.tsx` |
| Kurduktan sonra oyunda dili İngilizce seçin. (örnek veri) | `uygulama/src/api/ornek_veri.ts` |

## 3. Hata mesajları (Rust)

### Kurulum akışı (`kurulum/akis.rs`)
- Şu an başka bir kurulum ya da kaldırma sürüyor.
- Programın başka bir penceresinde kurulum ya da kaldırma sürüyor.
- Program veri klasörüne yazılamıyor.
- Bu yama programın içinden kurulamıyor. Ekibin sayfasından indirebilirsiniz.
- Önceki kurulum yarım kalmış. Önce "Geri al" düğmesine basın.
- Eski yama kaldırılmıştı; oyun şu an yamasız.
- Şu dosyalar geri yüklenemedi: {dosyalar}. Yedek korunuyor, tekrar deneyin.

### İndirme (`kurulum/indir.rs`)
- Yama dosyasının adresi güvenli kaynaklar listesinde değil, indirilmedi.
- Dosya beklenenden büyük çıktı, indirme durduruldu.
- İndirme tamamlanamadı. İnternet bağlantınızı kontrol edip tekrar deneyin.
- Dosya bozuk indi, tekrar deneyin.
- İndirme iptal edildi.
- İndirilen dosya diske yazılamadı. Boş yer ve yazma iznini kontrol edin.

### Oyun klasörü kontrolü (`kurulum/kontrol.rs`)
- Oyun klasörü bulunamadı.
- Oyun klasöründe beklenen dosya yok ({dosya}). Yanlış klasör olabilir; kurulum yapılmadı.
- Bu oyunda kurulu bir yama var. Önce onu kaldırın.
- Önce oyunu kapatın ({program} kullanımda).
- Bu oyun korumalı bir klasörde. Programı yönetici olarak açmadan kuramıyoruz. (uzun metin, `kontrol.rs` satır 50)
- Oyunun bulunduğu / Program verisinin bulunduğu diskte yer yok (gereken ve boş alan bilgisiyle; `kontrol.rs` satır 54)

### Yedek ve kayıt (`kurulum/yedek.rs`)
- Bu oyunda kurulu bir yama var. Önce onu kaldırın.
- Bu oyunun kurulum kaydı okunamıyor; yedeği korumak için kurulum yapılmadı.
- Bu yama için kurulum kaydı yok; hiçbir dosyaya dokunulmadı.
- Yedek alınamadı ({hata}); oyun dosyaları değiştirilmedi.
- Yama oyundaki dosyaları değiştirmiyor; kurulum yapılmadı.
- Kurulum iptal edildi; oyun dosyaları değiştirilmedi.
- Antivirüs dosyayı engellemiş olabilir ({dosya}). Oyun eski haline döndürüldü.
- Kurulum başarısız oldu ve şu dosyalar geri alınamadı: {dosyalar}. Yedek korunuyor, "Geri al" ile tekrar deneyin.
- Disk işlemi başarısız oldu.

### Arşiv kontrolü (`kurulum/zip_plan.rs`)
- Yama arşivi bozuk görünüyor, kurulmadı.
- Yama arşivinde kurulacak dosya yok.
- Arşiv dosyası okunamadı veya yazılamadı.
- Arşivde izin verilmeyen bir dosya türü var ({tür}); güvenlik için kurulmadı.
- Yama arşivi güvenli görünmüyor (şüpheli dosya yolu, bağlantı ya da boyut); hiçbir şey kurulmadı.

## 4. Kurulum sonucu kodları

Kodlar arayüzde ya da günlükte kullanılır; kullanıcıya gösterilen metin değildir: `adres_izinsiz`, `boyut_asildi`, `indirme_basarisiz`, `dosya_bozuk`, `iptal`, `disk_hatasi`, `yanlis_klasor`, `zaten_kurulu`, `oyun_calisiyor`, `yazilamiyor`, `yer_yok`, `kayit_bozuk`, `kayit_yok`, `geri_alinamadi`, `kopyalanamadi`, `zip_guvensiz`, `zip_bozuk`, `islem_suruyor`, `kurulamaz`, `yarim_kurulum`.

## 5. Bilerek kullanıcıya gösterilmeyen / değiştirilmemesi gereken

- Dosya adları ve yollar (`Data/Localization/...`) metin değildir; oyunun gerçek yapısıdır.
- `*.tr-yama-tmp` geçici uzantısı ve `kurulum.json` / `kurulumlar.json` kayıt dosyaları.
