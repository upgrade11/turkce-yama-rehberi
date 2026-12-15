// "Kurulu yamalar" sayfasının saf kararı: bu bilgisayarda kayıtlı tüm kurulumlar.
import type { KartsizKurulum, KurulumDurumu, OyunEslesmesi } from "../api/tipler";
import { kayitli } from "./kurulum";

export interface KuruluSatir {
  oyun_kimlik: string;
  oyun_adi: string;
  steam_appid: number | null;
  yama_id: string;
  ekip_adi: string; // Yamada adı yok; gösterim için ekip adı kullanılır.
  surum: string | null;
  tarih: string | null; // ISO
  durum: KurulumDurumu;
}

/** Kayıtlı tüm kurulumlar (kartlı + kartsız), oyun adına göre sıralı. */
export function kuruluSatirlar(eslesmeler: OyunEslesmesi[], kartsiz: KartsizKurulum[]): KuruluSatir[] {
  const satirlar: KuruluSatir[] = [];
  for (const e of eslesmeler) {
    for (const k of e.kartlar) {
      if (!kayitli(k.kurulum_durumu)) continue;
      satirlar.push({
        oyun_kimlik: e.oyun.kimlik,
        oyun_adi: e.oyun.ad,
        steam_appid: e.oyun.steam_appid,
        yama_id: k.yama.id,
        ekip_adi: k.ekip.ad,
        surum: k.kurulu_surum ?? k.yama.yama_surumu,
        tarih: k.kurulum_tarihi,
        durum: k.kurulum_durumu,
      });
    }
  }
  for (const k of kartsiz) {
    satirlar.push({
      oyun_kimlik: k.oyun_kimlik,
      oyun_adi: k.oyun_adi,
      steam_appid: null,
      yama_id: k.yama_id,
      ekip_adi: k.ekip_adi ?? k.yama_id,
      surum: k.yama_surumu,
      tarih: k.tarih,
      durum: k.durum,
    });
  }
  return satirlar.sort((a, b) => a.oyun_adi.localeCompare(b.oyun_adi, "tr"));
}