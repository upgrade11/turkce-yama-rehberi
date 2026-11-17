import type { MagazaDurumu, OyunlarimSonucu } from "../api/tipler";
import { uyariYazisi } from "../mantik/durum";
import { tarihYaz } from "./YamaKarti";

const MAGAZA = { steam: "Steam", epic: "Epic", gog: "GOG", elle: "Elle eklenen" } as const;

function magazaYazisi(m: MagazaDurumu): string | null {
  if (m.durum === "bulundu") return `${MAGAZA[m.magaza]}: ${m.oyun_sayisi} oyun`;
  if (m.durum === "okunamadi") return `${MAGAZA[m.magaza]} listesi okunamadı`;
  return m.magaza === "elle" ? null : `${MAGAZA[m.magaza]} bulunamadı`;
}

interface Props {
  sonuc: OyunlarimSonucu | null;
  yukleniyor: boolean;
  yenile: () => void;
}

export default function DurumCubugu({ sonuc, yukleniyor, yenile }: Props) {
  const kaynak = !sonuc
    ? ""
    : sonuc.katalog_kaynagi === "internet"
      ? "internetten"
      : sonuc.katalog_kaynagi === "saklanan"
        ? "kayıtlı kopya"
        : "programla gelen";
  return (
    <footer className="durum">
      {sonuc && (
        <>
          <span>Katalog: {tarihYaz(sonuc.katalog_tarihi)}, {kaynak}</span>
          {sonuc.uyarilar.map((u) => (
            <span key={u} className="durum-uyari">{uyariYazisi(u, sonuc.katalog_kaynagi)}</span>
          ))}
          {sonuc.magazalar.map((m) => {
            const y = magazaYazisi(m);
            return y ? <span key={m.magaza} className={m.durum === "okunamadi" ? "durum-uyari" : "soluk"}>{y}</span> : null;
          })}
        </>
      )}
      <button className="dugme kucuk" onClick={yenile} disabled={yukleniyor}>
        {yukleniyor ? "Yenileniyor…" : "Yenile"}
      </button>
    </footer>
  );
}
