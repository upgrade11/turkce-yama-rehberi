import { describe, expect, it } from "vitest";
import { surumBildirimi } from "../mantik/surum";

describe("surumBildirimi", () => {
  it("yeni sürüm yoksa null", () => {
    expect(surumBildirimi(null)).toBeNull();
  });
  it("yeni sürümde yazı verir", () => {
    expect(surumBildirimi({ surum: "0.2.0", indirme_sayfasi: "https://x.test" })).toBe("Yeni sürüm var: 0.2.0");
  });
});
