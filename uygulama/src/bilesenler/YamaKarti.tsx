import type { Ucret, Yontem, YamaKarti as Kart } from "../api/tipler";

const UCRET: Record<Ucret, [string, string]> = {
  ucretsiz: ["Ücretsiz", "yesil"],
  ucretli: ["Ücretli", "kirmizi"],
  erken_erisim_ucretli: ["Erken erişim ücretli", "sari"],
};
const YONTEM: Record<Yontem, string> = { makine: "Makine çeviri", elle: "Elle çeviri", karisik: "Karışık", bilinmiyor: "Yöntem bilinmiyor" };

export function tarihYaz(t: string): string {
  const [y, a, g] = t.split("-").map(Number);
  if (!y || !a || !g) return t;
  const aylar = ["Ocak", "Şubat", "Mart", "Nisan", "Mayıs", "Haziran", "Temmuz", "Ağustos", "Eylül", "Ekim", "Kasım", "Aralık"];
  return `${g} ${aylar[a - 1] ?? ""} ${y}`;
}

interface Props {
  kart: Kart;
  linkAc: (url: string) => void;
}

export default function YamaKarti({ kart, linkAc }: Props) {
  const { yama, ekip } = kart;
  const [ucretYazi, ucretRenk] = UCRET[yama.ucret];
  return (
    <article className="kart">
      <h3>{ekip.ad}</h3>
      <div className="rozetler">
        <span className={`rozet ${ucretRenk}`}>
          {ucretYazi}
        </span>
        <span className="rozet gri">{YONTEM[yama.yontem] ?? "Bilinmiyor"}</span>
      </div>

      {yama.fiyat_notu && <p className="fiyat">{yama.fiyat_notu}</p>}

      {kart.surum_uyarisi === "farkli" && (
        <p className="uyari" role="alert">
          ⚠ Bu yama oyunun başka bir sürümüyle test edildi, sizdeki sürüm farklı. Yama çalışmayabilir.
        </p>
      )}

      <dl>
        <dt>Uyumlu sürüm</dt>
        <dd>{yama.oyun_surumu ?? "Belirtilmemiş"}</dd>
        <dt>Güncelleme</dt>
        <dd>{yama.guncelleme_tarihi ? tarihYaz(yama.guncelleme_tarihi) : "Belirtilmemiş"}</dd>
        <dt>Son kontrol</dt>
        <dd>{tarihYaz(yama.son_kontrol_tarihi)}</dd>
      </dl>

      {yama.uyarilar && yama.uyarilar.length > 0 && (
        <ul className="notlar">
          {yama.uyarilar.map((u, i) => (
            <li key={i}>{u}</li>
          ))}
        </ul>
      )}

      <button className="dugme birincil" onClick={() => linkAc(yama.link)}>
        Ekibin sayfasına git
      </button>
    </article>
  );
}
