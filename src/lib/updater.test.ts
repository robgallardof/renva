import { describe, expect, it } from "vitest";
import { compareSemver } from "./updater";

describe("updater semver comparison", () => {
  it("compares semantic versions accurately", () => {
    expect(compareSemver("0.1.0", "0.1.0")).toBe(0);
    expect(compareSemver("v0.2.0", "0.1.9")).toBeGreaterThan(0);
    expect(compareSemver("1.0.0", "0.9.9")).toBeGreaterThan(0);
    expect(compareSemver("0.1.0", "0.1.1")).toBeLessThan(0);
  });
});
