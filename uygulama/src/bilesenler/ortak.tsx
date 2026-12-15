import { useState, type CSSProperties } from "react";
import type { Ucret, Yontem } from "../api/tipler";
import { steamGorsel, type GorselDosya } from "../mantik/gorsel";
import { renkTonu } from "../mantik/metin";

const YOLLAR = {
  check: "M20 6 9 17l-5-5",
  ext: "M15 3h6v6M10 14 21 3M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6",
  back: "m15 18-6-6 6-6",
  sag: "m9 18 6-6-6-6",
  warn: "M12 9v4M12 17h.01M10.3 3.9 1.8 18a2 2 0 0 0 1.7 3h17a2 2 0 0 0 1.7-3L13.7 3.9a2 2 0 0 0-3.4 0z",
  compass: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM15.5 8.5l-2 5-5 2 2-5z",
  clock: "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18zM12 7v5l3 2",
  scan: "M21 12a9 9 0 1 1-3-6.7L21 8M21 3v5h-5",
  search: "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM20 20l-3.5-3.5",
  home: "M3 11 12 4l9 7v9a1 1 0 0 1-1 1h-5v-6H9v6H4a1 1 0 0 1-1-1z",
  calm: "M2 12h4l3-8 4 16 3-8h6",
  folder: "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z",
  logo: "M4 7h7M4 12h5M4 17h7M15 6l5 6-5 6",
} as const;
export type IkonAdi = keyof typeof YOLLAR;

export function Ikon({ ad, stil }: { ad: IkonAdi; stil?: CSSProperties }) {
  return (
    <svg viewBox="0 0 24 24" className="i" style={stil} aria-hidden="true">
      <path d={YOLLAR[ad]} />
    </svg>
  );
}
export const Yildiz = () => (
  <svg viewBox="0 0 24 24" style={{ width: 12, height: 12, fill: "currentColor" }} aria-hidden="true">
    <path d="m12 2 3.1 6.3 6.9 1-5 4.9 1.2 6.8L12 17.8 5.8 21l1.2-6.8-5-4.9 6.9-1z" />
  </svg>
);

/** Tek görsel bileşeni: Steam CDN → yedek (addan türetilmiş renkli degrade + ad). Kırık resim asla görünmez. */
export function GorselKutu({ id, ad, appid, dosya }: { id: string; ad: string; appid: number | null; dosya: GorselDosya }) {
  const [durum, setDurum] = useState<"bekle" | "ok" | "yok">("bekle");
  return (
    <>
      <div className="fb" style={{ "--h": renkTonu(id), visibility: durum === "ok" ? "hidden" : "visible" } as CSSProperties}>
        {ad}
      </div>
      {appid != null && durum !== "yok" && (
        <img
          className={`img${durum === "ok" ? " ok" : ""}`}
          loading="lazy"
          alt=""
          src={steamGorsel(appid, dosya)}
          onLoad={() => setDurum("ok")}
          onError={() => setDurum("yok")}
        />
      )}
    </>
  );
}

export function UcretRozeti({ ucret }: { ucret: Ucret }) {
  return ucret === "ucretsiz" ? (
    <span className="badge b-free"><Ikon ad="check" />Ücretsiz</span>
  ) : (
    <span className="badge b-paid">₺ {ucret === "ucretli" ? "Ücretli" : "Erken erişim ücretli"}</span>
  );
}
const YONTEM: Record<Yontem, [string, string]> = {
  elle: ["✍", "Elle çeviri"],
  karisik: ["⇄", "Karışık"],
  makine: ["⚙", "Makine çevirisi"],
  bilinmiyor: ["?", "Bilinmiyor"],
};
export function YontemRozeti({ yontem }: { yontem: Yontem }) {
  const [i, y] = YONTEM[yontem] ?? YONTEM.bilinmiyor;
  return <span className="badge b-n">{i} {y}</span>;
}
