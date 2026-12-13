# K8 güvenlik denetimi - devir notu (2026-11-28)
Commit'ler: d111ea1, 4ec05a4, 9c5e5a2, 804b355 (yerel, push yok). cargo test 160 geçti (1 ignored, önceden de vardı), npm test 26 geçti.

Düzeltilenler:
1. (Yüksek) `guvenli_ad` farklı kimlikleri aynı yedek klasörüne düşürebiliyordu (epic:a.b / epic:a_b); ikinci kurulum
   birincinin yedeğini `remove_dir_all` ile siliyordu → orijinal dosyalar kalıcı kaybolurdu. Artık durur; kaldırma kayıttaki kimliği doğrular.
2. (Düşük) zip içinde `*.tr-yama-tmp` adı reddedilir; COM¹²³/LPT¹²³ aygıt adları; açılış temizliği kayıttaki yolu `guvenli_hedef` ile denetler.
3. (Orta) Süreçler arası kilit `veri/islem.kilit` (Windows paylaşımsız açma): ikinci program kopyası aynı anda kuramaz,
   açılış temizliği başka kopya işlem yaparken hiçbir şey silmez.
4. (Bilinen sınır) Oyun klasörü taşındıysa `yama_kaldir` taramadaki yeni klasöre güvenli temizleme kipinde uygular; elle eklenen oyunlarda yapılmaz.

Temiz bulunanlar: zip slip/yol (bileşen bazlı, junction kontrolü), bomba sınırları + gerçek açma ölçümü, alan adı listesi +
her yönlendirmede denetim (göreli/`//` dahil), https_only, SHA-256 önce doğrulanıyor, arayüz yalnız kimlik gönderiyor,
capabilities yalnız core + dialog:allow-open, CSP dar. Kopyalama sonrası diskte sha doğrulaması kaçan çakışmaları (8.3 ad, Unicode) yakalıyor.

Açık bırakılanlar (gerekçeli):
- Okunamayan `kurulum.json`: hangi dosyanın değiştiği bilinemez, tahminle geri alma yapılmaz; o oyunda yeni kurulum durur ("kayıt okunamıyor").
- Oyun klasörü tamamen silinmiş/çıkarılmış sürücüde: yedek korunur, kayıt kartsız listede kalır. "Kaydı unut" düğmesi yok (takılmayan harici diskte yedeği silmek riskli).
- Kurulum sürerken pencere kapatma uyarısı yok: yarım kurulum açılışta "Geri al" ile güvenle dönüyor.
- Güncellemede yeni kurulum başarısız olursa oyun yamasız kalır (mesajda söyleniyor; eski yedek zaten geri konmuş durumda).
- `.asi` gibi oyun-içi kod yükleyen uzantılar kara listede değil (kurulan dosya program tarafından çalıştırılmaz; katalog yetkisi = kurulum yetkisi).
