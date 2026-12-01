import { afterEach, describe, expect, it, vi } from "vitest";
import { APP_VERSION, checkForUpdates, compareSemver } from "./updater";

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("updater semver comparison and CORS-safe release check", () => {
  it("compares semantic versions accurately", () => {
    expect(compareSemver("0.1.0", "0.1.0")).toBe(0);
    expect(compareSemver("v0.2.0", "0.1.9")).toBeGreaterThan(0);
    expect(compareSemver("1.0.0", "0.9.9")).toBeGreaterThan(0);
    expect(compareSemver("0.1.0", "0.1.1")).toBeLessThan(0);
  });

  it("sends only CORS-safelisted headers without Cache-Control", async () => {
    const fetchMock = vi.fn().mockResolvedValue({
      ok: true,
      status: 200,
      json: async () => ({
        tag_name: `v${APP_VERSION}`,
        html_url: "https://github.com/robgallardof/renva/releases/latest",
      }),
    });
    vi.stubGlobal("fetch", fetchMock);

    const res = await checkForUpdates();
    expect(res.status).toBe("up-to-date");
    const [, init] = fetchMock.mock.calls[0] as [string, RequestInit];
    const headers = (init.headers ?? {}) as Record<string, string>;
    expect(headers["Cache-Control"]).toBeUndefined();
    expect(headers.Accept).toBe("application/vnd.github+json");
  });

  it("falls back to tags when /releases/latest returns 404", async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce({ ok: false, status: 404 })
      .mockResolvedValueOnce({
        ok: true,
        status: 200,
        json: async () => [{ name: "v9.9.9" }],
      });
    vi.stubGlobal("fetch", fetchMock);

    const res = await checkForUpdates();
    expect(res.status).toBe("available");
    if (res.status === "available") {
      expect(res.latestVersion).toBe("9.9.9");
    }
  });
});
