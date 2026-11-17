# Rakip İnceleme: makineceviri.org (Makine Çeviri / Makine Launcher)

Tarih: 2026-11-15

## Kısa sonuç
Bizim planladığımız programın çok benzeri **zaten var ve ücretsiz**: Makine Launcher. Oyunları tarıyor, Türkçe yaması olanı gösteriyor, tek tıkla kuruyor, yedek alıp geri kaldırıyor. Ama **yalnızca kendi yamalarını** sunuyor; diğer ekiplerin (Calypso, Sinnerclown, Apex, Anonymous vb.) yamalarını göstermiyor. Fark yaratabileceğimiz yer burası.

## 1) Ne yapıyorlar?
- **Ne bu:** 2020'den beri çalışan, kâr amacı gütmeyen gönüllü topluluk. Discord'larında 67.800+ üye var (kendi sitelerine göre).
- **Launcher:** "Makine Launcher", Microsoft Store'dan indiriliyor, Windows 10/11. Şu an **açık beta (v0.2.5-beta)**. Kaynak kodu açık (AGPL-3.0, GitHub).
- **Tarama:** Steam, Epic ve GOG kütüphanesini tarıyor. Bulamazsa "Oyun Ekle" ile elle ekleniyor. Xbox/Game Pass, EA app, Ubisoft Connect v1.0'a planlı.
- **Kurma/kaldırma:** Tek tık. Kurmadan önce değişecek dosyaların yedeğini alıyor, yedek alamazsa hiç yazmıyor, kaldırınca orijinal dosyaları geri koyuyor. Oyun oynanırken Launcher'ın açık olması gerekmiyor.
- **Ücret:** Tamamen ücretsiz. "Abonelik, erken erişim, ödeme duvarı yok" diyorlar. Bağış (Kreosus) ve sponsorlukla ayakta duruyorlar.
- **Çeviri yöntemi:** Makine/yapay zekâ taslağı + gönüllü editör düzeltmesi. (Techolay rehberine göre ilk RDR2 çevirisi GPT-3.5 ile yapılmış.) Yani saf elle çeviri değil.
- **Kaç oyun:** Launcher'da **207 yama**, sitedeki katalogda 332 oyun, 86 oyun "yakında", 6 oyunun resmî Türkçesi var.
- **Güncellenen oyunlar:** Yama oyunun belirli sürümüne göre hazırlanıyor. Oyun güncellenirse yama bozulabiliyor; Launcher "Dosyalar Eksik" uyarısı + "Onar" düğmesi veriyor. Gerçek "oyun güncellenince haber ver" sistemi v1.0'a planlı, henüz yok.
- **Yol haritası:** Kararlı sürüm (v1.0), sonra canlı çeviri (ekrandaki yazıyı oyunun üstünde çevirme), sonra kendi Türkçe dil modelleri. Tarih vermiyorlar.
- **Topluluk:** Launcher'ın içinde forum/oylama/yama isteği var (giriş e-posta kodu veya Discord ile).

## 2) Eksikleri ve zayıf yanları
1. **Başka ekiplerin yamalarını göstermiyor.** v0.2.5 notunda "Başka sitelere yönlendiren düğmeler kalktı" yazıyor; önceden yönlendirme varmış, kaldırmışlar. Yani Calypso, Sinnerclown, Apex, Anonymous gibi ekiplerin yamalarına Launcher'dan ulaşılamıyor. Oyuncu "bu oyunun Türkçesi var mı" diye bakınca onların kataloğunda yoksa "yok" görünüyor.
2. **Hâlâ beta.** Kendileri yazıyor: "bazı oyunlarda çeviri çalışmayabilir ya da performans sorunu çıkabilir." Sürüm notları dondurma, donma, yanlış klasör, yarım kalan kurulum gibi düzeltmelerle dolu (v0.1.4'ten v0.2.5'e 10 sürüm).
3. **Birçok büyük oyunda tek tık yok.** Destek sayfasına göre Elden Ring, Assassin's Creed, RDR2, Stellaris, Battlefield 6, Anno 117 gibi oyunlarda ayrı araç, mod kurulumu veya elle adım gerekiyor. Elden Ring'de oyun özel simgeyle açılmalı, yamayla çevrimiçi mod kullanılamıyor (Easy Anti-Cheat).
4. **Oyun güncellenince yama bozuluyor.** RDR2 ve Mass Effect Andromeda için "oyun açılmayabilir; yamayı kaldırın, yamasız oynayın ve bize bildirin" yazıyor. Oyuncu yama güncellenene kadar bekliyor.
5. **Çeviri kalitesi makine tabanlı.** Gönüllü editör var ama 207 yamanın hepsinin eşit düzeltildiğine dair bir bilgi yok.
6. **Sadece Windows ve Microsoft Store.** Store'a bağımlı; doğrudan ZIP de var. Linux isteği GitHub'da açık duruyor (Linux Desteği, #8).
7. **Tek kaynağa bağımlılık.** Her şey tek ekibin sunucusuna ve gönüllülerine bağlı. Bağış/sponsorlukla ayakta duruyorlar.
8. **Sistemin ikinci kapısı:** İlk giriş için e-posta/Discord ile giriş istiyor (topluluk bölümü için; yama kurmak için gerekip gerekmediği doğrulanamadı).

## 3) Kullanıcılar neden şikâyet ediyor?
**Dürüst not:** Arayabildiğim kaynaklarda (arama motoru, Techolay, Technopat, GitHub, Steam topluluğu) **çok az doğrudan şikâyet** buldum. Reddit, Ekşi Sözlük ve YouTube yorumlarına arama motoruyla ulaşamadım; oradaki şikâyetleri göremedim. Aşağıdakiler bulabildiklerim:
- **Teknik sorun:** Technopat'ta bir kullanıcı yamayı "başarılı" kurduğu hâlde oyunun Türkçe olmadığını yazmış (AC Mirage, Ekim 2023; Launcher öncesi yama uygulaması). Bu, destek sayfalarındaki "Kuruldu ama oyun Türkçe değil" başlığıyla örtüşüyor.
- **Çeviri kalitesi:** Steam topluluğunda bir yorumcu Hearts of Iron IV yamasında bazı yerlerin "makine gibi" çevrildiğini, bir kelimenin yanlış çıktığını yazmış; font sorunları da anılmış. (Not: bu yorum doğrudan Makine Çeviri'ye ait olmayabilir; Türkçe yamalar genel konuşuluyor.)
- **Genel güven endişesi:** Türk forumlarında "oyun adı + Türkçe yama" diye aranınca virüslü siteler çıkıyor, güvenilir kaynak aranıyor. Makine Çeviri bu rehberlerde "güvenilir ve ücretsiz" diye listelenmiş (Techolay rehberi). Yani itibarı iyi.
- **Antivirüs yanlış alarmı:** Rakip bir ekip (Anonymous Çeviri) için Kaspersky yanlış alarmı anılmış; Launcher tipi programlarda ortak bir risk.
- **GitHub:** Yalnızca 2 açık konu var, ikisi de istek (Linux desteği, teşekkür/öneri). Kullanıcı sayısına göre çok az; asıl destek Discord'da yapılıyor.

Net şikâyet listesi çıkarmak için Discord'a bakmak gerek (girmedim, kayıt gerekir).

## Rakip ekipler (Techolay rehberi, Eylül 2025–Ocak 2026)
| Ekip | Yöntem | Ücret | Kurulum |
|---|---|---|---|
| Makine Çeviri | Makine + editör | Ücretsiz | Launcher |
| Calypso | Yapay zekâ | Ücretsiz | Her yama için setup dosyası |
| Sinnerclown | El + DeepL | Çoğu ücretsiz, erken erişim ücretli | Elle kopyalama |
| Apex | DeepL / eğitilmiş YZ / el | Karışık (aylık 149,99 TL abonelik dahil) | Site arayüzü |
| Anonymous Çeviri | El + YZ | Çoğu ücretli (249,9 TL) | Launcher |

## Bizim programın farkı ne olabilir
1. **Çok ekipli katalog (asıl fark).** Makine Çeviri sadece kendi yamalarını gösteriyor. Biz bir oyun için "şu 3 ekibin yaması var: hangisi ücretsiz, kim yaptı, hangi sürüme uygun" diye yan yana gösterelim. Oyuncunun her sitede ayrı aramasına gerek kalmaz.
2. **Ekip adı, link, ücret ve yöntem etiketi.** "Ücretsiz / ücretli", "makine / elle / karışık", güncelleme tarihi. Ekiplere hak ettiği kredi verilir, onlar da bizi sevmek zorunda kalır (rakip bunu yapmıyor).
3. **Önce ücretsiz ve güvenli olan.** Rakipler dosya indirtiyor; biz başta link verip kurulumu ekibin kendi sayfasına bırakabiliriz. Riski küçültür, izin sorunu çıkmaz. Antivirüs yanlış alarmı riski azalır.
4. **Oyun güncellenince uyarı.** Rakipte bu ancak v1.0'da gelecek ve tarihi yok. Küçük bir katalog için (20–30 oyun) "oyun şu sürüme güncellendi, yama en son şu sürümle test edildi" bilgisini elle ya da yarı otomatik tutabiliriz.
5. **Sade ve kısa.** Rakibin ekranlarında Makine robotu, topluluk duvarı, giriş, yol haritası var. Biz yalnızca "oyunlarım → yaması var mı → kur/kaldır" yapabiliriz; yeni gelen oyuncu için daha az karmaşa.

**Risk (dürüstçe):** Rakip 207 yamayla bizim 20–30'umuzu geçmiş durumda ve ücretsiz. Sadece "tara + kur" ile fark yok; fark ancak yukarıdaki 1. madde (birden çok ekibi gösterme) ile oluşur. O da ekiplerin izin/ilişki sorununa bağlı.

## Kaynaklar
- Site ana sayfa: https://makineceviri.org/
- Destek sayfası: https://makineceviri.org/rehber/
- Launcher GitHub: https://github.com/MakineCeviri/Makine-Launcher
- Sürüm notları: https://github.com/MakineCeviri/Makine-Launcher/releases
- GitHub konuları: https://github.com/MakineCeviri/Makine-Launcher/issues
- Techolay rehberi (güvenilir yama ekipleri): https://techolay.net/sosyal/konu/guvenilir-turkce-yama-ekipleri-ve-siteler.147247/
- Technopat AC Mirage şikâyeti: https://www.technopat.net/sosyal/konu/ac-mirage-makine-ceviri-yamasi-calismiyor.2869435/
- Donanımhaber forum (virüslü yama siteleri uyarısı): https://forum.donanimhaber.com/makine-cevirisi-translate-alt-bolumu-acilmistir--144535035-2
- Steam topluluğu (HOI4 yama yorumu): https://steamcommunity.com/sharedfiles/filedetails/comments/3422858704
- Kreosus (bağış): https://kreosus.com/makineceviri/

## Eksik kalan
Reddit, Ekşi Sözlük, YouTube yorumları, Discord ve Microsoft Store yorumlarına ulaşamadım; şikâyet bölümü bu yüzden zayıf. İstenirse Store yorumlarına elle bakılabilir.
