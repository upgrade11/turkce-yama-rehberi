import type { FiltreAyari } from "../mantik/filtre";

interface Props {
  ayar: FiltreAyari;
  degistir: (a: FiltreAyari) => void;
}

export default function Filtreler({ ayar, degistir }: Props) {
  return (
    <div className="filtreler">
      <label>
        <input
          type="checkbox"
          checked={ayar.sadeceUcretsiz}
          onChange={(e) => degistir({ ...ayar, sadeceUcretsiz: e.target.checked })}
        />
        Sadece ücretsiz
      </label>
      <label>
        <input
          type="checkbox"
          checked={ayar.sadeceElle}
          onChange={(e) => degistir({ ...ayar, sadeceElle: e.target.checked })}
        />
        Sadece elle çeviri
      </label>
    </div>
  );
}
