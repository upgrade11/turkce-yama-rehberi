import type { FiltreAyari } from "../mantik/filtre";
import { Ikon } from "./ortak";

interface Props {
  ayar: FiltreAyari;
  degistir: (a: FiltreAyari) => void;
}

export default function Filtreler({ ayar, degistir }: Props) {
  const cip = (acik: boolean, yaz: string, tikla: () => void) => (
    <button className="chip" aria-pressed={acik} onClick={tikla}>
      <span className="ck"><Ikon ad="check" /></span>{yaz}
    </button>
  );
  return (
    <div className="kolon" role="group" aria-label="Filtreler">
      {cip(ayar.sadeceUcretsiz, "Sadece ücretsiz", () => degistir({ ...ayar, sadeceUcretsiz: !ayar.sadeceUcretsiz }))}
      {cip(ayar.sadeceElle, "Sadece elle çeviri", () => degistir({ ...ayar, sadeceElle: !ayar.sadeceElle }))}
    </div>
  );
}
