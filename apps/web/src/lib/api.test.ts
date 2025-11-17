import { describe, expect, it } from "vitest";
import { normalizeHistoryBars } from "@/lib/api";

describe("normalizeHistoryBars", () => {
  it("reads a bare array of bars", () => {
    const bars = normalizeHistoryBars([
      { date: "2024-01-02", o: 10, h: 11, l: 9.5, c: 10.5 },
      { time: "2024-01-03", open: 10.5, high: 12, low: 10, close: 11.5, volume: 1000 },
    ]);
    expect(bars).toHaveLength(2);
    expect(bars[0]?.time).toBe("2024-01-02");
    expect(bars[1]?.close).toBe(11.5);
    expect(bars[1]?.volume).toBe(1000);
  });

  it("unwraps bars and data keys", () => {
    const bars = normalizeHistoryBars({
      bars: [{ time: "2024-02-01", open: 1, high: 2, low: 0.5, close: 1.5 }],
    });
    expect(bars).toHaveLength(1);
    expect(bars[0]?.open).toBe(1);
  });

  it("returns empty for unknown shapes", () => {
    expect(normalizeHistoryBars(null)).toEqual([]);
    expect(normalizeHistoryBars({ meta: true })).toEqual([]);
  });
});
