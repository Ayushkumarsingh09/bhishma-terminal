import { describe, expect, it } from "vitest";

function formatChange(changePct: string): string {
  const n = Number(changePct);
  const sign = n >= 0 ? "+" : "";
  return `${sign}${changePct}`;
}

describe("formatChange", () => {
  it("prefixes positive moves", () => {
    expect(formatChange("1.25")).toBe("+1.25");
  });

  it("keeps negative sign", () => {
    expect(formatChange("-0.40")).toBe("-0.40");
  });
});
