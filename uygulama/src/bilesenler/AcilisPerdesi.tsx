// Açılış perdesi (Faz 4a): "Oyunu başlat" sonrası imza ekran — logomuz + yükleme barı.
// Evrensel prototip: oyun başına dosya değişimi gerektirmez; ~6 sn sonra veya tıklayınca kapanır.
import { useCallback, useEffect, useRef, useState } from "react";
import { Ikon } from "./ortak";

const SURE_MS = 6000; // otomatik kapanma süresi
const SOLUSMA_MS = 320; // kapanış soluklaşması (CSS ile aynı olmalı)

export default function AcilisPerdesi({ oyunAdi, onKapat }: { oyunAdi: string; onKapat: () => void }) {
  const [kapaniyor, setKapaniyor] = useState(false);
  const bitti = useRef(false);

  const kapat = useCallback(() => {
    if (bitti.current) return;
    bitti.current = true;
    setKapaniyor(true);
    window.setTimeout(onKapat, SOLUSMA_MS);
  }, [onKapat]);

  useEffect(() => {
    const t = window.setTimeout(kapat, SURE_MS);
    const f = (e: KeyboardEvent) => { if (e.key === "Escape") kapat(); };
    window.addEventListener("keydown", f);
    return () => { window.clearTimeout(t); window.removeEventListener("keydown", f); };
  }, [kapat]);

  return (
    <div
      className={`acilis${kapaniyor ? " acilis-kapaniyor" : ""}`}
      role="status"
      aria-live="polite"
      onClick={kapat}
    >
      <div className="acilis-kutu">
        <span className="acilis-halka"><Ikon ad="logo" stil={{ strokeWidth: 2.4 }} /></span>
        <strong className="acilis-ad">{oyunAdi}</strong>
        <span className="acilis-yazi">Oyun başlatılıyor…</span>
        <div className="acilis-bar"><i /></div>
        <span className="acilis-ucu">Kapatmak için tıkla veya Esc</span>
      </div>
    </div>
  );
}