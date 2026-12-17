import { useMemo, useState } from "react";
import type { KartsizKurulum, OyunEslesmesi } from "../api/tipler";
import { disaAktarMetni, kuruluSatirlar } from "../mantik/kurulu";
import { EYLEM_YAZI, eylemler, surumYaz } from "../mantik/kurulum";
import { tarihYaz } from "../mantik/metin";
import { KartKurulumu, IlerlemeCubugu, type KurulumDenetimi } from "./Kurulum";
import { GorselKutu, YontemRozeti } from "./ortak";

interface Props {
  eslesmeler: OyunEslesmesi[];
  kartsiz: KartsizKurulum[];
  ac: (kimlik: string) => void;
  d: KurulumDenetimi;
  linkAc: (u: string) => void;
}

/** Kurulu yamalar sayfası: bu bilgisayarda kayıtlı tüm Türkçe yamalar, tek listede. */
export default function KuruluYamalar({ eslesmeler, kartsiz, ac, d, linkAc }: Props) {
  const satirlar = useMemo(() => kuruluSatirlar(eslesmeler, kartsiz), [eslesmeler, kartsiz]);
  const [kopyaNotu, setKopyaNotu] = useState<string | null>(null);

  /** Listeyi panoya kopyalar; pano yoksa .txt indirir. */
  async function disaAktar() {
    const metin = disaAktarMetni(satirlar);
    if (!metin) return;
    try {
      await navigator.clipboard.writeText(metin);
      setKopyaNotu("Kopyalandı!");
    } catch {
      const blob = new Blob([metin], { type: "text/plain;charset=utf-8" });
      const url = URL.createObjectURL(blob);
      const a = document.createElement("a");
      a.href = url;
      a.download = "kurulu-yamalar.txt";
      a.click();
      URL.revokeObjectURL(url);
      setKopyaNotu("Dosya indirildi!");
    }
    setTimeout(() => setKopyaNotu(null), 2500);
  }

  return (
    <div className="view">
      <section className="head">
        <div>
          <div className="h-eyebrow">Bu bilgisayarda</div>
          <h1 className="h-title">Kurulu yamalar</h1>
          {satirlar.length > 0 && (
            <p className="kur-not" style={{ marginTop: 12 }}>{satirlar.length} kurulu Türkçe yama var.</p>
          )}
        </div>
        {satirlar.length > 0 && (
          <button className="btn btn-ghost" onClick={() => void disaAktar()} title="Paylaşılabilir düz metin olarak kopyalar; pano kullanılamazsa .txt indirir">
            {kopyaNotu ?? "Listeyi kopyala"}
          </button>
        )}
      </section>

      {satirlar.length === 0 ? (
        <p className="empty">Bu bilgisayarda kurulu Türkçe yama yok. Ana sayfadan bir oyun seçip yama kurabilirsiniz.</p>
      ) : (
        <div className="klist">
          {satirlar.map((s) => {
            const e = eslesmeler.find((x) => x.oyun.kimlik === s.oyun_kimlik) ?? null;
            const kart = e?.kartlar.find((k) => k.yama.id === s.yama_id) ?? null;
            const kartsizKayit = kartsiz.find((k) => k.oyun_kimlik === s.oyun_kimlik && k.yama_id === s.yama_id);
            const benim = d.aktif?.oyun_kimlik === s.oyun_kimlik && d.aktif.yama_id === s.yama_id;
            const [eylem] = eylemler(s.durum, false);
            return (
              <div className="krow" key={`${s.oyun_kimlik}/${s.yama_id}`}>
                <span className="kthumb">
                  <GorselKutu id={s.oyun_kimlik} ad={s.oyun_adi} appid={s.steam_appid} dosya="library_600x900.jpg" />
                </span>
                <div className="kinfo">
                  <button className="link tname" onClick={() => ac(s.oyun_kimlik)}>{s.oyun_adi}</button>
                  <div className="kur-not num" style={{ display: "flex", alignItems: "center", gap: 6, flexWrap: "wrap" }}>
                    <span>{[s.ekip_adi, surumYaz(s.surum), s.tarih ? `${tarihYaz(s.tarih.slice(0, 10))} tarihinde kuruldu` : null]
                      .filter(Boolean).join(" · ")}</span>
                    <YontemRozeti yontem={s.yontem} />
                  </div>
                  {s.durum === "kurulu_eski" && (
                    <span className="badge b-paid" style={{ marginTop: 6 }} title="Bu yamanın yeni bir sürümü var">Güncelleme var</span>
                  )}
                </div>
                {benim && d.aktif ? (
                  <IlerlemeCubugu islem={d.aktif} iptal={d.iptal} />
                ) : kart && e ? (
                  <KartKurulumu k={kart} e={e} engel={null} d={d} linkAc={linkAc} />
                ) : eylem ? (
                  <button
                    className="btn btn-ghost"
                    disabled={!!d.aktif}
                    title={d.aktif ? "Başka bir işlem sürüyor." : undefined}
                    onClick={() => d.iste({
                      eylem, oyun_kimlik: s.oyun_kimlik, oyun_adi: s.oyun_adi, yama_id: s.yama_id,
                      ekip_adi: kartsizKayit?.ekip_adi ?? null,
                    })}
                  >
                    {EYLEM_YAZI[eylem]}
                  </button>
                ) : null}
              </div>
            );
          })}
        </div>
      )}
    </div>
  );
}