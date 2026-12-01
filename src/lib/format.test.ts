import { describe, expect, it } from "vitest";
import { formatBytes, parsePageRange, replaceExtension, savingsPercent } from "./format";

describe("format utilities", () => {
  it("formats byte sizes and savings percentage cleanly", () => {
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(2048)).toBe("2.0 KB");
    expect(formatBytes(2 * 1024 * 1024)).toBe("2.00 MB");
    expect(savingsPercent(1000, 400)).toBe(60);
    expect(savingsPercent(1000, 1200)).toBe(-20);
  });

  it("parses page selections and rejects out-of-range tokens", () => {
    expect(parsePageRange("1, 3-5, 2", 6)).toEqual([1, 3, 4, 5, 2]);
    expect(parsePageRange("4-2", 5)).toEqual([4, 3, 2]);
    expect(() => parsePageRange("0", 5)).toThrow();
    expect(() => parsePageRange("1-9", 5)).toThrow();
    expect(() => parsePageRange("abc", 5)).toThrow();
  });

  it("replaces file extensions cleanly", () => {
    expect(replaceExtension("photo.png", "webp")).toBe("photo.webp");
    expect(replaceExtension("archive.v1.tar", "zip")).toBe("archive.v1.zip");
  });
});
