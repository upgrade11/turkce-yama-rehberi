// Saf filtre ve sıralama fonksiyonları.
import type { OyunEslesmesi, YamaKarti } from "../api/tipler";

export interface FiltreAyari {
  sadeceUcretsiz: boolean;
  sadeceElle: boolean;
}

export const FILTRESIZ: FiltreAyari = { sadeceUcretsiz: false, sadeceElle: false };

export function filtreAcik(a: FiltreAyari): boolean {
  return a.sadeceUcretsiz || a.sadeceElle;
}

export function kartGecer(k: YamaKarti, a: FiltreAyari): boolean {
  if (a.sadeceUcretsiz && k.yama.ucret !== "ucretsiz") return false;
  if (a.sadeceElle && k.yama.yontem !== "elle") return false;
  return true;
}

/** Filtre açıkken: yalnızca filtreye uyan kartı olan oyunlar kalır, kartlar da süzülür.
 *  Filtre kapalıyken liste olduğu gibi döner. */
export function filtrele(eslesmeler: OyunEslesmesi[], ayar: FiltreAyari): OyunEslesmesi[] {
  if (!filtreAcik(ayar)) return eslesmeler;
  return eslesmeler
    .filter((e) => e.durum === "yama_var")
    .map((e) => ({ ...e, kartlar: e.kartlar.filter((k) => kartGecer(k, ayar)) }))
    .filter((e) => e.kartlar.length > 0);
}

function oncelik(e: OyunEslesmesi): number {
  if (e.durum === "yama_var" && e.kartlar.length > 0) return 0;
  if (e.durum === "yama_yok" || e.durum === "katalogda_yok") return 1;
  return 2; // resmi Türkçe
}

/** Yaması olanlar üstte (çok yamalı önce), sonra ada göre. Girdiyi değiştirmez. */
export function sirala(eslesmeler: OyunEslesmesi[]): OyunEslesmesi[] {
  return [...eslesmeler].sort((a, b) => {
    const fark = oncelik(a) - oncelik(b);
    if (fark !== 0) return fark;
    const kart = b.kartlar.length - a.kartlar.length;
    if (kart !== 0) return kart;
    return a.oyun.ad.localeCompare(b.oyun.ad, "tr");
  });
}
