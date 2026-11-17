import { describe, expect, it } from "vitest";
import { FILTRESIZ, filtrele, sirala } from "../mantik/filtre";
import { ornekEslesmeler } from "../api/ornek_veri";

describe("filtrele", () => {
  it("boş listede boş döner", () => {
    expect(filtrele([], FILTRESIZ)).toEqual([]);
  });
  it("filtre kapalıyken her şey kalır", () => {
    expect(filtrele(ornekEslesmeler, FILTRESIZ)).toHaveLength(3);
  });
  it("sadece ücretsiz: ücretli kart düşer, yamasız oyun gider", () => {
    const s = filtrele(ornekEslesmeler, { sadeceUcretsiz: true, sadeceElle: false });
    expect(s.map((e) => e.oyun.ad)).toEqual(["Bir Yamalı Oyun", "Çok Yamalı Oyun"]);
    expect(s[1].kartlar).toHaveLength(1);
    expect(s[1].kartlar[0].yama.ucret).toBe("ucretsiz");
  });
  it("sadece elle: makine/karışık düşer", () => {
    const s = filtrele(ornekEslesmeler, { sadeceUcretsiz: false, sadeceElle: true });
    expect(s.map((e) => e.oyun.ad)).toEqual(["Bir Yamalı Oyun"]);
  });
  it("iki filtre birlikte", () => {
    const s = filtrele(ornekEslesmeler, { sadeceUcretsiz: true, sadeceElle: true });
    expect(s).toHaveLength(1);
  });
});

describe("sirala", () => {
  it("çok yamalı önce, yamasız sonda; girdiyi bozmaz", () => {
    const ad = ornekEslesmeler.map((e) => e.oyun.ad);
    const s = sirala(ornekEslesmeler).map((e) => e.oyun.ad);
    expect(s).toEqual(["Çok Yamalı Oyun", "Bir Yamalı Oyun", "Sıfır Yamalı Oyun"]);
    expect(ornekEslesmeler.map((e) => e.oyun.ad)).toEqual(ad);
  });
});
