import { describe, expect, it } from "vitest";
import { bildirimBaglantisi } from "../mantik/bildirim";

describe("bildirimBaglantisi", () => {
  it("depo issues adresine önceden doldurulmuş gider", () => {
    const u = bildirimBaglantisi("Stalker 2", ["Hangar Çeviri"]);
    expect(u.startsWith("https://github.com/upgrade11/turkce-yama-rehberi/issues/new?")).toBe(true);
    const p = new URL(u);
    expect(p.searchParams.get("title")).toContain("Stalker 2");
    const govde = p.searchParams.get("body") ?? "";
    expect(govde).toContain("**Oyun:** Stalker 2");
    expect(govde).toContain("Hangar Çeviri");
    expect(govde).toContain("Yama eksik");
  });
  it("ekip listesi boşsa o satır olmaz", () => {
    const govde = new URL(bildirimBaglantisi("Bilinmeyen Oyun", [])).searchParams.get("body") ?? "";
    expect(govde).not.toContain("Listedeki ekipler");
  });
});