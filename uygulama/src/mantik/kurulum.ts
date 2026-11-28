// Kurma arayüzünün saf kararları (KURMA_PLANI.md bölüm 5).
import type { KartsizKurulum, KurulumDurumu, KurulumIlerleme, OyunEslesmesi, YamaKarti } from "../api/tipler";

const KURULU: KurulumDurumu[] = ["kurulu", "kurulu_eski", "kurulu_bozulmus", "yarim"];
/** Bu bilgisayarda kaydı var mı (yarım dahil). */
export const kayitli = (d: KurulumDurumu) => KURULU.includes(d);

/** Katalog bu yamayı şu an programdan kurdurabiliyor mu (kurulu olsa da). Asıl denetim Rust'ta. */
export function kurulabilirMi(k: YamaKarti): boolean {
  const i = k.yama.kurulum;
  return k.ekip.izin_durumu === "izin_verdi" && i?.tur === "zip" && !!i.dosya && !!i.hedef;
}

export type Eylem = "kur" | "guncelle" | "yeniden_kur" | "kaldir" | "temizle" | "geri_al";
export const EYLEM_YAZI: Record<Eylem, string> = {
  kur: "Kur", guncelle: "Güncelle", yeniden_kur: "Yeniden kur", kaldir: "Kaldır", temizle: "Kaydı temizle", geri_al: "Geri al",
};
export const kuranEylem = (e: Eylem) => e === "kur" || e === "guncelle" || e === "yeniden_kur";

/** Duruma göre düğmeler; ilki birincildir. Kayıt varsa her durumda bir kaldırma yolu bulunur. */
export function eylemler(durum: KurulumDurumu, kurulabilir: boolean): Eylem[] {
  switch (durum) {
    case "kurulabilir": return ["kur"];
    case "kurulu": return ["kaldir"];
    case "kurulu_eski": return ["guncelle", "kaldir"];
    case "kurulu_bozulmus": return kurulabilir ? ["yeniden_kur", "temizle"] : ["temizle"];
    case "yarim": return ["geri_al"];
    default: return [];
  }
}

/** Bu oyunda `yamaId` dışında kayıtlı bir kurulum var mı (iki yama üst üste kurulmaz). */
export function baskaKurulu(e: OyunEslesmesi, yamaId: string, kartsiz: KartsizKurulum[]): boolean {
  return e.kartlar.some((k) => k.yama.id !== yamaId && kayitli(k.kurulum_durumu))
    || kartsiz.some((k) => k.oyun_kimlik === e.oyun.kimlik && k.yama_id !== yamaId);
}

/** Oyun listesindeki küçük "TR kurulu" işareti (yarım kurulum sayılmaz). */
export function trKurulu(e: OyunEslesmesi, kartsiz: KartsizKurulum[]): boolean {
  const tam = (d: KurulumDurumu) => kayitli(d) && d !== "yarim";
  return e.kartlar.some((k) => tam(k.kurulum_durumu))
    || kartsiz.some((k) => k.oyun_kimlik === e.oyun.kimlik && tam(k.durum));
}

export function boyutYaz(bayt: number): string {
  const mb = bayt / 1_048_576;
  if (mb >= 1024) return `${(mb / 1024).toFixed(1).replace(".", ",")} GB`;
  if (mb >= 1) return `${Math.round(mb)} MB`;
  return `${Math.max(1, Math.round(bayt / 1024))} KB`;
}

export function asamaYazi(i: KurulumIlerleme | null): string {
  switch (i?.asama) {
    case undefined: return "Hazırlanıyor…";
    case "indiriliyor": return `İndiriliyor %${i.yuzde}`;
    case "dogrulaniyor": return "Doğrulanıyor";
    case "yedekleniyor": return "Yedekleniyor";
    case "kopyalaniyor": return "Kopyalanıyor";
    case "bitti": return "Bitti";
  }
}

export function hedefKlasor(klasor: string, alt: string | null | undefined): string {
  return alt ? `${klasor.replace(/[\\/]+$/, "")}\\${alt.replace(/\//g, "\\")}` : klasor;
}

export const surumYaz = (s: string | null) => (s ? `v${s.replace(/^v/i, "")}` : "");
