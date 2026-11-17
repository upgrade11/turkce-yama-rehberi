// Durum çubuğundaki katalog uyarılarının yazısı (saf fonksiyon).
import type { KatalogKaynagi, UyariKodu } from "../api/tipler";

/** Kullanılan listenin adı: uyarı yazısı, gerçekte hangi kopyanın gösterildiğine göre değişir. */
function kullanilan(kaynak: KatalogKaynagi): string {
  return kaynak === "saklanan" ? "son kaydedilen liste" : "programla gelen liste";
}

export function uyariYazisi(u: UyariKodu, kaynak: KatalogKaynagi): string {
  switch (u) {
    case "katalog_adresi_yok":
      return `Çevrimiçi liste henüz ayarlanmadı, ${kullanilan(kaynak)} kullanılıyor`;
    case "internet_yok":
      return `İnternet yok, ${kullanilan(kaynak)} kullanılıyor`;
    case "indirilen_katalog_bozuk":
      return `Yeni liste alınamadı, ${kullanilan(kaynak)} gösteriliyor`;
    case "saklanan_katalog_bozuk":
      return "Kayıtlı liste bozuktu, programla gelen liste gösteriliyor";
    case "katalog_surumu_yeni":
      return "Liste programın bu sürümünden yeni; programın yeni sürümünü indirin";
    default:
      return "Liste ile ilgili bilinmeyen bir uyarı var";
  }
}
