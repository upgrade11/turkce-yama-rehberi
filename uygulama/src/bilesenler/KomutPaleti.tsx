import { Fragment, useEffect, useMemo, useRef, useState } from "react";
import type { OyunEslesmesi } from "../api/tipler";
import { Ikon, GorselKutu, type IkonAdi } from "./ortak";

export interface Komut { t: string; s: string; ikon: IkonAdi; calis: () => void }
const kucuk = (s: string) => s.toLocaleLowerCase("tr");

function Vurgulu({ s, q }: { s: string; q: string }) {
  const i = q ? kucuk(s).indexOf(kucuk(q)) : -1;
  if (i < 0) return <>{s}</>;
  return <>{s.slice(0, i)}<mark>{s.slice(i, i + q.length)}</mark>{s.slice(i + q.length)}</>;
}

interface Props { kapat: () => void; eslesmeler: OyunEslesmesi[]; komutlar: Komut[]; ac: (kimlik: string) => void }

export default function KomutPaleti({ kapat, eslesmeler, komutlar, ac }: Props) {
  const [q, setQ] = useState("");
  const [idx, setIdx] = useState(0);
  const girdi = useRef<HTMLInputElement>(null);
  useEffect(() => { girdi.current?.focus(); }, []);

  const oyunlar = useMemo(
    () => eslesmeler.filter((e) => !q || kucuk(e.oyun.ad).includes(kucuk(q)))
      .sort((a, b) => b.kartlar.length - a.kartlar.length).slice(0, 6),
    [eslesmeler, q],
  );
  const kmt = useMemo(() => komutlar.filter((k) => !q || kucuk(k.t).includes(kucuk(q))), [komutlar, q]);
  const ogeler = useMemo(
    () => [...oyunlar.map((e) => ({ e, k: null as Komut | null })), ...kmt.map((k) => ({ e: null as OyunEslesmesi | null, k }))],
    [oyunlar, kmt],
  );
  const sec = Math.min(idx, Math.max(0, ogeler.length - 1));

  function calistir(i: number) {
    const o = ogeler[i];
    if (!o) return;
    kapat();
    if (o.e) ac(o.e.oyun.kimlik); else o.k!.calis();
  }
  function tus(ev: React.KeyboardEvent) {
    if (ev.key === "ArrowDown") { ev.preventDefault(); setIdx((sec + 1) % Math.max(1, ogeler.length)); }
    else if (ev.key === "ArrowUp") { ev.preventDefault(); setIdx((sec - 1 + ogeler.length) % Math.max(1, ogeler.length)); }
    else if (ev.key === "Enter") { ev.preventDefault(); calistir(sec); }
  }
  useEffect(() => {
    document.querySelector('.pal-it[aria-selected="true"]')?.scrollIntoView({ block: "nearest" });
  }, [sec]);

  return (
    <div className="pal-scrim" onMouseDown={(ev) => { if (ev.target === ev.currentTarget) kapat(); }}>
      <div className="pal" role="dialog" aria-label="Komut paleti">
        <div className="pal-in">
          <Ikon ad="search" stil={{ color: "var(--text-3)" }} />
          <input
            ref={girdi}
            value={q}
            onChange={(ev) => { setQ(ev.target.value); setIdx(0); }}
            onKeyDown={tus}
            placeholder="Oyun ya da komut yaz…"
            autoComplete="off"
            role="combobox"
            aria-expanded="true"
            aria-controls="pal-liste"
          />
          <span className="kbd">Esc</span>
        </div>
        <div className="pal-list" id="pal-liste" role="listbox">
          {ogeler.length === 0 && <div className="pal-grp">Sonuç yok</div>}
          {ogeler.map((o, i) => (
            <Fragment key={o.e ? o.e.oyun.kimlik : o.k!.t}>
              {i === 0 && oyunlar.length > 0 && <div className="pal-grp">Oyunlar</div>}
              {i === oyunlar.length && kmt.length > 0 && <div className="pal-grp">Komutlar</div>}
              <div className="pal-it" role="option" aria-selected={i === sec} onMouseMove={() => setIdx(i)} onClick={() => calistir(i)}>
                {o.e ? (
                  <>
                    <span className="pal-th"><GorselKutu id={o.e.oyun.kimlik} ad={o.e.oyun.ad} appid={o.e.oyun.steam_appid} dosya="header.jpg" /></span>
                    <div>
                      <div className="t"><Vurgulu s={o.e.oyun.ad} q={q} /></div>
                      <div className="s num">{o.e.kartlar.length ? `${o.e.kartlar.length} yama · ${o.e.kartlar.filter((k) => k.yama.ucret === "ucretsiz").length} ücretsiz` : "Yama yok"} · Yüklü</div>
                    </div>
                    <span className="go">Aç ↵</span>
                  </>
                ) : (
                  <>
                    <span className="pal-ic"><Ikon ad={o.k!.ikon} /></span>
                    <div><div className="t"><Vurgulu s={o.k!.t} q={q} /></div><div className="s">{o.k!.s}</div></div>
                    <span className="go">Çalıştır ↵</span>
                  </>
                )}
              </div>
            </Fragment>
          ))}
        </div>
        <div className="pal-foot"><span>↑↓ gez</span><span>Enter aç</span><span>Esc kapat</span></div>
      </div>
    </div>
  );
}
