# Aday Oyunlar — Yeni Araştırma (v2)

Tarih: 2026-12-14 · Ölçüt: **en çok aranan oyunlar** (Steam en çok oynanan listeleri + Türkiye'de popülerlik).
Amaç: `veri/ADAY_OYUNLAR.md` (41 aday) ve katalogdaki 76 oyunda OLMAYAN, popüler ama resmî Türkçesi olmayan ve fan yaması bulunan oyunları bulmak.

**Programın temel amacı (Ramazan'ın ifadesiyle):** Farklı grupların yaptığı yamaları tek bir yerde, tek bir programda toplamak; kurulumu dahil her şeyi o programdan halletmek. Bu yüzden asıl değerli adaylar **birden çok ekibin yama yaptığı** oyunlardır — tek ekibin yaması olan oyunu zaten doğrudan o ekip verir.

**Nasıl okunur:** Aşağıdaki 6 oyun web araştırmasıyla doğrulandı: resmî Türkçe yok (Steam sayfasından kontrol edildi) + fan yamaları mevcut. Ramazan beğendiklerini seçecek; seçilenler `ADAY_OYUNLAR.md` formatına çevrilip kataloğa eklenebilir.

## Listeye eklenecek adaylar

> **DURUM (15 Aralık 2026): 6 oyunun tamamı kataloğa EKLENDİ** ✅ — Skyrim SE, Terraria, Lethal Company, Helldivers 2, GTA V Legacy + Enhanced, Minecraft Dungeons. Aşağıdaki tablo araştırma anındaki hâliyle korunmuştur.

| # | Oyun | Steam appid | Resmî Türkçe | Yama | Ücretsiz mi | Kısa not |
|---|---|---|---|---|---|---|
| 1 | ✅ EKLENDİ — The Elder Scrolls V: Skyrim Special/Anniversary Edition | 489830 (SE) / 1170620 (AE) | Yok | elderscrolls.com.tr + NexusMods (mod 70113); kurulum rehberi mevcut | Evet | Çok popüler; yama SE/AE sürümünü hedefliyor, VR ayrı. |
| 2 | ✅ EKLENDİ — Terraria | 105600 | Yok | hangartr.com listesi #146 (Steam · GOG) | Evet | Hem Steam hem GOG sürümü var. |
| 3 | ✅ EKLENDİ — Lethal Company | 1966720 | Yok | turkyama.net + hangarceviri.com (Hangar Premium); %100 çevrildi ama henüz indirmeye kapalı ("test ediliyor") | Evet | Yama bitmiş ama yayınlanmamış; eklenmeden son durumu tekrar kontrol edilmeli. |
| 4 | ✅ EKLENDİ — Helldivers 2 | 553850 | Yok (Steam'de 14 dil, TR yok — 9 Aralık 2026 doğrulandı) | Topluluk yamaları mevcut; güncel/aktif olduğu tam doğrulanmadı | Evet | Çok popüler. Yamanın hangi sürümde çalıştığı kurulumda test edilmeli. |
| 5 | ✅ EKLENDİ — GTA V (Legacy / Enhanced, iki ayrı kalem) | 271590 (Legacy) / 3240220 (Enhanced) | Yok (Steam'de 13 dil, TR yok — 2 Ekim 2026 doğrulandı) | Gönüllü çeviri ekiplerinin yamaları var; oyuneks.com/blog + gamer.com.tr | Evet | Çok popüler. Enhanced sürümünde Legacy yamasının çalışacağı garanti değil; GTA Online'da ban riski tartışmalı (yama dosyasına dokunmuyorsa sorun yok). İki appid ayrı kalem olarak eklenebilir. |
| 6 | ✅ EKLENDİ — Minecraft Dungeons | 1672970 | Yok (Steam: "Türkçe desteklenmemektedir" — 15 dil listesinde TR YOK) | turkceyamalik.com + technopat.net rehberi; hangartr listesinde de var | Evet | NOT: Minecraft'ın kendisi (Java/Bedrock) resmî Türkçeli; Dungeons ayrı oyun. |

## Bu turda ELENENLER (sebep: yama yok veya resmî Türkçe var)

| Oyun | Sebep |
|---|---|
| Cyberpunk 2077 | Resmî Türkçe VAR (arayüz + altyazı; dublaj yok). CeBo Translator Steam sayfasından doğruladı: 19 dil, TR var. |
| Minecraft (Java/Bedrock) | Resmî Türkçe VAR (tr_tr Java'da ve Bedrock'ta mevcut). CurseForge "Turkce Yama" sadece mod çevirisi. |
| Path of Exile 2 | 1.0 sürümüyle (11 Aralık 2026) resmî Türkçe GELDİ. İstenirse "resmî çıktı, yama da var" notuyla ayrıca eklenebilir: github.com/EsintisiYeter/poe2-turkce-yama (94.000+ çeviri). |
| Apex Legends | Resmî TR yok (doğrulandı) AMA güvenilir/güncel bir fan yaması bulunamadı; forumlar "yok" diyor. Eklenmedi. |
| Baldur's Gate 3, Stardew Valley, Witcher 3 | Daha önce elendi: hepsinde resmî Türkçe var. |

## 15 Aralık 2026'da doğrulandı — 5 oyunun TAMAMI resmî Türkçeli → ELENENLER
Steam mağaza sayfalarındaki dil tablolarından kontrol edildi (15 Aralık 2026):

| Oyun | Steam appid | Resmî Türkçe durumu |
|---|---|---|
| Dead by Daylight | 381210 | VAR — arayüz + altyazı |
| Warframe | 230410 | VAR — arayüz + altyazı |
| Rust | 252490 | VAR — arayüz + seslendirme (dublaj) |
| PUBG: Battlegrounds | 578080 | VAR — yalnızca arayüz (ses/altyazı yok) |
| Marvel Rivals | 2767030 | VAR — arayüz + altyazı |

Hepsi resmî Türkçe desteklediği için kataloga eklenmedi (katalog kuralı: `resmi_turkce: false` olan, yani fan yaması gereken oyunlar). **Böylece "doğrulanmamış" listesi tükendi**; yeni aday gelmedikçe bu dosya kapandı.

> Not: PUBG'de yalnızca arayüz çevrilidir (oyun içi altyazı/ses İngilizce); istenirse ileride fan yaması çıkarsa gündeme alınabilir.

## Kaynaklar
- PCGamingWiki "List of Turkish fan translations": https://www.pcgamingwiki.com/wiki/List_of_Turkish_fan_translations (en kapsamlı yama listesi)
- hangartr.com/yamalar (285+ kayıt), turkyama.net, bizimyama.com, turkceyamali.com (552 kayıt), blizzelfyama.com, hangarceviri.com
- Steam en çok oynanan: steamdb.com/en/tools/steam-charts, tierlistmaps.com