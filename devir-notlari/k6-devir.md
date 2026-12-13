# K6 devir notu (K7/K8 için)
API (`kurulum/kontrol.rs`): `on_kontrol(&OnKontrol)` (indirmeden önce), `oyun_calisiyor(klasor, ek)`,
`yazilabilir_mi`, `olc(kayit)`, `kayit_durumu`, `durumlari_uygula` (komutlar::oyunlarim_hesapla'ya bağlı).

K7'de yapılacaklar:
- `yama_kur`: `baslangic_durumu` (izin) + `on_kontrol` çağır. İndirme yarım `.part` ise boş yer yine tam boyutla ölçülür.
- `yama_kaldir`: önce `oyun_calisiyor` çağır (`kaldir` kendisi bakmıyor).
- Kurulu yamanın KARTI YOKSA (ekip "istemiyor" oldu, yama katalogdan silindi, oyun `resmi_turkce` oldu) arayüzde
  kaldırma düğmesi çıkmaz. Plan 2.2 "kaldırma her zaman çalışır" diyor: tipe alan eklemek gerekir.
- Plan 3.4 "Oyun güncellendi, yama hâlâ kurulu" bilgisi (kayıt build_id != oyun build_id) için YamaKarti'da alan yok.
- Kurulum sürerken `oyunlarim` o kaydı `yarim` gösterir; arayüz ilerleme durumunu öncelemeli.
- `oyunlarim` her çağrıda kurulu dosyaların sha256'sını hesaplar (büyük yamada yavaş olabilir).
- K5 devir notundaki "Kaydı temizle / Yeniden kur" hâlâ yok.

K8'de bak: boş yer katsayıları (aynı sürücü ×3; ayrı: veri ×3, oyun ×2) tahmindir; kernel32 FFI (`mod win`);
kilit tespiti yalnızca paylaşım ihlali (32/33) ve derinlik 5.
