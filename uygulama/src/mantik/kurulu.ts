// "Kurulu yamalar" sayfasının saf kararı: bu bilgisayarda kayıtlı tüm kurulumlar.
import type { KartsizKurulum, KurulumDurumu, OyunEslesmesi, Yontem } from "../api/tipler";
import { kayitli } from "./kurulum";
import { tarihYaz } from "./metin";

export interface KuruluSatir {
  oyun_kimlik: string;
  oyun_adi: string;
  steam_appid: number | null;
  yama_id: string;
  ekip_adi: string; // Yamada adı yok; gösterim için ekip adı kullanılır.
  yontem: Yontem; // Çeviri yöntemi (⚙/✍ rozeti); kartsız kayıtlarda "bilinmiyor".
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
        yontem: k.yama.yontem,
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
      yontem: "bilinmiyor",
      surum: k.yama_surumu,
      tarih: k.tarih,
      durum: k.durum,
    });
  }
  return satirlar.sort((a, b) => a.oyun_adi.localeCompare(b.oyun_adi, "tr"));
}

/** Kurulu yamaların paylaşılabilir düz metni (kopyala/dışa aktarma için). Boş listede boş dizi döner. */
export function disaAktarMetni(satirlar: KuruluSatir[]): string {
  if (satirlar.length === 0) return "";
  const govde = satirlar.map((s, i) => {
    const parcalar = [`${i + 1}. ${s.oyun_adi} — ${s.ekip_adi}`];
    if (s.surum) parcalar.push(`v${String(s.surum).replace(/^v/i, "")}`);
    if (s.tarih) parcalar.push(tarihYaz(s.tarih.slice(0, 10)));
    return parcalar.join(" · ");
  });
  return [`Türkçe Yama Rehberi — Kurulu yamalar (${satirlar.length})`, "", ...govde].join("\n");
}