# Aday Oyunlar — Xbox/Game Pass + EA app + Ubisoft Connect Taraması

Tarih: 2026-12-16 · Amaç (YOL_HARITASI C bölümü): katalogda OLMAYAN, resmî Türkçesi olmayan ve fan yamalı oyunları bulup eklemek; bu tur Xbox/Game Pass, EA app ve Ubisoft Connect üzerinden oynanan oyunlara odaklandı.

**Durum: TAMAMLANDI ✅** — 12 oyun doğrulandı ve kataloğa EKLENDİ (16 Aralık 2026). Aşağıdaki tablo araştırma anındaki hâliyle korunmuştur.

## Yöntem
1. Xbox/Game Pass, EA app ve Ubisoft Connect katalogları ile hangartr.com/yamalar tarandı; katalogda olmayan popüler oyunlar çıkarıldı.
2. Her adayın Steam appid'si ve resmî Türkçe durumu `katalog/steam_dil.py` + Steam API (storesearch) ile doğrulandı: 12 oyunun TAMAMI resmî Türkçesiz çıktı.
3. Yama sayfaları tek tek açılıp (HTTP 200 doğrulaması) son güncelleme tarihi, sürüm ve ücret durumu not edildi; JSON-LD `dateModified` alanları Hangar sayfasından çekildi.

## Kataloğa EKLENENLER (16 Aralık 2026)

| # | Oyun | Steam appid | Platform | Yama | Ücret |
|---|---|---|---|---|---|
| 1 | Far Cry 5 | 552520 | Ubisoft Connect | Rock Erdem (PCGamingWiki teyitli) | ÜCRETSİZ |
| 2 | Far Cry 6 | 2369390 | Ubisoft Connect | PSYama (YENİ ekip), v1.0, 23 Eki 2026 | ÜCRETSİZ |
| 3 | Battlefield V | 1238810 | EA app / Steam | TG Yama, mağaza paketi | Ücretli (129,99 TL) |
| 4 | Need for Speed Heat | 1222680 | EA app / Steam | Anonymous Çeviri + Hangar Çeviri (Premium), v1.0 | ÜCRETSİZ + Ücretli |
| 5 | Assassin's Creed Unity | 289650 | Ubisoft Connect | Animus Projesi (YENİ ekip), v1.0, Dead Kings DLC dahil | ÜCRETSİZ |
| 6 | Assassin's Creed Syndicate | 368500 | Ubisoft Connect | Animus Projesi, v1.0, iki DLC dahil | ÜCRETSİZ |
| 7 | Star Wars Outlaws | 2842040 | Ubisoft Connect / Steam / Epic | Türkçe Yamalı Ekibi (YENİ ekip; Sinners Crown grubu), %100 Türkçe | ÜCRETSİZ |
| 8 | Prince of Persia: The Lost Crown | 2751000 | Xbox / UPLAY / Switch | Sinnerclown Çeviri, v1.0, tüm DLC'ler dahil | ÜCRETSİZ |
| 9 | Mortal Kombat 11 | 976310 | Steam / Xbox | Hangar Çeviri (Premium), v1.0, 28 Eki 2026 | Ücretli |
| 10 | Dishonored 2 | 403640 | Steam / Epic / GOG / Xbox | Hangar Çeviri (Premium), v1.0, 12 Kas 2026 | Ücretli |
| 11 | Mafia III: Definitive Edition | 360430 | Steam / Xbox | Hangar Çeviri (Premium) + Türkçe Yamalı Ekibi, hikâye DLC'leri dahil | ÜCRETSİZ + Ücretli |
| 12 | Avowed | 2457220 | Xbox Game Pass / Steam | Calypso Çeviri V8 (DeepL tabanlı), exe yükleyici | ÜCRETSİZ |

Bu turda eklenen ekipler: **Animus Projesi** (animusprojesi.com), **PSYama** (psyama.com — "PlayStation İçin Türkçe Yamalar"), **Türkçe Yamalı Ekibi** (turkceyamali.com — arşiv platformu, kendi yamaları bu etiketle), **Rock Erdem** (rockerdem.net).

## Bu turda ELENENLER / BEKLEYENLER

| Oyun | Sebep |
|---|---|
| Forza Horizon 5 (1551360) | Resmî Türkçe VAR — yamaya gerek yok. |
| Gears 5 (1097840) | Resmî Türkçe VAR. |
| Sea of Thieves (1172620) | Resmî Türkçe VAR. |
| Doom: The Dark Ages (3017860) | Resmî Türkçe VAR. |
| Grounded (962130) | Resmî Türkçe VAR. |
| EA SPORTS FC 25 (2669320) | Resmî Türkçe VAR. |
| Microsoft Flight Simulator 2020 | Resmî Türkçe YOK ama: (a) yamada ekip kredisi doğrulanamadı, (b) topluluk onayı %17 gibi düşük, (c) yalnızca 1.19–1.27 arası sürümlerle uyumlu (güncel MSFS daha yüksek). Şüpheli — bir sonraki tura bırakıldı. |
| Makine Çeviri'nin Avowed / Mafia III paketleri | hangartr.com'da göründü ama sayfa "Yakında Geliştiriliyor" — yamalar hazır değil, eklenmedi. |

## Bilinen eksikler / notlar
- Battlefield V yaması SADECE çevrimdışı çalışır (EA Anti-Cheat çevrim içi modlarda devre dışı bırakır) ve yalnızca War Stories modu %100 çevrilmiştir — katalog girdisinde uyarı olarak işaretli.
- Hangar Premium yamalarında fiyat_notu mevcut Hogwarts Legacy girdisiyle aynı metni kullanıyor (1 ay 149,99 TL / 3 ay 349,99 TL).
- gog_id/epic_id alanları bu turda da doldurulmadı (önceki turun notuna bkz.).

## Kaynaklar
- hangartr.com/yamalar — platform etiketli yama listesi
- hangarceviri.com — yama sayfaları (JSON-LD `dateModified` ile tarih doğrulaması)
- turkceyama.com, turkceyamali.com, tgyama.com, rockerdem.net, calypsoceviri.com — yama kaynak siteleri
- Steam appdetails API + storesearch + katalog/steam_dil.py — resmî Türkçe ve isim doğrulaması
- PCGamingWiki "List of Turkish fan translations" — Far Cry 5 teyidi