import { describe, expect, it } from "vitest";
import type { KatalogOzet } from "../api/tipler";
import { kesfetKayitlari, oneCikarSec } from "../mantik/vitrin";

const ozet = (o: KatalogOzet["oyunlar"], y: KatalogOzet["yamalar"]): KatalogOzet => ({ oyunlar: o, yamalar: y, ekipler: [] });
const oyun = (id: string, ad: string, appid: number | null = 1, resmi = false) => ({ id, ad, steam_appid: appid, resmi_turkce: resmi });
const yama = (oyun_id: string, ucret: "ucretsiz" | "ucretli" | "erken_erisim_ucretli" = "ucretsiz", yontem: "elle" | "makine" = "elle") => ({
  id: `y-${oyun_id}`, oyun_id, ekip_id: "e1", ucret, yontem, link: `https://ornek/${oyun_id}`, fiyat_notu: null, yama_surumu: null,
});

describe("vitrin — haftanın seçimi", () => {
  it("en çok yamalı oyunu seçer", () => {
    const o = ozet(
      [oyun("a", "Az Yama"), oyun("b", "Çok Yama")],
      [yama("a"), yama("b"), yama("b"), yama("b")],
    );
    expect(oneCikarSec(o)?.ad).toBe("Çok Yama");
  });
  it("eşitlikte ada göre deterministik seçer", () => {
    const o = ozet([oyun("z", "Zeta"), oyun("a", "Alfa")], [yama("z"), yama("a")]);
    expect(oneCikarSec(o)?.ad).toBe("Alfa");
  });
  it("yamalı oyun yoksa null döner; özet yoksa da null", () => {
    expect(oneCikarSec(ozet([oyun("a", "A")], []))).toBeNull();
    expect(oneCikarSec(null)).toBeNull();
  });
});

describe("vitrin — keşfet listesi", () => {
  const o = ozet(
    [oyun("a", "Alfa", 1, true), oyun("b", "Beta", 2), oyun("c", "Gamma", 3)],
    [yama("a"), yama("b", "ucretli", "makine"), yama("c")],
  );
  it("kurulu oyunları hariç tutar ve ada göre sıralar", () => {
    const l = kesfetKayitlari(o, new Set(["a"]), "hepsi");
    expect(l.map((x) => x.ad)).toEqual(["Beta", "Gamma"]);
  });
  it("çip filtreleri doğru süzer", () => {
    expect(kesfetKayitlari(o, new Set(), "resmi").map((x) => x.ad)).toEqual(["Alfa"]);
    expect(kesfetKayitlari(o, new Set(), "ucretsiz").map((x) => x.ad)).toEqual(["Alfa", "Gamma"]);
    expect(kesfetKayitlari(o, new Set(), "elle").map((x) => x.ad)).toEqual(["Alfa", "Gamma"]);
  });
  it("özet yoksa boş liste döner", () => {
    expect(kesfetKayitlari(null, new Set(), "hepsi")).toEqual([]);
  });
});