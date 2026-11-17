import type { OyunEslesmesi } from "../api/tipler";
import OyunSatiri from "./OyunSatiri";

interface Props {
  eslesmeler: OyunEslesmesi[]; // sıralı
  seciliKimlik: string | null;
  sec: (kimlik: string) => void;
  filtreAcik: boolean;
}

export default function OyunListesi({ eslesmeler, seciliKimlik, sec, filtreAcik }: Props) {
  if (eslesmeler.length === 0) {
    return (
      <p className="bos">
        {filtreAcik ? "Bu filtreye uyan yama yok." : "Yüklü oyun bulunamadı. “Klasörden elle ekle” ile ekleyebilirsiniz."}
      </p>
    );
  }
  return (
    <ul className="liste">
      {eslesmeler.map((e) => (
        <OyunSatiri key={e.oyun.kimlik} eslesme={e} secili={e.oyun.kimlik === seciliKimlik} sec={() => sec(e.oyun.kimlik)} />
      ))}
    </ul>
  );
}
