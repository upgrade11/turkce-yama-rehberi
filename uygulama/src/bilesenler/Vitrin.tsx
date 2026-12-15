import { useEffect, useMemo, useState } from "react";
import type { KartsizKurulum, OyunEslesmesi } from "../api/tipler";
import { useHareket } from "../hooklar/hareket";
import { trKurulu } from "../mantik/kurulum";
import { GorselKutu, Ikon } from "./ortak";

interface Props {
  eslesmeler: OyunEslesmesi[];
  kartsiz: KartsizKurulum[];
  ac: (kimlik: string) => void;
}

/** Ana sayfa vitrini: en çok yamalı oyunların sinematik şeridi. */
export default function Vitrin({ eslesmeler, kartsiz, ac }: Props) {
  const { azalt } = useHareket();
  const [i, setI] = useState(0);
  const [durdu, setDurdu] = useState(false);

  const oyunlar = useMemo(
    () => eslesmeler.filter((e) => e.kartlar.length > 0).sort((a, b) => b.kartlar.length - a.kartlar.length).slice(0, 5),
    [eslesmeler]
  );
  const n = oyunlar.length;

  useEffect(() => { if (i >= n) setI(0); }, [n, i]);
  useEffect(() => {
    if (azalt || durdu || n < 2) return;
    const t = setInterval(() => setI((v) => (v + 1) % n), 6000);
    return () => clearInterval(t);
  }, [azalt, durdu, n]);

  if (n === 0) return null;
  const e = oyunlar[Math.min(i, n - 1)];
  const ucretsiz = e.kartlar.filter((k) => k.yama.ucret === "ucretsiz").length;

  return (
    <section className="vitrin" aria-roledescription="karusel" aria-label="Öne çıkan oyunlar"
      onPointerEnter={() => setDurdu(true)} onPointerLeave={() => setDurdu(false)}>
      <div className="vit-bg" key={e.oyun.kimlik}>
        <GorselKutu id={e.oyun.kimlik} ad={e.oyun.ad} appid={e.oyun.steam_appid} dosya="library_hero.jpg" />
      </div>
      <div className="vit-in">
        <div className="h-eyebrow">Öne çıkan</div>
        <h2 className="vit-ad">{e.oyun.ad}</h2>
        <div className="dh-meta num">
          <span className="badge b-glass"><b>{e.kartlar.length}</b>&nbsp;Türkçe yama</span>
          {ucretsiz > 0 && <span className="badge b-free"><Ikon ad="check" />{ucretsiz} ücretsiz</span>}
          {trKurulu(e, kartsiz) && <span className="badge b-glass"><span className="pip" />TR kurulu</span>}
        </div>
        <button className="btn btn-ac" onClick={() => ac(e.oyun.kimlik)}>Detaya git<Ikon ad="sag" /></button>
      </div>
      {n > 1 && (
        <>
          <div className="vit-noklar">
            {oyunlar.map((o, j) => (
              <button key={o.oyun.kimlik} className={`vit-nok${j === i ? " aktif" : ""}`} aria-label={o.oyun.ad} onClick={() => setI(j)} />
            ))}
          </div>
          <div className="vit-nav">
            <button className="vit-ok" aria-label="Önceki oyun" onClick={() => setI((v) => (v - 1 + n) % n)}><Ikon ad="back" /></button>
            <button className="vit-ok" aria-label="Sonraki oyun" onClick={() => setI((v) => (v + 1) % n)}><Ikon ad="sag" /></button>
          </div>
        </>
      )}
    </section>
  );
}