// Dinamik tema: kapaktan renk çıkarma + CSS değişkenlerine yazma.
import { renkTonu } from "./metin";
import { steamGorsel } from "./gorsel";

export interface Tema { ac: string; g1: string; g2: string; ink: string }
export const VARSAYILAN_TEMA: Tema = { ac: "#FF4757", g1: "#4a1220", g2: "#141d33", ink: "#fff" };

export function hexToHsl(h: string): [number, number, number] {
  const r = parseInt(h.slice(1, 3), 16) / 255, g = parseInt(h.slice(3, 5), 16) / 255, b = parseInt(h.slice(5, 7), 16) / 255;
  const mx = Math.max(r, g, b), mn = Math.min(r, g, b);
  let H = 0, S = 0;
  const L = (mx + mn) / 2;
  if (mx !== mn) {
    const d = mx - mn;
    S = L > 0.5 ? d / (2 - mx - mn) : d / (mx + mn);
    H = mx === r ? (g - b) / d + (g < b ? 6 : 0) : mx === g ? (b - r) / d + 2 : (r - g) / d + 4;
    H *= 60;
  }
  return [H, S, L];
}
const hsl = (h: number, s: number, l: number) => `hsl(${h.toFixed(0)} ${(s * 100).toFixed(0)}% ${(l * 100).toFixed(0)}%)`;

/** Okunabilirlik: vurgu açıklığı %60–66, doygunluk ≥ %60; sarı/yeşilde koyu yazı. */
export function renklerdenTema(a: string, b: string): Tema {
  const [h, s] = hexToHsl(a), [h2, s2] = hexToHsl(b);
  const sariYesil = h > 40 && h < 190;
  return {
    ac: hsl(h, Math.max(s, 0.6), sariYesil ? 0.6 : 0.66),
    g1: hsl(h, Math.min(Math.max(s, 0.5), 0.8), 0.22),
    g2: hsl(h2, Math.min(Math.max(s2, 0.4), 0.7), 0.16),
    ink: sariYesil ? "#0A0C10" : "#fff",
  };
}
export function adanTema(id: string): Tema {
  const h = renkTonu(id);
  return { ac: hsl(h, 0.7, 0.64), g1: hsl(h, 0.55, 0.2), g2: hsl((h + 40) % 360, 0.45, 0.14), ink: "#fff" };
}

/** header.jpg'den baskın iki canlı rengi çıkarır; CORS/çevrimdışı olursa null. */
export function kapaktanRenk(appid: number): Promise<[string, string] | null> {
  return new Promise((res) => {
    const im = new Image();
    im.crossOrigin = "anonymous";
    const zaman = setTimeout(() => res(null), 2500);
    im.onload = () => {
      clearTimeout(zaman);
      try {
        const c = document.createElement("canvas");
        c.width = c.height = 36;
        const x = c.getContext("2d")!;
        x.drawImage(im, 0, 0, 36, 36);
        const d = x.getImageData(0, 0, 36, 36).data;
        const kova = Array.from({ length: 12 }, () => ({ w: 0, r: 0, g: 0, b: 0 }));
        for (let i = 0; i < d.length; i += 4) {
          const hx = "#" + [d[i], d[i + 1], d[i + 2]].map((v) => v.toString(16).padStart(2, "0")).join("");
          const [h, s, l] = hexToHsl(hx);
          if (l < 0.12 || l > 0.92 || s < 0.18) continue;
          const k = kova[Math.floor(h / 30) % 12], w = s * (1 - Math.abs(l - 0.5));
          k.w += w; k.r += d[i] * w; k.g += d[i + 1] * w; k.b += d[i + 2] * w;
        }
        const ust = kova.map((k, i) => ({ ...k, i })).filter((k) => k.w > 0).sort((a, b) => b.w - a.w);
        if (!ust.length) return res(null);
        const hex = (k: (typeof ust)[0]) => "#" + [k.r, k.g, k.b].map((v) => Math.round(v / k.w).toString(16).padStart(2, "0")).join("");
        const ikinci = ust.find((k) => Math.abs(k.i - ust[0].i) >= 2) ?? ust[1] ?? ust[0];
        res([hex(ust[0]), hex(ikinci)]);
      } catch {
        res(null);
      }
    };
    im.onerror = () => { clearTimeout(zaman); res(null); };
    im.src = steamGorsel(appid, "header.jpg");
  });
}

const onbellek = new Map<string, Tema>();
/** Oyun için tema (önbellekli). appid yoksa ya da kapak okunamazsa addan türetilir. */
export async function oyunTemasi(id: string, appid: number | null): Promise<Tema> {
  const var_ = onbellek.get(id);
  if (var_) return var_;
  const c = appid ? await kapaktanRenk(appid) : null;
  const t = c ? renklerdenTema(c[0], c[1]) : adanTema(id);
  onbellek.set(id, t);
  return t;
}
export function temaUygula(t: Tema, kok: HTMLElement = document.documentElement) {
  kok.style.setProperty("--ac", t.ac);
  kok.style.setProperty("--g1", t.g1);
  kok.style.setProperty("--g2", t.g2);
  kok.style.setProperty("--ac-ink", t.ink);
}
