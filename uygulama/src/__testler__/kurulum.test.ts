import { describe, expect, it } from "vitest";
import { ornekEkip, ornekKart, ornekOyun } from "../api/ornek_veri";
import type { KartsizKurulum, OyunEslesmesi } from "../api/tipler";
import { asamaYazi, baskaKurulu, boyutYaz, eylemler, hedefKlasor, trKurulu } from "../mantik/kurulum";

const a = ornekEkip("a", "A"), b = ornekEkip("b", "B");
const oyun = (...kartlar: OyunEslesmesi["kartlar"]): OyunEslesmesi => (
  { oyun: ornekOyun("O", "steam:1"), katalog_oyun_id: "o", durum: "yama_var", kartlar }
);
const kartsiz: KartsizKurulum = {
  oyun_kimlik: "steam:1", oyun_adi: "O", yama_id: "y-silinen", ekip_adi: null, yama_surumu: null,
  tarih: "2026-11-28T10:00:00Z", durum: "kurulu",
};

describe("kurulum düğmeleri", () => {
  it("kayıt olan her durumda kaldırma yolu vardır (kurulabilir olmasa da)", () => {
    for (const d of ["kurulu", "kurulu_eski", "kurulu_bozulmus", "yarim"] as const) {
      expect(eylemler(d, false).some((e) => e === "kaldir" || e === "temizle" || e === "geri_al"), d).toBe(true);
    }
  });
  it("kurulamaz yamada düğme yok; bozulmuşta izin yoksa yeniden kurma yok", () => {
    expect(eylemler("kurulamaz", false)).toEqual([]);
    expect(eylemler("kurulu_bozulmus", false)).toEqual(["temizle"]);
    expect(eylemler("kurulu_bozulmus", true)).toEqual(["yeniden_kur", "temizle"]);
  });
  it("aynı oyunda başka kurulum (kartlı ya da kartsız) Kur'u engeller", () => {
    const e = oyun(ornekKart(a, {}, "uyumlu", "kurulu"), ornekKart(b, {}, "uyumlu", "kurulabilir"));
    expect(baskaKurulu(e, "y-b", [])).toBe(true);
    expect(baskaKurulu(e, "y-a", [])).toBe(false);
    expect(baskaKurulu(oyun(ornekKart(b)), "y-b", [kartsiz])).toBe(true);
  });
  it("TR kurulu işareti kartsız kurulumu da sayar, yarımı saymaz", () => {
    expect(trKurulu(oyun(), [kartsiz])).toBe(true);
    expect(trKurulu(oyun(ornekKart(a, {}, "uyumlu", "yarim")), [])).toBe(false);
  });
  it("yazılar", () => {
    expect(boyutYaz(48_211_234)).toBe("46 MB");
    expect(boyutYaz(2 * 1024 ** 3)).toBe("2,0 GB");
    expect(asamaYazi({ yama_id: "y", asama: "indiriliyor", yuzde: 42 })).toBe("İndiriliyor %42");
    expect(hedefKlasor("C:\\Oyun\\", "Data/tr")).toBe("C:\\Oyun\\Data\\tr");
  });
});
