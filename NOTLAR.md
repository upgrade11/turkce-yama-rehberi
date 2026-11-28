# Türkçe Yama Programı — fikir notları (2026-11-15)

## Fikir
Ücretsiz bir PC programı:
- Bilgisayardaki oyunları otomatik tarar (Steam, Epic vb.).
- Hangi oyunun Türkçe yaması olduğunu gösterir.
- Tek tıkla kurar, istenirse geri kaldırır.
- Yamayı yapan ekibin adı, sitesi ve forum linki görünür.

## Kararlar
- Yamalar başta link olarak verilecek (ekibin kendi sayfasına yönlendirme). İzin veren ekiplerin dosyaları programın içinden de sunulabilir.
- Güncellenen oyunlar için yama takip sistemi yazılacak (bitmiş oyunlarda güncelleme nadir).
- Küçük başlanacak: önce en popüler 20-30 oyun, ilgi görürse büyütülecek.

## Rakip
- https://makineceviri.org/ — benzer mantıkta. Henüz incelenmedi.

## Sıradaki adım (2026-11-16)
Rakip incelendi (`RAKIP_INCELEME.md`), ilk sürüm planı yazıldı (`PLAN_V1.md`). Fark: çok ekipli katalog; v1 sadece link verir, kurma v2'de.
Plandaki ilk üç iş aynı anda başlatılabilir:
1. Ekiplerin yama kataloglarını topla (ekip başına bir oturum, Sonnet).
2. `katalog.json` yapısını ve denetim kurallarını kesinleştir (Opus).
3. Genel mimari notunu yaz, `MIMARI.md` (Opus).
Ramazan'ın kararı gereken yerler: aday ~35 oyundan 20–30'unu seçmek, ekiplere bilgilendirme mesajını göndermek.

## Kurma (v2) durumu (2026-11-28)
- K1–K8 ve K10 tamam, sürüm 0.3.0. `cargo test` ve `npm test` geçiyor.
- **K9 tamam (2026-11-28):** RDR2'de yerel zip ile (yalnız debug deneme yolu) kur → oyunu aç → kaldır denendi. Türkçe ve diğer modlar sorunsuz; kaldırınca 3 dosya orijinaline döndü (sha256). Denenmeyenler: gerçek sunucudan indirme, Program Files'taki oyun.
- Kötü niyetli zip test betiği: `uygulama/araclar/kotu_zip_uret.py` (çıktısı depoya eklenmez).
- Kurma metinleri listesi: `KURMA_METINLERI.md`.

## İleride belki (emin değiliz, çok düşük ihtimal)
- Bizim kurduğumuz oyunlarda ana menüde / açılışta logo ya da "Türkçe Yama Rehberi" yazısı (2026-11-28). Oyun dosyalarına kendimiz dokunmayız; ancak yama ekipleri kendi paketlerine eklerse olabilir.

## Konuşulup elenenler
- Otomatik Türkçe altyazı programı (Whisper + yerel çeviri) önerildi, elendi: dizi/film altyazısı yapan yeterince site ve kişi var.
- Endişeler konuşuldu: ekip izinleri (çoğu ücretsiz yapıyor, link verilir ya da izin alınır), bakım yükü (takip sistemiyle çözülecek). Rakip var diye vazgeçilmedi; farkı net koymak gerekiyor.

## Elimizdeki imkânlar
- Daha önce SteelSeries GG için Türkçe yama yapıldı (C:\AG_Local\masaüstü pc\gg_turkce: KUR.bat / GERI_AL.bat, yedekleyip kuran ve geri alan mantık). Programın kur/kaldır kısmı bu mantığa benzer.
- Yerel çeviri modeli kurulu: Hy-MT2 7B, E:\YapayZeka (llama-server, port 8085).

## Kullanıcı notu
Ramazan yazılımcı değil; sade Türkçe, kısa ve dürüst anlatım istiyor.
