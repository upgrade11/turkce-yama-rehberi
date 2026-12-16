import { describe, expect, it } from "vitest";
import type { KatalogOzet } from "../api/tipler";
import { oneriBaglantisi, oneriBaslik, oneriGovde, DEPO, type OneriIcerik } from "../mantik/oneri";

const ozet: KatalogOzet = {
  oyunlar: [{ id: "stalker-2", ad: "S.T.A.L.K.E.R. 2", steam_appid: null, resmi_turkce: false }],
  yamalar: [
    {
      id: "hangar-stalker-2", oyun_id: "stalker-2", ekip_id: "hangar",
      ucret: "ucretsiz", yontem: "makine", link: "https://example.com/yama",
      fiyat_notu: null, yama_surumu: "1.2",
    },
  ],
  ekipler: [{ id: "hangar", ad: "Hangar Çeviri" }],
};

function taban(over: Partial<OneriIcerik> = {}): OneriIcerik {
  return { tur: "yama-bilgisi", oyun_id: "stalker-2", yama_id: "hangar-stalker-2", degerler: {}, aciklama: "", ...over };
}

describe("oneriBaglantisi", () => {
  it("depo issues adresine önceden doldurulmuş gider", () => {
    const u = oneriBaglantisi(taban(), ozet);
    expect(u.startsWith(`${DEPO}/issues/new?`)).toBe(true);
    const p = new URL(u);
    expect(p.searchParams.get("title")).toContain("S.T.A.L.K.E.R. 2");
    expect(p.searchParams.get("body")).toContain("Hangar Çeviri");
  });

  it("yama-bilgisi: mevcut → önerilen satırı yalnızca doldurulan alanda çıkar", () => {
    const govde = oneriGovde(taban({ degerler: { ucret: "ucretli" } }), ozet);
    expect(govde).toContain("**Ücret:** Mevcut: `Ücretsiz` → Önerilen: `Ücretli`");
    expect(govde).not.toContain("Yöntem:"); // doldurulmamış alan yok
  });

  it("boş değerler gövdeye girmez", () => {
    const govde = oneriGovde(taban({ degerler: { link: "  ", ucret: "" } }), ozet);
    expect(govde).not.toContain("İndirme sayfası");
    expect(govde).toContain("**Açıklama:**"); // açıklama her zaman var (yer tutucu)
  });

  it("yeni-oyun: oyun seçilmezse ad satırı önerilen değerden gelir", () => {
    const govde = oneriGovde(taban({ tur: "yeni-oyun", oyun_id: null, yama_id: null, degerler: { ad: "Yeni Oyun" } }), ozet);
    expect(govde).toContain("**Oyun:** Yeni Oyun");
  });

  it("başlık tür etiketi ve ekip adını içerir", () => {
    const b = oneriBaslik(taban(), ozet);
    expect(b).toBe("[Öneri · Yama bilgisi yanlış] S.T.A.L.K.E.R. 2 — Hangar Çeviri");
  });

  it("yama-eksik: mevcut değer satırı olmaz, yalnızca önerilen yazılır", () => {
    const govde = oneriGovde(taban({ tur: "yama-eksik", yama_id: null, degerler: { ekip_id: "hangar", ucret: "ucretsiz" } }), ozet);
    expect(govde).toContain("- **Ekip:** `Hangar Çeviri`");
    expect(govde).toContain("- **Ücret:** `Ücretsiz`");
    expect(govde).not.toContain("Mevcut:");
  });

  it("özel karakterler URL kodlamalı taşınır", () => {
    const u = oneriBaglantisi(taban({ degerler: { fiyat_notu: "A & B? c=d" } }), ozet);
    expect(u).not.toContain(" ");
    const p = new URL(u);
    expect(p.searchParams.get("body")).toContain("A & B? c=d");
  });
});