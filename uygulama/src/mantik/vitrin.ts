// Vitrin sayfasının saf kararları: hero seçimi ve keşfet listesi (Tauri'siz de test edilebilir).
import type { KatalogOzet, Ucret, Yontem } from "../api/tipler";

export interface OneCikanBilgi {
  oyun_id: string;
  ad: string;
  appid: number | null;
  resmi_turkce: boolean;
  yama_sayisi: number;
  ucretsiz: number;
  ilk_link: string | null;
}

/** "Haftanın seçimi": en çok yamalı katalog oyunu. Eşitlikte ada göre (deterministik). */
export function oneCikarSec(ozet: KatalogOzet | null): OneCikanBilgi | null {
  if (!ozet) return null;
  const sayac = new Map<string, number>();
  for (const y of ozet.yamalar) sayac.set(y.oyun_id, (sayac.get(y.oyun_id) ?? 0) + 1);
  let best: OneCikanBilgi | null = null;
  for (const o of ozet.oyunlar) {
    const n = sayac.get(o.id) ?? 0;
    if (n === 0) continue;
    const yamalar = ozet.yamalar.filter((y) => y.oyun_id === o.id);
    const cand: OneCikanBilgi = {
      oyun_id: o.id,
      ad: o.ad,
      appid: o.steam_appid,
      resmi_turkce: o.resmi_turkce,
      yama_sayisi: n,
      ucretsiz: yamalar.filter((y) => y.ucret === "ucretsiz").length,
      ilk_link: yamalar[0]?.link ?? null,
    };
    if (
      !best ||
      cand.yama_sayisi > best.yama_sayisi ||
      (cand.yama_sayisi === best.yama_sayisi && cand.ad.localeCompare(best.ad, "tr") < 0)
    ) best = cand;
  }
  return best;
}

export type KesfetCip = "hepsi" | "resmi" | "ucretsiz" | "elle";

export interface KesfetKayit {
  oyun_id: string;
  ad: string;
  appid: number | null;
  resmi_turkce: boolean;
  yama_sayisi: number;
  ucret: Ucret | null;
  yontem: Yontem | null;
  link: string | null;
  ekip_ad: string | null;
  dublaj: boolean; // oyunun herhangi bir yamasında Türkçe seslendirme var mı
}

/** Keşfet ızgarası: yamalı katalog oyunları. Kurulu olanlar üstteki satırlarda gösterildiği için çıkarılır. */
export function kesfetKayitlari(ozet: KatalogOzet | null, kuruluKatalogIdler: Set<string>, cip: KesfetCip): KesfetKayit[] {
  if (!ozet) return [];
  const ekipAd = new Map(ozet.ekipler.map((e) => [e.id, e.ad]));
  const sonuc: KesfetKayit[] = [];
  for (const o of ozet.oyunlar) {
    if (kuruluKatalogIdler.has(o.id)) continue;
    const yamalar = ozet.yamalar.filter((y) => y.oyun_id === o.id);
    if (!yamalar.length) continue;
    if (cip === "resmi" && !o.resmi_turkce) continue;
    if (cip === "ucretsiz" && yamalar[0].ucret !== "ucretsiz") continue;
    if (cip === "elle" && yamalar[0].yontem !== "elle") continue;
    const ilk = yamalar[0];
    sonuc.push({
      oyun_id: o.id,
      ad: o.ad,
      appid: o.steam_appid,
      resmi_turkce: o.resmi_turkce,
      yama_sayisi: yamalar.length,
      ucret: ilk.ucret,
      yontem: ilk.yontem,
      link: ilk.link,
      ekip_ad: ekipAd.get(ilk.ekip_id) ?? null,
      dublaj: yamalar.some((y) => y.dublaj_var === true),
    });
  }
  return sonuc.sort((a, b) => a.ad.localeCompare(b.ad, "tr"));
}