// "Hareketi azalt": Windows ayarı (prefers-reduced-motion) VEYA programın kendi anahtarı.
import { createContext, useCallback, useContext, useEffect, useLayoutEffect, useRef, useState, type ReactNode, type RefObject } from "react";

const ANAHTAR = "hareket_azalt";
const HareketCtx = createContext<{ azalt: boolean; degistir: () => void }>({ azalt: false, degistir: () => {} });
export const useHareket = () => useContext(HareketCtx);

function sistemAzalt(): boolean {
  try { return matchMedia("(prefers-reduced-motion: reduce)").matches; } catch { return false; }
}

export function HareketSaglayici({ children }: { children: ReactNode }) {
  const [sistem, setSistem] = useState(sistemAzalt);
  const [elle, setElle] = useState(() => {
    try { return localStorage.getItem(ANAHTAR) === "1"; } catch { return false; }
  });
  useEffect(() => {
    const mq = matchMedia("(prefers-reduced-motion: reduce)");
    const f = () => setSistem(mq.matches);
    mq.addEventListener("change", f);
    return () => mq.removeEventListener("change", f);
  }, []);
  const azalt = sistem || elle;
  useEffect(() => {
    document.documentElement.classList.toggle("calm", azalt);
  }, [azalt]);
  const degistir = useCallback(() => {
    setElle((v) => {
      try { localStorage.setItem(ANAHTAR, v ? "0" : "1"); } catch { /* önemsiz */ }
      return !v;
    });
  }, []);
  return <HareketCtx.Provider value={{ azalt, degistir }}>{children}</HareketCtx.Provider>;
}

/** FLIP: çocukların (data-flip anahtarlı) konum değişimini transform ile yumuşatır. Yalnızca transform canlandırılır. */
export function useFlip(kap: RefObject<HTMLElement>, sure = 520) {
  const { azalt } = useHareket();
  const onceki = useRef(new Map<string, [number, number]>());
  useLayoutEffect(() => {
    const el = kap.current;
    if (!el) return;
    const yeni = new Map<string, [number, number]>();
    for (const c of Array.from(el.children) as HTMLElement[]) {
      const k = c.dataset.flip;
      if (!k) continue;
      const konum: [number, number] = [c.offsetLeft, c.offsetTop];
      yeni.set(k, konum);
      const a = onceki.current.get(k);
      if (!azalt && a && (a[0] !== konum[0] || a[1] !== konum[1])) {
        c.animate(
          [{ transform: `translate(${a[0] - konum[0]}px,${a[1] - konum[1]}px)` }, { transform: "none" }],
          { duration: sure, easing: "cubic-bezier(.2,.8,.2,1)" },
        );
      }
    }
    onceki.current = yeni;
  });
}
