import { describe, expect, it } from "vitest";
import type { YamaKarti } from "../api/tipler";
import { gunNo, sayiEki, unixTarih } from "../mantik/metin";
import { pusulaSirala, uyum, zamanCizgisiHesapla } from "../mantik/pusula";
import { renklerdenTema } from "../mantik/tema";

const BUGUN = gunNo("2026-11-17")!;
function kart(id: string, o: Partial<YamaKarti["yama"]> = {}, ust: Partial<YamaKarti> = {}): YamaKarti {
  return {
    yama: { id, oyun_id: "o", ekip_id: id, ucret: "ucretli", fiyat_notu: null, yontem: "makine", oyun_surumu: null, steam_build_id: null, yama_surumu: null, link: "https://x.test", guncelleme_tarihi: null, son_kontrol_tarihi: "2026-11-17", uyarilar: null, ...o },
    ekip: { id, ad: id, site: null, discord: null, iletisim: null, izin_durumu: "bilgilendirilmedi", not: null },
    kurulum_durumu: "kurulamaz", kurulu_surum: null, kurulum_tarihi: null, oyun_guncellendi: false, surum_uyarisi: "bilinmiyor", beklenen_build: null, mevcut_build: null, ...ust,
  };
}

describe("uyum", () => {
  it("oyun tarihi yoksa bilinmiyor (örnek tarih uydurulmaz)", () => {
    expect(uyum(kart("a", { guncelleme_tarihi: "2026-10-01" }), null)).toBe("bilinmiyor");
  });
  it("oyun güncellemesinden sonra uyumlu, ≤60 gün önce belki, daha eskiyse eski", () => {
    expect(uyum(kart("a", { guncelleme_tarihi: "2026-05-02" }), "2026-05-01")).toBe("uyumlu");
    expect(uyum(kart("a", { guncelleme_tarihi: "2026-03-15" }), "2026-05-01")).toBe("belki");
    expect(uyum(kart("a", { guncelleme_tarihi: "2025-01-01" }), "2026-05-01")).toBe("eski");
  });
});

describe("pusulaSirala", () => {
  const b = { oyunTarih: null, bugun: BUGUN };
  const a = kart("ucretli-yeni", { guncelleme_tarihi: "2026-11-10" });
  const c = kart("ucretsiz-eski", { ucret: "ucretsiz", guncelleme_tarihi: "2024-01-01" });
  const d = kart("ucretsiz-yeni", { ucret: "ucretsiz", guncelleme_tarihi: "2026-11-01" });
  it("seçili önceliğe en çok uyan öne gelir", () => {
    expect(pusulaSirala([a, c, d], ["ucretsiz", "guncel"], b).map((k) => k.yama.id)).toEqual(["ucretsiz-yeni", "ucretli-yeni", "ucretsiz-eski"]);
  });
  it("öncelik değişince sıra değişir; girdiyi değiştirmez", () => {
    const girdi = [a, c, d];
    const s = pusulaSirala(girdi, ["guncel"], b).map((k) => k.yama.id);
    expect(s[2]).toBe("ucretsiz-eski");
    expect(girdi.map((k) => k.yama.id)).toEqual(["ucretli-yeni", "ucretsiz-eski", "ucretsiz-yeni"]);
  });
  it("Sürüm uyumlu: farklı build uyumsuz sayılır", () => {
    const f = kart("f", {}, { surum_uyarisi: "farkli" });
    const u = kart("u", {}, { surum_uyarisi: "uyumlu" });
    expect(pusulaSirala([f, u], ["uyumlu"], b)[0].yama.id).toBe("u");
  });
});

describe("zamanCizgisiHesapla", () => {
  it("oyun tarihi yoksa oyun çizgisi çıkmaz, yalnızca yama noktaları", () => {
    const v = zamanCizgisiHesapla([kart("a", { guncelleme_tarihi: "2026-11-10" }), kart("b")], null, BUGUN);
    expect(v.oyunX).toBeNull();
    expect(v.noktalar).toHaveLength(1);
    expect(v.tarihsiz.map((k) => k.yama.id)).toEqual(["b"]);
  });
  it("yakın tarih sağda; yakın noktalar farklı şeride dağılır", () => {
    const v = zamanCizgisiHesapla([kart("a", { guncelleme_tarihi: "2026-11-16" }), kart("b", { guncelleme_tarihi: "2026-11-15" }), kart("c", { guncelleme_tarihi: "2025-01-01" })], "2026-06-01", BUGUN);
    expect(v.oyunX).not.toBeNull();
    const x = Object.fromEntries(v.noktalar.map((p) => [p.kart.yama.id, p]));
    expect(x.a.x).toBeGreaterThan(x.c.x);
    expect(x.a.serit).not.toBe(x.b.serit);
  });
});

describe("metin ve tema", () => {
  it("sayiEki", () => {
    expect(sayiEki(10)).toBe("unda");
    expect(sayiEki(5)).toBe("inde");
    expect(sayiEki(2)).toBe("sinde");
    expect(sayiEki(100)).toBe("ünde");
  });
  it("unixTarih biçimi", () => {
    expect(unixTarih(1_700_000_000)).toMatch(/^\d{4}-\d{2}-\d{2}$/);
  });
  it("renklerdenTema: doygunluk ≥ %60, sarı-yeşilde koyu yazı", () => {
    const t = renklerdenTema("#A8D94A", "#2B4A7A");
    expect(t.ink).toBe("#0A0C10");
    expect(Number(/(\d+)%\s+(\d+)%\)$/.exec(t.ac)![1])).toBeGreaterThanOrEqual(60);
    expect(renklerdenTema("#4F8DF5", "#9A7A26").ink).toBe("#fff");
  });
});
