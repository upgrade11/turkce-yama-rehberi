// invoke() çağrılarının TEK yeri. Bileşenler doğrudan invoke çağırmaz.
import { invoke } from "@tauri-apps/api/core";
import type { KatalogDurumu, OyunlarimSonucu, ProgramSurumu, YukluOyun } from "./tipler";
import { ornekSonuc } from "./ornek_veri";

/** Tek satır anahtar: true → Rust yerine sahte veri. */
export const SAHTE_VERI = false;

export async function oyunlarim(guncelle: boolean): Promise<OyunlarimSonucu> {
  if (SAHTE_VERI) return ornekSonuc;
  return invoke("oyunlarim", { guncelle });
}
export function katalogu_yenile(): Promise<KatalogDurumu> {
  return invoke("katalogu_yenile");
}
export function elle_oyun_ekle(klasor: string): Promise<YukluOyun> {
  return invoke("elle_oyun_ekle", { klasor });
}
export function elle_oyun_sil(kimlik: string): Promise<void> {
  return invoke("elle_oyun_sil", { kimlik });
}
export function link_ac(url: string): Promise<void> {
  return invoke("link_ac", { url });
}
export function program_surumu(): Promise<ProgramSurumu> {
  return invoke("program_surumu");
}

export interface YeniSurum {
  surum: string;
  indirme_sayfasi: string;
}
/** Adres ayarlı değilse veya internet yoksa null (sessiz). */
export async function yeni_surum_var(): Promise<YeniSurum | null> {
  try {
    return await invoke<YeniSurum | null>("yeni_surum_var");
  } catch {
    return null;
  }
}

/** Steam oyununun yerel son güncelleme zamanı (Unix saniyesi); bilinmiyorsa/hata olursa null. */
export async function steam_son_guncelleme(klasor: string, steam_appid: number): Promise<number | null> {
  if (SAHTE_VERI) return null;
  try {
    return await invoke<number | null>("steam_son_guncelleme", { klasor, steamAppid: steam_appid });
  } catch {
    return null;
  }
}
