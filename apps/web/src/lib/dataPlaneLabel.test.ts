import { describe, expect, it } from "vitest";
import { dataPlaneBadgeLabel } from "./dataPlaneLabel";

describe("dataPlaneBadgeLabel", () => {
  it("labels demo plane as DEMO", () => {
    expect(dataPlaneBadgeLabel("demo")).toBe("DEMO");
  });

  it("defaults to DEMO when unset", () => {
    expect(dataPlaneBadgeLabel(undefined)).toBe("DEMO");
  });

  it("labels sandbox and live", () => {
    expect(dataPlaneBadgeLabel("sandbox")).toBe("SANDBOX");
    expect(dataPlaneBadgeLabel("live")).toBe("LIVE");
  });
});
