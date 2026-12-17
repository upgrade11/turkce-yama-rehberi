import { describe, expect, it } from "vitest";
import { ornekEkip, ornekKart, ornekOyun } from "../api/ornek_veri";
import type { KartsizKurulum, OyunEslesmesi } from "../api/tipler";
import { disaAktarMetni, kuruluSatirlar } from "../mantik/kurulu";

const a = ornekEkip("a", "A");
const oyun = (ad: string, kimlik: string, ...kartlar: OyunEslesmesi["kartlar"]): OyunEslesmesi => ({
  oyun: ornekOyun(ad, kimlik), katalog_oyun_id: "o", durum: "yama_var", kartlar,
});

describe("kurulu yamalar listesi", () => {
  it("yalnızca kayıtlı durumu içerir; kurulabilir/kurulamaz girmez", () => {
    const e = oyun("Oyun", "steam:1",
      ornekKart(a, {}, "uyumlu", "kurulu"),
      ornekKart(ornekEkip("b", "B"), {}, "uyumlu", "kurulabilir"));
    const s = kuruluSatirlar([e], []);
    expect(s).toHaveLength(1);
    expect(s[0].durum).toBe("kurulu");
    expect(s[0].ekip_adi).toBe("A");
    expect(s[0].yontem).toBe("elle"); // karttan gelir
  });
  it("oyun adına göre sıralar ve kartsız kurulumu da katar", () => {
    const kartsiz: KartsizKurulum = {
      oyun_kimlik: "steam:9", oyun_adi: "Alfa", yama_id: "y-x", ekip_adi: null, yama_surumu: "2.0",
      tarih: "2026-11-28T10:00:00Z", durum: "kurulu",
    };
    const s = kuruluSatirlar([oyun("Beta", "steam:2", ornekKart(a, {}, "uyumlu", "kurulu"))], [kartsiz]);
    expect(s.map((x) => x.oyun_adi)).toEqual(["Alfa", "Beta"]);
    expect(s[0].ekip_adi).toBe("y-x"); // ekip adı yoksa yama kimliği gösterilir
    expect(s[0].yontem).toBe("bilinmiyor"); // kartsız kayıtta yöntem bilinmez
  });
  it("dışa aktarma metni başlık + numaralı satırlar üretir; boş listede boş döner", () => {
    expect(disaAktarMetni([])).toBe("");
    const s = kuruluSatirlar([oyun("Oyun", "steam:1", ornekKart(a, { yama_surumu: "v1.2" }, "uyumlu", "kurulu"))], []);
    const m = disaAktarMetni(s);
    expect(m.startsWith("Türkçe Yama Rehberi — Kurulu yamalar (1)")).toBe(true);
    expect(m).toContain("1. Oyun — A · v1.2");
  });
});