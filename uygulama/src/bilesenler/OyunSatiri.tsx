import type { OyunEslesmesi } from "../api/tipler";

export function yamaYazisi(e: OyunEslesmesi): string {
  if (e.durum === "resmi_turkce") return "Resmi Türkçe var";
  if (e.kartlar.length === 0) return "Yama yok";
  return `${e.kartlar.length} yama`;
}

interface Props {
  eslesme: OyunEslesmesi;
  secili: boolean;
  sec: () => void;
}

export default function OyunSatiri({ eslesme, secili, sec }: Props) {
  const var_ = eslesme.kartlar.length > 0;
  return (
    <li>
      <button className={`satir${secili ? " secili" : ""}`} onClick={sec} aria-current={secili}>
        <span className="satir-ad">{eslesme.oyun.ad}</span>
        <span className={`sayi${var_ ? " var" : ""}`}>{yamaYazisi(eslesme)}</span>
      </button>
    </li>
  );
}
