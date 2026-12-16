# Türkçe Yama Rehberi — Tasarım Yönü (v1 taslak)

**Kimlik:** "Yan yana koy, doğru olanı seç." Program bir yama *mağazası* değil, bir *karşılaştırma aracı*.
Görsel dil: koyu, sinematik oyun görselleri + üstünde sakin, okunaklı bir "veri katmanı".
Rakiplerden ayrım: mor yok, turuncu yok, maskot yok. İmza renk **Lale kırmızısı**.

Canlı örnek: `taslak.html` (tek dosya, tarayıcıda açılır). Kural ile taslak çelişirse bu dosya geçerli.

## 1. Renkler (CSS değişkeni adlarıyla)
| Token | Değer | Kullanım |
|---|---|---|
| `--bg` | `#0A0C10` | Sayfa zemini |
| `--surface` | `#12151B` | Kart, panel |
| `--surface-2` | `#1A1E26` | Hover, iç kutu |
| `--line` | `rgba(255,255,255,.08)` | İnce çizgi, kenar |
| `--text` | `#F2F4F7` | Ana metin |
| `--text-2` | `#A3AAB8` | İkincil metin |
| `--text-3` | `#6B7280` | Etiket, pasif |
| `--brand` | `#FF4757` | Lale kırmızısı: "En uygun", ana buton, seçili sekme |
| `--brand-soft` | `rgba(255,71,87,.14)` | Vurgu zemini |
| `--free` | `#3DDC97` | Ücretsiz |
| `--paid` | `#F7C948` | Ücretli |
| `--warn` | `#FF9F43` yalnız ikonla | Uyarı metni (tek başına renk anlamı taşımaz) |

- Kırmızı **yalnızca** öneri/aksiyon için. Hata mesajı kırmızı değil, ikon + metinle gösterilir.
- Renk tek başına bilgi taşımaz: ücret rozetinde her zaman yazı da var ("Ücretsiz").
- Görsel üstündeki metin her zaman koyu degrade (scrim) üzerinde durur; kontrast ≥ 4.5:1.

## 2. Yazı tipi
- Başlık: **Sora** 600/700. Gövde: **Inter** 400/500/600. Sayılar: Inter `tabular-nums`.
- Programa gömülecek (çevrimdışı çalışmalı). İkisi de Türkçe karakterleri tam destekler.
- Ölçek (px): 12 · 13 · 14 (gövde) · 16 · 20 · 28 · 40 · 56 (hero). Satır yüksekliği gövdede 1.5, başlıkta 1.1.
- Etiketler: 11–12px, büyük harf, `letter-spacing: .08em`, `--text-3`.

## 3. Boşluk, köşe, gölge
- Boşluk adımı 4px: 4 · 8 · 12 · 16 · 24 · 32 · 48 · 64. Sayfa kenar boşluğu 32px (dar pencerede 16px).
- Köşe: rozet 999px (hap), buton/girdi 10px, kart 14px, büyük panel 20px.
- Gölge: zemin koyu olduğu için gölge yerine **ışık** kullanılır: kenar `--line` + hover'da `0 20px 40px -16px rgba(0,0,0,.7)`.
  "En uygun" kartı: `0 0 0 1px var(--brand), 0 24px 60px -20px rgba(255,71,87,.45)`.
- Kapak oranı 2:3 (600×900), hero 96:31 (1920×620), yatay kart 460:215 (header).

## 4. Animasyon
| Olay | Süre | Eğri | Ne olur |
|---|---|---|---|
| Ekran geçişi | 280ms | `cubic-bezier(.2,.8,.2,1)` | Yeni ekran 8px aşağıdan solarak gelir |
| Kart hover | 180ms | aynı | Kart 4px kalkar, kapak %4 büyür, kenar parlar |
| Liste açılışı | 40ms aralıklı, en çok 12 öğe | aynı | Kartlar sırayla belirir |
| Karşılaştırma açılışı | 320ms, sütunlar 70ms aralıklı | aynı | "En uygun" en son ve hafif parlamayla |
| Hero arka planı | 20s | linear | Çok yavaş yakınlaşma (Ken Burns) |
| Buton basma | 100ms | ease-out | `scale(.97)` |

- Sadece `transform` ve `opacity` canlandırılır (akıcılık için).
- **Hareketi azalt:** Windows ayarı (`prefers-reduced-motion`) veya programın kendi Ayarlar anahtarı açıksa tüm hareket kapanır, sadece 120ms solma kalır. Hero yakınlaşması tamamen durur.

## 5. Oyun görselleri
- Kaynak sırası: (1) bilgisayardaki Steam önbelleği `Steam\appcache\librarycache\<appid>\` (çevrimdışı, hızlı) → (2) Steam CDN `cdn.cloudflare.steamstatic.com/steam/apps/<appid>/library_600x900.jpg`, `library_hero.jpg`, `logo.png`, `header.jpg` → (3) yedek görünüm.
- Yeni oyunlarda eski adresler 404 verebiliyor (taslakta da görülüyor); bu yüzden yedek görünüm zorunlu.
- **Yedek görünüm:** oyun adından türetilen sabit renkli koyu degrade + ortada oyunun adı (Sora 700). Logo yoksa logo yerine adı yazılır. Hiçbir zaman kırık resim ikonu görünmez.
- Görseller tembel yüklenir (`loading="lazy"`), yüklenince 200ms solarak gelir.

## 6. Ekranlar ve katmanlar
- **Ana katman (her zaman görünür):** Üst çubuk (logo · Oyunlarım · Tüm Oyunlar · arama · Tara), içerik.
- **İkinci katman:** Ayarlar (sağdan açılan panel), katalog bilgisi, ekip bilgisi, tarama klasörleri.
- Oyunlarım: üstte öne çıkan oyun (hero), altında kapak ızgarası. Kapakta: ad, "N yama · M ücretsiz".
- Oyun detayı: hero + logo, tek satır özet, **Karşılaştırma** (ekranın yıldızı), resmî Türkçe bilgisi.
- Tüm oyunlar: üstte filtre çipleri (Yüklü · Ücretsiz var · Yöntem · Ekip) + sıralama, altında ızgara.

## 7. "En uygun seçenek" kuralı (taslaktaki puanlama)
Ücretsiz +3 · Yöntem: elle +3, karışık +2, makine +1, bilinmiyor 0 · Son 30 günde güncellendi +2, 90 gün +1 · Uyarı varsa −2.
En yüksek puan "En uygun" rozeti alır; eşitlikte en yeni tarih kazanır. Kartın altında **neden** önerildiği tek satırla yazar ("Ücretsiz · elle çeviri · 12 gün önce güncellendi"). Program hiçbir ekibi kötülemez; diğerleri nötr gösterilir.

## 8. Bileşenler
| Bileşen | Not |
|---|---|
| `TopBar` | Logo, sekmeler (seçili: altta 2px kırmızı çizgi), arama (Ctrl+K), Tara butonu, ayar ikonu |
| `Hero` | Arka plan + scrim + logo/ad + özet + ana buton |
| `GameCover` | 2:3 kapak, hover kalkışı, alt bilgi şeridi, yedek görünüm |
| `GameImage` | Kaynak sırasını ve yedek görünümü yöneten tek bileşen |
| `PriceBadge` | Ücretsiz (yeşil) / Ücretli (sarı), her zaman yazılı |
| `MethodBadge` | Elle · Karışık · Makine · Bilinmiyor; ikon + yazı |
| `CompareBoard` | Ekip sütunları, satırlar hizalı (Ücret, Yöntem, Yama sürümü, Güncelleme, Not), "Sadece ücretsiz" anahtarı |
| `PatchColumn` | Tek ekip sütunu; `best` durumunda kırmızı çerçeve + "En uygun" şeridi |
| `FilterChip` | Açılıp kapanan hap; seçili: `--brand-soft` zemin |
| `SortSelect` | Ada göre · Yama sayısı · Son güncelleme |
| `SettingsDrawer` | Sağdan kayan panel; Hareketi azalt, tarama klasörleri, katalog tarihi |
| `EmptyState` | İkon + tek cümle + tek buton |
| `ExternalLink` | Ekibin sitesine gider, ↗ ikonlu; tarayıcıda açılır |

## 9. Erişilebilirlik
Tüm tıklanabilirler klavyeyle gezilir; odak halkası 2px `--brand` + 2px boşluk. Tıklama alanı en az 36px.
İkon tek başına kullanılmaz, yanında yazı ya da `aria-label` olur.

---

# v2 — Cesur sürüm (taslak: `taslak-v2.html`)
v1 kuralları geçerli; aşağıdakiler üzerine eklenir ya da v1'in yerine geçer.

## v2.1 Dinamik tema
- Vurgu rengi `--ac` ve arka plan ışımaları `--g1`/`--g2` sabit değil; seçilen oyunun kapağından üretilir (detay ekranı + kapak üzerine gelince). Ana sayfa ve Tüm Oyunlar'da yedek renk **lale kırmızısı** `#FF4757`.
- Renk kaynağı sırası: hazır palet (katalogda ya da önbellekte) → canvas ile `header.jpg`'den çıkarma (36×36 küçültüp ton kovalarına ayır) → oyun adından türetilmiş renk.
- Okunabilirlik: vurgu rengi her zaman açıklık %60–66, doygunluk ≥ %60'a çekilir. Sarı/yeşil tonlarda buton yazısı koyu (`--ac-ink`), diğerlerinde beyaz.
- Geçiş: `@property` ile kayıtlı renk değişkenleri, 0,7–1 sn yumuşak geçiş. Arka planda iki büyük bulanık ışık lekesi 40 sn'de çok yavaş kayar.
- Gerçek programda canvas CORS sorunu çıkarsa renkler tarama sırasında Rust tarafında hesaplanıp önbelleğe yazılır.

## v2.2 Tarama şovu
- İlk açılışta (oturumda bir kez) ve "Tara" basınca. Oyunlar bulundukça kapaklar aşağıdan, hafif dönerek uçup gelir (260 ms aralık, yaylanan eğri `cubic-bezier(.34,1.4,.5,1)`).
- Yaması olan kapakta: parıltı süpürmesi + vurgu renkli halka + arkadaki "TR N yama" sekmesi çıkar. Sayaçlar artarak sayar, üstte ince ilerleme çubuğu.
- Bitince sonuç cümlesi: "16 oyun bulundu · 10'unda Türkçe yama var". Yaması olmayanlar kaybolur, kalanlar FLIP ile kayarak yerine oturur; yamasızlar alttaki tek satıra toplanır (ikinci katman).

## v2.3 Yama Pusulası (sabit "EN UYGUN" kaldırıldı)
- Öncelik çipleri: **Ücretsiz · Elle çeviri · Güncel (≤ 90 gün) · Sürüm uyumlu**. Varsayılan: Ücretsiz + Güncel.
- Sıralama: seçili önceliklerden kaç tanesine uyduğu → tüm ölçütlere uyum sayısı → en yeni tarih.
- Kart değişimi FLIP animasyonuyla (520 ms). İlk karta "Senin önceliklerine göre ilk sırada" etiketi; her kartta uyum çubuğu ("2/3 önceliğine uyuyor") ve sıra numarası (01, 02…).
- Uymayan bilgi satırı soluklaşır; hiçbir ekip kötülenmez, alt notta "sıra yalnızca senin seçtiğin önceliklere göre" yazar.

## v2.4 Kapak duvarı
- Oyunlarım = büyük kapak ızgarası (en az 210 px genişlik). Ekranın tepesinde dev başlık (Sora 800, 64 px) + sonuç cümlesi.
- Üzerine gelince: 3B eğilme (en çok 14°/18°), imleci izleyen ışık parlaması, vurgu renkli kenar ışıması, arkadan yukarı çıkan "TR N yama" sekmesi. Klavye odağında da aynı görünüm (eğilme hariç).

## v2.5 Uyumluluk zaman çizgisi
- Detayda, karşılaştırmanın üstünde. Tek yatay çizgi; logaritmik ölçek (Bugün · 1 ay · 3 ay · 6 ay · 1 yıl…), çünkü yamaların çoğu son aylarda.
- Kesikli dikey çizgi: oyunun son güncellemesi (gerçek kaynak: `steamapps\appmanifest_<id>.acf` içindeki `LastUpdated`).
- Yama noktaları: **Uyumlu** (oyun güncellemesinden sonra, yeşil) · **Belki uyumlu** (en çok 60 gün önce, sarı) · **Eski** (gri). Tarihi olmayanlar altta ayrıca listelenir.
- Noktanın üstüne gelince ilgili pusula kartı vurgulanır. Etiketler üst üste binmesin diye alt satırlara dağıtılır.

## v2.6 Komut paleti (Ctrl+K)
- Üst çubuktaki arama kutusu paleti açar. Oyunlar (yüklü olanlar önce, küçük `header.jpg`, yama sayısı) + komutlar (Oyunlarım, Tüm Oyunlar, Yeniden tara, Hareketi azalt).
- ↑↓ gezinme, Enter açar, Esc kapatır; eşleşen harfler vurgu renginde.

## v2 ek bileşenler
`ThemeProvider` (renk çıkarma + önbellek) · `ScanShow` · `CoverWall` / `TiltCover` · `CompatTimeline` · `PriorityChips` + `CompassBoard` / `CompassCard` · `CommandPalette` · `useFlip` (FLIP yardımcısı).

## v2 hareket kuralları
Yalnızca `transform` ve `opacity` (ışımalar hariç, onlar renk geçişi). "Hareketi azalt" açıkken: eğilme, uçma, parıltı, FLIP, sayaç ve arka plan kayması kapanır; tarama sonucu doğrudan gösterilir.

## Taslak test adresleri (ekran görüntüleri için)
`?tarama=0` şovu atla · `?tarama=an` şovu ortada dondur · `?vitrin=1` bir kapağı eğik göster · `?p=ucretsiz,uyumlu` pusula seçimi · `?palet=resident` paleti açık başlat.

---

# v3 — "Yama Kataloğu" (16 Ara 2026, ÖZGÜNLÜK YÖNÜ)

## Neden v3?
Rakip analizi (Apex, Heroic 3.0, GOG Galaxy redesign, OF Launcher, Makine Launcher): hepsi aynı kalıpta — koyu tema + neon vurgu + kapak ızgarası. "Launcher/mağaza" klişesinden çıkmanın tek yolu farklı bir metafor. v2'nin dinamik teması ve pusula fikirleri değerli ama görünüm yine "diğer launcher'lar" gibi duruyor.

## Metafor: program bir mağaza değil, ÇEVİRİ KÜTÜPHANESİ
Her yama = kütüphane katalog fişi (tipografik satır, sol kenarda delik çizgisi). Programın kimliği "rehber/katalog" — adını zaten bu taşıyor. Rakiplerde hiçbirinde olmayan, yalnızca çeviri rehberine özgü iki imza hareket:

1. **EN→TR çeviri flipi:** Her fişte oyunun bir repliği var; üzerine gelince kart 3B döner ve İngilizce cümle Türkçe'ye dönüşür. Değer anında, somut gösterilir — "bu yama ne işe yarıyor" sorusunun cevabı arayüzün kendisi.
2. **KURULDU mührü:** Kurulum bitince fişin üzerine çift çizgili, hafif eğik kırmızı mühür basılır (kağıt evrak estetiği). Rakiplerde "✓ bitti" ikonu var; mühür yok.

## Palet: sıcak mürekkep
Soğuk mavi-gri "dark dashboard" yerine sıcak kağıt tonları: zemin `#171412`, fiş `#201C19`, krem metin `#EDE4D3`, ikincil `#A99E8C`. Lale kırmızısı sıcaklaştırıldı: `#E84A3F` (v1'in `#FF4757`'si yerine). Yeşil `#5FBF8A`, sarı `#D9B44A`. Üstte %5 opaklıkta kağıt dokusu (radial-gradient nokta deseni).

## Tipografi
Başlıklar ve oyun adları serif: Georgia/'Times New Roman' (çevrimdışı güvenli; ileride Fraunces gömülebilir). Gövde/arayüz: Segoe UI/system. Logo italik serif + kırmızı "Rehberi". v1'in Sora+Inter kuralı v3'te DEĞİŞTİ — katalog kimliği serif ister.

## Düzen
- Izgara YOK; dikey fiş listesi (defter). Satır düzeni: sıra no · oyun adı+platform · çeviri flipi · rozetler (ücretsiz/ücretli, elle/makine/karışık) · Kur düğmesi.
- Fiş alt şeridi kesikli çizgiyle ayrılır: ekip · güncelleme tarihi · "Detay için tıkla".
- Üstte tek satırlık istatistik başlığı ("246 yama" vb.) — Apex'in dev sayı showcaseleri değil, gazete manşeti sade.

## Kapsam kararı (uygulamaya dökerken)
- v3 yalnızca ANA LİSTE görünümüdür; detay sayfası v2'nin pusula/uyumluluk zaman çizgisi fikirlerini korur (çelişmiyor).
- Dinamik tema (oyun kapağından renk üretme) v3'te YOKTUR — palet sabittir. İleride istenirse fiş arka planına çok hafif (%5) kapak tonu karıştırılabilir.
- Yan menu kalkar; üst nav + tek liste. "Oyunlarım/Kurulu Yamalar" nav sekmeleri olur.

## Canlı örnek
`tasarim/taslak-v3.html` (tarayıcıda aç). Ekran görüntüsü: scratchpad `v3-katalog.png`. Hover: fiş → çeviri döner; Kur'a bas → mühür basılır.

## Uygulama planı (onaydan sonra)
1. `stil.css` yeniden yazım: sıcak palet + serif başlık değişkenleri.
2. AnaSayfa → fiş listesi bileşeni (`FisListe`, `FisSatir`); çeviri flipi saf CSS (rotateX, preserve-3d).
3. Kurulum akışının sonuna mühür animasyonu (mevcut `Kurulum.tsx` state'i kullanılır).
4. YanMenu kaldırılır → DurumCubugu üst nav'a dönüşür.
5. "Hareketi azalt" açıkken: flip anında metin değiştirir, mühür animasyonsuz belirir.
