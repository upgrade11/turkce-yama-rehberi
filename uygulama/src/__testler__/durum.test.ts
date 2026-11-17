import { describe, expect, it } from "vitest";
import { uyariYazisi } from "../mantik/durum";

describe("uyariYazisi", () => {
  it("katalog adresi yokken 'İnternet yok' demez", () => {
    const y = uyariYazisi("katalog_adresi_yok", "gomulu");
    expect(y).toBe("Çevrimiçi liste henüz ayarlanmadı, programla gelen liste kullanılıyor");
    expect(y).not.toMatch(/İnternet yok/);
  });
  it("internet yokken gerçekte kullanılan listeyi söyler", () => {
    expect(uyariYazisi("internet_yok", "gomulu")).toBe("İnternet yok, programla gelen liste kullanılıyor");
    expect(uyariYazisi("internet_yok", "saklanan")).toBe("İnternet yok, son kaydedilen liste kullanılıyor");
  });
  it("bilinmeyen kod boş kalmaz", () => {
    expect(uyariYazisi("yeni_kod" as never, "gomulu")).not.toBe("");
  });
});
