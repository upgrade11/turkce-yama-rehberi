// Metin, tarih ve renk tonu yardımcıları (saf fonksiyonlar).
const AY = ["Oca", "Şub", "Mar", "Nis", "May", "Haz", "Tem", "Ağu", "Eyl", "Eki", "Kas", "Ara"];

function parca(t: string): [number, number, number] | null {
  const [y, a, g] = t.split("-").map(Number);
  return y && a && g ? [y, a, g] : null;
}
/** YYYY-AA-GG → gün numarası (saat dilimi etkisiz). */
export function gunNo(t: string): number | null {
  const p = parca(t);
  return p ? Date.UTC(p[0], p[1] - 1, p[2]) / 864e5 : null;
}
export function bugunNo(b: Date = new Date()): number {
  return Date.UTC(b.getFullYear(), b.getMonth(), b.getDate()) / 864e5;
}
/** Tarih bugünden kaç gün önce; tarih yoksa/bozuksa null. */
export function gunOnce(t: string | null | undefined, bugun: number = bugunNo()): number | null {
  if (!t) return null;
  const n = gunNo(t);
  return n == null ? null : Math.round(bugun - n);
}
export function tarihYaz(t: string | null | undefined): string {
  const p = t ? parca(t) : null;
  return p ? `${p[2]} ${AY[p[1] - 1]} ${p[0]}` : "—";
}
export function onceYaz(g: number | null): string {
  if (g == null) return "tarih yok";
  if (g <= 0) return "bugün";
  if (g < 30) return `${g} gün önce`;
  if (g < 365) return `${Math.round(g / 30)} ay önce`;
  return `${Math.round(g / 365)} yıl önce`;
}
/** Unix saniyesi → YYYY-AA-GG (yerel saat). */
export function unixTarih(sn: number): string {
  const d = new Date(sn * 1000);
  const iki = (n: number) => String(n).padStart(2, "0");
  return `${d.getFullYear()}-${iki(d.getMonth() + 1)}-${iki(d.getDate())}`;
}

/** "10'unda", "5'inde" gibi sayıya gelen Türkçe bulunma eki (yalnızca ek kısmı). */
export function sayiEki(n: number): string {
  const rakam: Record<number, string> = { 1: "inde", 2: "sinde", 3: "ünde", 4: "ünde", 5: "inde", 6: "sında", 7: "sinde", 8: "inde", 9: "unda" };
  const onlar: Record<number, string> = { 0: "ında", 1: "unda", 2: "sinde", 3: "unda", 4: "ında", 5: "sinde", 6: "ında", 7: "inde", 8: "inde", 9: "ında" };
  if (n % 100 === 0 && n >= 100) return "ünde";
  const m = n % 100;
  return m % 10 !== 0 ? rakam[m % 10] : onlar[Math.floor(m / 10)];
}

/** Addan sabit bir ton (0–359); kapak yokken yedek görünüm ve tema için. */
export function renkTonu(s: string): number {
  return [...s].reduce((h, c) => (h * 31 + c.charCodeAt(0)) % 360, 7);
}
export function kisaEkipAdi(ad: string): string {
  return ad.replace(/ (Çeviri|Türkçe Yama|Yama)$/, "");
}
export function bas2(ad: string): string {
  return ad.split(" ").map((w) => w[0]).join("").slice(0, 2).toLocaleUpperCase("tr");
}
