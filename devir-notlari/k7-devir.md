# K7 devir notu (K8 için)
Yeni: `kurulum/akis.rs` (kur_akisi, kaldir_akisi, IslemKilidi), `yedek::kaydi_temizle`, kayıtta `temizleme`,
`OnKontrol.yenileme`, `OyunlarimSonucu.kartsiz_kurulumlar`, arayüz `Kurulum.tsx` + `mantik/kurulum.ts`.
Sahte veriyle ekran: `VITE_SAHTE_VERI=1 npm run dev`. Gerçek Tauri penceresinde komut/olay zinciri DENENMEDİ
(izinli alan adı `.invalid`, gerçek indirme zaten olmaz).

K8'de bak:
- Oyun klasörü yoksa/taşındıysa (Steam kütüphanesi taşıma) kaldırma `oyun_klasoru_yok` verir, kayıt kalır ve
  aynı kimlikte yeni kurulumu engeller.
- Bozuk (okunamayan) `kurulum.json` listede görünmez; kaldırılamaz.
- Programın ikinci kopyası açılırsa kilit paylaşılmaz; açılış temizliği süren kurulumun tmp dosyalarını silebilir.
- Kurulum sürerken pencere kapatılabilir (sonraki açılışta "Geri al"); uyarı yok.
- Güncelle: eski kaldırıldıktan sonra yeni kurulum başarısız olursa oyun yamasız kalır (mesajda söylenir).
- Güncellemede yeni yamanın klasör/dosya çakışması gibi `kur` içi hatalar ancak kaldırmadan sonra görülür.
