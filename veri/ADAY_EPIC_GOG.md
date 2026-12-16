# Aday Oyunlar — Epic / GOG Taraması

Tarih: 2026-12-16 · Amaç (YOL_HARITASI C bölümü): katalogda OLMAYAN, popüler, resmî Türkçesi olmayan ve fan yamalı oyunları bulup eklemek; özellikle Steam dışında Epic/GOG'dan da oynanan oyunlara odaklanmak.

**Durum: TAMAMLANDI ✅** — 9 oyun doğrulandı ve kataloğa EKLENDİ (16 Aralık 2026). Aşağıdaki tablo araştırma anındaki hâliyle korunmuştur.

## Yöntem
1. hangartr.com/yamalar (285 kayıt) + PCGamingWiki "List of Turkish fan translations" tarandı; katalogda olmayan popüler oyunlar çıkarıldı.
2. Her adayın Steam appid'si ve resmî Türkçe durumu `katalog/steam_dil.py` ile doğrulandı (15-16 Aralık 2026): 9 oyunun TAMAMI resmî Türkçesiz çıktı.
3. Yama sayfaları (hangarceviri.com) tek tek açılıp son güncelleme tarihi, sürüm ve ücret durumu not edildi.

## Kataloğa EKLENENLER (16 Aralık 2026)

| # | Oyun | Steam appid | Resmî Türkçe | Yama | Ücret | Mağazalar (yamanın destekledikleri) |
|---|---|---|---|---|---|---|
| 1 | SOMA | 282140 | Yok | Hangar Çeviri (Premium), v1.0, 15 Eki 2026 | Ücretli | Steam · Epic · GOG · Xbox |
| 2 | What Remains of Edith Finch | 501300 | Yok | Hangar Çeviri (Premium), v1.0, 5 Ara 2026 | Ücretli | Steam · Epic |
| 3 | Enter the Gungeon | 311690 | Yok | Hangar Çeviri, v1.0, 21 Eyl 2026 | ÜCRETSİZ | Steam · Epic · GOG |
| 4 | ULTRAKILL | 1229490 | Yok | Hangar Çeviri (Premium), v1.0, 1 Ağu 2026 | Ücretli | Steam (erken erişim sürümü) |
| 5 | Oxygen Not Included | 457140 | Yok | Hangar Çeviri (Premium), v1.0, 11 Kas 2026 | Ücretli | Steam · Epic · GOG |
| 6 | Don't Starve | 219740 | Yok | Hangar Çeviri (Premium), v1.0, 29 Eki 2026 | Ücretli | Steam |
| 7 | Bendy and the Ink Machine | 622650 | Yok | Hangar Çeviri, v1.0 (sayfa 2023, "güncel değil") | ÜCRETSİZ | Steam · Epic (turkceyama.org etiketi) |
| 8 | BioShock Infinite | 8870 | Yok | Hangar Çeviri (Premium), v1.0, 12 Eki 2026 | Ücretli | Steam |
| 9 | Mafia II: Definitive Edition | 1030830 | Yok | Oyun Çeviri (YENİ ekip), v1.0, 6 May 2026 | ÜCRETSİZ | Steam · Epic |

Not: "Mağazalar" sütunu yamanın sayfasında belirtilen desteklenen mağazalardır; oyunun kendisi genelde bu mağazaların tamamında da satılır.

## Bu turda ELENENLER / BEKLEYENLER

| Oyun | Sebep |
|---|---|
| BioShock (1), BioShock 2, BioShock: Remastered/2 Remastered | Hangar'da yamaları var (ücretsiz + Premium karışık) ama bu turda yalnızca Infinite eklendi; seri genellemesi istenirse ayrıca eklenebilir. |
| Don't Starve Together | Yalnızca Steam; Epic/GOG etiketi yok, ayırt edici değer düşük. Don't Starve (tekoyun) eklendi. |
| OMORI, Psychonauts | Hangar listesinde görüldü ama bu turda resmî Türkçe + yama doğrulaması yapılmadı; bir sonraki tura bırakıldı. |
| Enter the Gungeon — Myth Çeviri yaması | İkinci kaynak olarak bulundu (mythceviri.site) ama sayfa açılmadı/ölü olabilir; doğrulanamadı, eklenmedi. |

## Bilinen eksikler / notlar
- **gog_id ve epic_id alanları boş bırakıldı.** GOG'un arama API'si bu oturumda erişilemez oldu (DNS/404); Epic AppName ise kullanıcının kendi Epic kurulum manifestinden okunabiliyor. steam_appid her oyun için mevcut olduğundan denetleyici bunu yeterli görüyor. İstenirse kullanıcı PC başındayken GOG/Epic kurulumlarından doldurulabilir.
- Katalogda hâlâ epic_id/gog_id kullanan 0 kayıt var; bu alanların ilk kullanımı bu eklemelerle hazırlandı (şema desteği zaten vardı).

## Kaynaklar
- hangartr.com/yamalar — 285 kayıt, STEAM/EPIC/GOG/XBOX etiketli
- hangarceviri.com — yama sayfaları (tarih/sürüm/ücret doğrulaması buradan yapıldı)
- Steam appdetails API + katalog/steam_dil.py — resmî Türkçe doğrulaması
- turkceyama.com, yamatr.com — Mafia II: DE (Oyun Çeviri) yaması