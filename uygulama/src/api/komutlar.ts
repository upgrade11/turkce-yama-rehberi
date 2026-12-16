// invoke() çağrılarının TEK yeri. Bileşenler doğrudan invoke çağırmaz.
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { KaldirmaSonucu, KatalogDurumu, KatalogOzet, KurulumIlerleme, OyunlarimSonucu, ProgramSurumu, YukluOyun } from "./tipler";
import { ornekIptal, ornekKaldir, ornekKur, ornekSonuc } from "./ornek_veri";

/** Rust yerine sahte veri: `VITE_SAHTE_VERI=1 npm run dev`. Normal derlemede kapalı. */
export const SAHTE_VERI = import.meta.env?.VITE_SAHTE_VERI === "1";

export async function oyunlarim(guncelle: boolean): Promise<OyunlarimSonucu> {
  if (SAHTE_VERI) return structuredClone(ornekSonuc);
  return invoke("oyunlarim", { guncelle });
}
/** Öneri formunun açılışta kullandığı hafif katalog özeti; ağa gitmez. */
export async function katalog_ozet(): Promise<KatalogOzet> {
  if (SAHTE_VERI) return ornekOzet;
  return invoke("katalog_ozet");
}

const ornekOzet: KatalogOzet = {
  oyunlar: [{ id: "ornek-oyun", ad: "Örnek Oyun" }],
  yamalar: [
    { id: "ornek-yama", oyun_id: "ornek-oyun", ekip_id: "ornek-ekip", ucret: "ucretsiz", yontem: "makine", link: "https://example.com", fiyat_notu: null, yama_surumu: "1.0" },
  ],
  ekipler: [{ id: "ornek-ekip", ad: "Örnek Ekip" }],
};

export function katalogu_yenile(): Promise<KatalogDurumu> {
  return invoke("katalogu_yenile");
}
export function elle_oyun_ekle(klasor: string): Promise<YukluOyun> {
  return invoke("elle_oyun_ekle", { klasor });
}
export function elle_oyun_sil(kimlik: string): Promise<void> {
  return invoke("elle_oyun_sil", { kimlik });
}
// Kurma: arayüz yalnızca kimlik gönderir; adres, yol ve sha256 Rust'taki katalogdan okunur.
let ornekDinleyici: ((i: KurulumIlerleme) => void) | null = null;
export function yama_kur(yama_id: string, oyun_kimlik: string): Promise<void> {
  if (SAHTE_VERI) return ornekKur(yama_id, oyun_kimlik, (i) => ornekDinleyici?.(i));
  return invoke("yama_kur", { yamaId: yama_id, oyunKimlik: oyun_kimlik });
}
export function yama_kaldir(yama_id: string, oyun_kimlik: string): Promise<KaldirmaSonucu> {
  if (SAHTE_VERI) return ornekKaldir(yama_id, oyun_kimlik);
  return invoke("yama_kaldir", { yamaId: yama_id, oyunKimlik: oyun_kimlik });
}
export function kurulum_iptal(): Promise<void> {
  if (SAHTE_VERI) return ornekIptal();
  return invoke("kurulum_iptal");
}
/** Kurulum ilerlemesini dinler; dönen işlev dinlemeyi bırakır. */
export async function ilerleme_dinle(f: (i: KurulumIlerleme) => void): Promise<() => void> {
  if (SAHTE_VERI) {
    ornekDinleyici = f;
    return () => { if (ornekDinleyici === f) ornekDinleyici = null; };
  }
  return listen<KurulumIlerleme>("kurulum_ilerleme", (e) => f(e.payload));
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
