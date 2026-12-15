import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import type { KartsizKurulum, OyunEslesmesi } from "../api/tipler";
import { useFlip, useHareket } from "../hooklar/hareket";
import { kayitli, trKurulu } from "../mantik/kurulum";
import Kapak from "./Kapak";
import Vitrin from "./Vitrin";
import { GorselKutu, Ikon } from "./ortak";

type Faz = "tarama" | "cikis" | "bitti";
let tuketilen = 0; // gösterilmiş tarama şovu numarası (ekran değişse de şov yeniden başlamaz)
const yamaliMi = (e: OyunEslesmesi) => e.kartlar.length > 0;

/** Sayı değişince yumuşakça sayar (hareket azaltılmışsa doğrudan yazar). */
function Sayac({ deger }: { deger: number }) {
  const { azalt } = useHareket();
  const [g, setG] = useState(deger);
  const bas = useRef(deger);
  useEffect(() => {
    if (azalt) { setG(deger); bas.current = deger; return; }
    const from = bas.current;
    let t0: number | null = null, raf = 0;
    const adim = (t: number) => {
      if (t0 == null) t0 = t;
      const k = Math.min(1, (t - t0) / 380);
      const v = Math.round(from + (deger - from) * (1 - Math.pow(1 - k, 3)));
      setG(v); bas.current = v;
      if (k < 1) raf = requestAnimationFrame(adim);
    };
    raf = requestAnimationFrame(adim);
    return () => cancelAnimationFrame(raf);
  }, [deger, azalt]);
  return <b className="num">{g}</b>;
}

/** Sıra: yamalı ve yamasız oyunlar karışık bulunur. */
function karistir(l: OyunEslesmesi[]): OyunEslesmesi[] {
  const y = l.filter(yamaliMi), z = l.filter((e) => !yamaliMi(e)), s: OyunEslesmesi[] = [];
  for (let i = 0; i < Math.max(y.length, z.length); i++) { if (y[i]) s.push(y[i]); if (z[i]) s.push(z[i]); }
  return s;
}

interface Props {
  eslesmeler: OyunEslesmesi[]; // süzülmemiş
  kartsiz: KartsizKurulum[];
  liste: OyunEslesmesi[]; // süzülmüş + sıralı
  filtreAcik: boolean;
  filtre: ReactNode;
  sov: number;
  hazir: boolean;
  ac: (kimlik: string) => void;
  tema: (e: OyunEslesmesi | null) => void;
}

export default function AnaSayfa({ kartsiz, eslesmeler, liste, filtreAcik, filtre, sov, hazir, ac, tema }: Props) {
  const { azalt } = useHareket();
  const [faz, setFaz] = useState<Faz>("bitti");
  const [n, setN] = useState(0);
  const [yamasizAcik, setYamasizAcik] = useState(false);
  const sira = useRef<OyunEslesmesi[]>([]);
  const duvar = useRef<HTMLDivElement>(null);
  const yamasizDuvar = useRef<HTMLDivElement>(null);
  useFlip(duvar);
  useFlip(yamasizDuvar);

  // Şovu başlat: oturumda bir kez ve "Tara" basınca
  useEffect(() => {
    if (sov <= tuketilen || !hazir) return;
    tuketilen = sov;
    try { sessionStorage.setItem("tarandi", "1"); } catch { /* önemsiz */ }
    if (azalt || eslesmeler.length === 0) return;
    sira.current = karistir(eslesmeler);
    setN(0);
    setYamasizAcik(false);
    setFaz("tarama");
  }, [sov, hazir, azalt, eslesmeler]);

  useEffect(() => {
    if (azalt && faz !== "bitti") setFaz("bitti");
  }, [azalt, faz]);

  useEffect(() => {
    if (faz !== "tarama") return;
    const toplam = sira.current.length;
    const bekle = n < toplam ? (n === 0 ? 250 : Math.max(40, Math.min(260, 6000 / toplam))) : 900;
    const t = setTimeout(() => (n < toplam ? setN(n + 1) : setFaz("cikis")), bekle);
    return () => clearTimeout(t);
  }, [faz, n]);
  useEffect(() => {
    if (faz !== "cikis") return;
    const t = setTimeout(() => setFaz("bitti"), 360);
    return () => clearTimeout(t);
  }, [faz]);

  const bulunan = faz === "tarama" ? sira.current.slice(0, n) : eslesmeler;
  const toplamGoster = faz === "tarama" ? n : eslesmeler.length;
  const yamaliGoster = bulunan.filter(yamaliMi).length;
  const yamasizlar = useMemo(() => eslesmeler.filter((e) => !yamaliMi(e)), [eslesmeler]);
  const final = useMemo(() => liste.filter(yamaliMi), [liste]);
  const yamaliToplam = useMemo(() => eslesmeler.filter(yamaliMi).length, [eslesmeler]);
  const kuruluToplam = useMemo(
    () => eslesmeler.reduce((a, e) => a + e.kartlar.filter((k) => kayitli(k.kurulum_durumu) && k.kurulum_durumu !== "yarim").length, 0) + kartsiz.length,
    [eslesmeler, kartsiz]
  );

  let duvarOyunlari: { e: OyunEslesmesi; sinif: string }[];
  if (faz === "tarama") duvarOyunlari = bulunan.map((e) => ({ e, sinif: yamaliMi(e) ? "fly lit" : "fly" }));
  else if (faz === "cikis") duvarOyunlari = sira.current.map((e) => ({ e, sinif: yamaliMi(e) ? "" : "out" }));
  else duvarOyunlari = final.map((e) => ({ e, sinif: "" }));

  const taraniyor = faz !== "bitti";
  return (
    <div className="view">
      <Vitrin eslesmeler={eslesmeler} kartsiz={kartsiz} ac={ac} />
      <section className="head">
        <div>
          <div className="h-eyebrow">
            {faz === "tarama" && <span className="pulse" />}
            {faz === "tarama" ? "Taranıyor" : "Kütüphanen"}
          </div>
          <h1 className="h-title">Oyunlarım</h1>
          <div className="stats num" aria-live="polite">
            <div className="skart"><span className="s-ikon"><Ikon ad="compass" /></span><div><Sayac deger={toplamGoster} /><span>Tespit edilen oyun</span></div></div>
            <div className="skart"><span className="s-ikon"><Ikon ad="check" /></span><div><Sayac deger={faz === "bitti" ? yamaliToplam : yamaliGoster} /><span>Türkçe yamalı oyun</span></div></div>
            <div className="skart"><span className="s-ikon"><Ikon ad="ext" /></span><div><Sayac deger={kuruluToplam} /><span>Kurulmuş TR yaması</span></div></div>
          </div>
          {faz === "tarama" && (
            <>
              <div className="progress"><i style={{ ["--p" as string]: sira.current.length ? n / sira.current.length : 0 }} /></div>
              <div className="scan-src"><span className="badge b-n">Steam</span><span className="badge b-n">Epic Games</span><span className="badge b-n">GOG</span></div>
            </>
          )}
        </div>
        <div className="legend"><span style={{ ["--c" as string]: "var(--ac)" }}><i />Arkadaki sekme: Türkçe yama sayısı</span></div>
      </section>

      {filtre}

      {hazir && eslesmeler.length === 0 && (
        <p className="empty">Yüklü oyun bulunamadı. Üstteki “Klasörden ekle” ile oyun ekleyebilirsiniz.</p>
      )}
      {hazir && eslesmeler.length > 0 && final.length === 0 && filtreAcik && !taraniyor && (
        <p className="empty">Bu filtreye uyan yama yok.</p>
      )}

      <div className="wall" ref={duvar} onPointerLeave={() => tema(null)}>
        {duvarOyunlari.map(({ e, sinif }, i) => (
          <Kapak
            key={e.oyun.kimlik}
            e={e}
            sinif={sinif}
            kurulu={trKurulu(e, kartsiz)}
            flipAnahtar={e.oyun.kimlik}
            stil={faz === "tarama" ? { ["--fx" as string]: `${((i % 3) - 1) * 40}px`, ["--fr" as string]: `${i % 2 ? 7 : -7}deg` } : undefined}
            ac={() => ac(e.oyun.kimlik)}
            tema={tema}
          />
        ))}
      </div>

      {faz === "bitti" && !filtreAcik && yamasizlar.length > 0 && (
        <>
          <div className="hidden-row">
            <div className="minis" aria-hidden="true">
              {yamasizlar.slice(0, 6).map((e) => (
                <span key={e.oyun.kimlik}><GorselKutu id={e.oyun.kimlik} ad={e.oyun.ad} appid={e.oyun.steam_appid} dosya="library_600x900.jpg" /></span>
              ))}
            </div>
            <span><b style={{ color: "var(--text)" }}>{yamasizlar.length} oyunun</b> bilinen bir Türkçe yaması yok{yamasizlar.some((e) => e.durum === "resmi_turkce") ? " (resmi Türkçesi olanlar dahil)" : ""}.</span>
            <div className="spacer" />
            <button className="btn btn-ghost" style={{ height: 34 }} aria-expanded={yamasizAcik} onClick={() => setYamasizAcik((v) => !v)}>
              {yamasizAcik ? "Gizle" : "Göster"}
            </button>
          </div>
          {yamasizAcik && (
            <div className="wall small" ref={yamasizDuvar} style={{ marginTop: 24, padding: "0 40px" }}>
              {yamasizlar.map((e) => (
                <Kapak key={e.oyun.kimlik} e={e} kurulu={trKurulu(e, kartsiz)} flipAnahtar={e.oyun.kimlik} ac={() => ac(e.oyun.kimlik)} tema={tema} />
              ))}
            </div>
          )}
        </>
      )}
    </div>
  );
}
