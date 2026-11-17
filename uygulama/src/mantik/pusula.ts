// Yama Pusulası ve uyumluluk zaman çizgisi: saf hesaplar.
import type { YamaKarti } from "../api/tipler";
import { bugunNo, gunNo, gunOnce } from "./metin";

export type Olcut = "ucretsiz" | "elle" | "guncel" | "uyumlu";
export const OLCUTLAR: { k: Olcut; ad: string }[] = [
  { k: "ucretsiz", ad: "Ücretsiz" },
  { k: "elle", ad: "Elle çeviri" },
  { k: "guncel", ad: "Güncel" },
  { k: "uyumlu", ad: "Sürüm uyumlu" },
];
export const VARSAYILAN_SECIM: Olcut[] = ["ucretsiz", "guncel"];

export type Uyum = "uyumlu" | "belki" | "eski" | "bilinmiyor";
/** Yama, oyunun son güncellemesine göre: sonra → uyumlu, en çok 60 gün önce → belki, daha eski → eski. */
export function uyum(k: YamaKarti, oyunTarih: string | null): Uyum {
  const t = k.yama.guncelleme_tarihi;
  const y = t ? gunNo(t) : null, o = oyunTarih ? gunNo(oyunTarih) : null;
  if (y == null || o == null) return "bilinmiyor";
  const d = y - o;
  return d >= 0 ? "uyumlu" : d >= -60 ? "belki" : "eski";
}
export const UYUM_YAZI: Record<Uyum, string> = { uyumlu: "Uyumlu", belki: "Belki uyumlu", eski: "Eski", bilinmiyor: "Tarih yok" };

export interface Baglam { oyunTarih: string | null; bugun: number }
export function olcutTutar(o: Olcut, k: YamaKarti, b: Baglam): boolean {
  switch (o) {
    case "ucretsiz": return k.yama.ucret === "ucretsiz";
    case "elle": return k.yama.yontem === "elle";
    case "guncel": { const g = gunOnce(k.yama.guncelleme_tarihi, b.bugun); return g != null && g <= 90; }
    case "uyumlu":
      if (k.surum_uyarisi === "uyumlu") return true;
      if (k.surum_uyarisi === "farkli") return false;
      return uyum(k, b.oyunTarih) === "uyumlu";
  }
}
const say = (k: YamaKarti, liste: Olcut[], b: Baglam) => liste.filter((o) => olcutTutar(o, k, b)).length;

/** Seçili önceliklere uyum sayısı → tüm ölçütlere uyum sayısı → en yeni tarih. */
export function pusulaSirala(kartlar: YamaKarti[], secim: Olcut[], b: Baglam): YamaKarti[] {
  const hepsi = OLCUTLAR.map((o) => o.k);
  return [...kartlar].sort(
    (a, c) =>
      say(c, secim, b) - say(a, secim, b) ||
      say(c, hepsi, b) - say(a, hepsi, b) ||
      (c.yama.guncelleme_tarihi ?? "").localeCompare(a.yama.guncelleme_tarihi ?? ""),
  );
}

export interface ZamanNokta { kart: YamaKarti; gun: number; x: number; serit: number }
export interface ZamanCizgisiVeri {
  ticks: { x: number; ad: string }[];
  noktalar: ZamanNokta[];
  oyunX: number | null;
  tarihsiz: YamaKarti[];
  seritSayisi: number;
}
const TICKLER: [number, string][] = [[0, "Bugün"], [30, "1 ay"], [90, "3 ay"], [180, "6 ay"], [365, "1 yıl"], [730, "2 yıl"], [1095, "3 yıl"]];

/** Logaritmik ölçek: yakın tarihler geniş yer tutar. Oyun tarihi yoksa yalnızca yama tarihleri çizilir. */
export function zamanCizgisiHesapla(kartlar: YamaKarti[], oyunTarih: string | null, bugun: number = bugunNo()): ZamanCizgisiVeri {
  const og = gunOnce(oyunTarih, bugun);
  const gunler = kartlar.map((k) => ({ kart: k, gun: gunOnce(k.yama.guncelleme_tarihi, bugun) }));
  const hepsi = [...(og != null ? [og] : []), ...gunler.map((g) => g.gun).filter((g): g is number => g != null)];
  const max = Math.max(...hepsi, 60) * 1.08;
  const X = (g: number) => (1 - Math.log1p(Math.max(0, g)) / Math.log1p(max)) * 96 + 2;
  const noktalar = gunler
    .filter((g): g is { kart: YamaKarti; gun: number } => g.gun != null)
    .map((g) => ({ ...g, x: X(g.gun), serit: 0 }))
    .sort((a, b) => a.x - b.x);
  const seritler: number[] = [];
  for (const p of noktalar) {
    let s = seritler.findIndex((v) => p.x - v > 13);
    if (s < 0) { s = seritler.length; seritler.push(0); }
    seritler[s] = p.x;
    p.serit = s;
  }
  return {
    ticks: TICKLER.filter((t) => t[0] <= max).map(([g, ad]) => ({ x: X(g), ad })),
    noktalar,
    oyunX: og != null ? X(og) : null,
    tarihsiz: kartlar.filter((k) => !k.yama.guncelleme_tarihi),
    seritSayisi: Math.max(1, seritler.length),
  };
}
