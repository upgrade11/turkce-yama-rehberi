import { Ikon } from "./ortak";

export type Sayfa = "kesfet" | "ana" | "kurulu";

interface Props { sayfa: Sayfa; git: (s: Sayfa) => void; }

/** Sol ikon menü: yalnızca gerçek sayfası olan öğeler burada durur. */
export default function YanMenu({ sayfa, git }: Props) {
  return (
    <nav className="rail" aria-label="Sayfa menüsü">
      <button
        className={`rail-btn${sayfa === "kesfet" ? " aktif" : ""}`}
        title="Keşfet" aria-label="Keşfet"
        aria-current={sayfa === "kesfet" ? "page" : undefined}
        onClick={() => git("kesfet")}
      >
        <Ikon ad="search" />
      </button>
      <button
        className={`rail-btn${sayfa === "ana" ? " aktif" : ""}`}
        title="Oyunlarım" aria-label="Oyunlarım"
        aria-current={sayfa === "ana" ? "page" : undefined}
        onClick={() => git("ana")}
      >
        <Ikon ad="home" />
      </button>
      <button
        className={`rail-btn${sayfa === "kurulu" ? " aktif" : ""}`}
        title="Kurulu yamalar" aria-label="Kurulu yamalar"
        aria-current={sayfa === "kurulu" ? "page" : undefined}
        onClick={() => git("kurulu")}
      >
        <Ikon ad="check" />
      </button>
    </nav>
  );
}