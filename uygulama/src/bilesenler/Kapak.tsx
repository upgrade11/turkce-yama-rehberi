import { useRef, type CSSProperties } from "react";
import type { OyunEslesmesi } from "../api/tipler";
import { useHareket } from "../hooklar/hareket";
import { GorselKutu } from "./ortak";

export function kapakOzet(e: OyunEslesmesi): string {
  if (e.kartlar.length > 0) {
    const ucretsiz = e.kartlar.filter((k) => k.yama.ucret === "ucretsiz").length;
    return `${e.kartlar.length} yama · ${ucretsiz ? `${ucretsiz} ücretsiz` : "hepsi ücretli"}`;
  }
  return e.durum === "resmi_turkce" ? "Resmi Türkçe var" : "Türkçe yama bulunamadı";
}

interface Props {
  e: OyunEslesmesi;
  ac: () => void;
  tema: (e: OyunEslesmesi | null) => void;
  sinif?: string; // fly, lit, out
  stil?: CSSProperties;
  flipAnahtar?: string;
  kurulu?: boolean;
}

/** 3B eğilen kapak: ışık parlaması, kenar ışıması, arkadan çıkan "TR N yama" sekmesi. */
export default function Kapak({ e, ac, tema, sinif = "", stil, flipAnahtar, kurulu = false }: Props) {
  const { azalt } = useHareket();
  const kok = useRef<HTMLButtonElement>(null);
  const c3d = useRef<HTMLDivElement>(null);
  const raf = useRef(0);
  const zaman = useRef<ReturnType<typeof setTimeout>>();
  const yamali = e.kartlar.length > 0;

  function hareket(ev: React.PointerEvent) {
    if (azalt || !kok.current || !c3d.current) return;
    const { clientX, clientY } = ev;
    cancelAnimationFrame(raf.current);
    raf.current = requestAnimationFrame(() => {
      if (!kok.current || !c3d.current) return;
      const r = kok.current.getBoundingClientRect();
      const x = (clientX - r.left) / r.width, y = (clientY - r.top) / r.height;
      kok.current.classList.add("hot");
      c3d.current.style.transform = `rotateX(${(0.5 - y) * 14}deg) rotateY(${(x - 0.5) * 18}deg) scale(1.04)`;
      kok.current.style.setProperty("--mx", `${x * 100}%`);
      kok.current.style.setProperty("--my", `${y * 100}%`);
    });
  }
  function ayril() {
    cancelAnimationFrame(raf.current);
    clearTimeout(zaman.current);
    kok.current?.classList.remove("hot");
    if (c3d.current) c3d.current.style.transform = "";
  }
  return (
    <button
      ref={kok}
      type="button"
      className={`tilt${yamali ? "" : " nopatch"} ${sinif}`}
      style={stil}
      data-flip={flipAnahtar}
      aria-label={`${e.oyun.ad}, ${kapakOzet(e)}${kurulu ? ", TR kurulu" : ""}`}
      onClick={ac}
      onPointerMove={hareket}
      onPointerEnter={() => {
        clearTimeout(zaman.current);
        if (yamali) zaman.current = setTimeout(() => tema(e), 160);
      }}
      onPointerLeave={ayril}
    >
      <div className="c3d" ref={c3d}>
        {yamali && <span className="trtab num">TR <b>{e.kartlar.length}</b> yama</span>}
        <div className="art">
          <GorselKutu id={e.oyun.kimlik} ad={e.oyun.ad} appid={e.oyun.steam_appid} dosya="library_600x900.jpg" />
        </div>
        <div className="glare" />
        <div className="shine" />
        <div className="info">
          <div className="name">{e.oyun.ad}</div>
          <div className="stat num">{kapakOzet(e)}</div>
          {kurulu && <span className="badge b-glass trk"><span className="pip" />TR kurulu</span>}
        </div>
      </div>
    </button>
  );
}
