# K5 devir notu (K6/K7 için)
API: `kurulum/yedek.rs` → `kur(veri, &KurulumIstegi, iptal, ilerleme)`, `kaldir(veri, oyun_kimlik, yama_id)` (yarım kurulum geri alma da bu); `kayit::acilis_temizligi(veri)`.

K5'te OLMAYAN, K6/K7'de unutulmaması gerekenler:
- `kontrol_dosyasi` denetimi, oyun çalışıyor mu, yazma denemesi, boş yer: `kur` yapmaz (K6'nın listesinde `kontrol_dosyasi` açıkça yazmıyor).
- Zip sha256 doğrulaması `indir`'de; `kur` doğrulanmış zip bekler.
- Aynı anda tek kurulum/kaldırma kilidi yok (K7).
- `acilis_temizligi` açılışta çağrılmalı (K7); kurulum sürerken çağrılmamalı.
- İndirme iptali günlüğe K7'de yazılmalı (`gunluge_yaz`).
- "Kaydı temizle" / "Yeniden kur" (plan 3.4) yok. Dikkat: eski yedeği körlemesine atmak, hâlâ yamalı dosyaları "orijinal" diye yedekler. Öneri: sha'sı hâlâ yamadaki olan dosyaları yedekten geri koy, değişenlere dokunma, sonra kaydı sil. `kaldir` bozulmuş kurulumda kullanılmamalı (güncellenmiş dosyanın üstüne eski orijinali yazar).
- K8 denetiminde bak: >200 dosyada işaretleme parça parça (her dosya için değil).
