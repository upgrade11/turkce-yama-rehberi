# YOL HARİTASI — Türkçe Yama Rehberi

Güncelleme: 15 Aralık 2026 · Bu dosya **tek rehberdir**: ne yapıldı, ne yapılacak, hangi iş hangi dosyada.
Yeni bir oturum/AI başlarsa önce `DEVIR.md`, sonra bu dosyayı okusun.

---

## 1) Hangi dosya ne işe yarar? (karışmasın diye)

| Dosya | Görevi | Kim günceller |
|---|---|---|
| `YOL_HARITASI.md` | Genel plan + durum özeti (BU DOSYA) | Her iş bittiğinde işaretlenir |
| `DEVIR.md` | Teknik devir notu: klasör yapısı, komutlar, kurallar | Mimari değişince |
| `katalog/katalog.json` | **Tek doğruluk kaynağı**: oyunlar, ekipler, yamalar | Sadece katalog işleri |
| `katalog/denetle.py` | Katalog doğrulayıcı (0 hata şart) | Değişmez |
| `veri/ADAY_OYUNLAR*.md` | Aday oyun listeleri + "eklendi" işaretleri | Araştırma sonrası |
| `PLAN_V1.md`, `MIMARI.md`, `KURMA_PLANI.md` | Tarihi tasarım belgeleri (sözleşme niteliğinde) | Sadece karar değişince |
| `NOTLAR.md`, `RAKIP_INCELEME.md` | Araştırma notları | Arşiv, dokunulmaz |

**Kural:** Yeni bir fikir/dosya açmadan önce buraya yaz. Aynı iş iki yere yazılmaz; katalog tek kaynak, plan tek kaynak.

---

## 2) Şu ana kadar TAMAMLANDI ✅

- [x] Katalog: **83 oyun, 11 ekip, 224 yama** (son ekleme: 15 Ara — Skyrim SE, Terraria, Lethal Company, Helldivers 2, GTA V Legacy+Enhanced, Minecraft Dungeons)
- [x] Oyun bulma (Steam klasörleri) + elle oyun ekleme
- [x] Yama kartları: ücretsiz/ücretli, makine/elle, sürüm uyarısı, ekip linki
- [x] Tek tıkla kur/kaldır (zip yamaları): yedekleme, geri alma, iptal, kilitler, güvenlik denetimi (.asi/.js/.jar izin ister)
- [x] Kurulu Yamalar sayfası + ana sayfa vitrin karuseli + istatistik kartları
- [x] Filtreler, komut paleti, tema (koyu/açık), hareketi azaltma
- [x] Tasarım yenileme (modern görünüm) — 84c4dda
- [x] Kurulum paketi üretimi (NSIS, ~3,7 MB) + GitHub'a push

---

## 3) SIRADAKİ İŞLER (öncelik sırasıyla)

### A. Kısa vade — bu hafta
- [ ] **Detay sayfalarını gözden geçir** ("detaylara sonra bakarız" demiştik): `uygulama/src/bilesenler/Detay.tsx` — yama kartları, kurulum durumu, uyarılar doğru mu görünüyor?
- [ ] **Katalog güncelleme akışını test et**: program açılınca katalog internetten yenileniyor mu? (PLAN_V1 maddesi; durum teyit edilecek)
- [ ] Yeni oyun adayı taraması: `veri/ADAY_OYUNLAR_YENI.md`'deki "doğrulanmamış" listesi (Dead by Daylight, Warframe, Rust, PUBG, Marvel Rivals)

### B. Orta vade — 1. sürüm yayın
- [ ] Hata bildirme formu ("bu yama çalışmadı" linki, hesapsız)
- [ ] Programın yeni sürümü çıkınca uyarı (güncelleyici)
- [ ] exe türü yamalar: en azından "ekibin kurulumunu aç" butonu
- [ ] Yayına hazırlık: GitHub Releases + basit bir güncelleme kanalı

### C. Uzun vade — 2. sürüm
- [ ] Epic / GOG oyun tarama
- [ ] Xbox/Game Pass, EA app, Ubisoft Connect (PLAN_V1'de bilinçli dışarıda)
- [ ] Katalog editörü: kataloğu programın içinden düzeltme önerisi gönderme

---

## 4) Çalışma kuralları (her oturum için)

1. **Test şart:** `npx tsc --noEmit` + `npm test`; katalog değişirse `python katalog/denetle.py katalog/katalog.json` → 0 hata.
2. **Commit küçük, Türkçe, tek iş.** Push'tan önce haber ver (genel onay varsa yap).
3. **Katalog değişikliği** = araştırma + denetle + commit. Aday listelerine ✅ EKLENDİ işareti koymayı unutma.
4. **Yeni özellik** = önce bu dosyaya madde ekle, sonra kodla, sonra işaretle.
5. Detay sayfaları, kurulum akışı gibi büyük konular bitince `DEVIR.md` güncellenir.

---

## 5) Bilinen notlar / tuzaklar

- Lethal Company: turkyama.net hâlâ "test ediliyor" diyor, Hangar yayında → çelişki notu yamada duruyor.
- Skyrim: Bethesda.net'teki eski yama güncellenmiyor; Nexus sürümü (70113) esas.
- GTA V Online: yamalı oyunla Online'a girmek ban riski tartışmalı — uyarı kartlarda.
- Hangar Premium yamalarında fiyat sayfada yok → "fiyat_notu" alanına yazılıyor.
- Discord şeması `discord.gg/...` kalıbını kabul eder; özel alanlar (ör. discord.elderscrolls.com.tr) "not"a yazılır.