import pkg from "../../package.json";

export const APP_VERSION = pkg.version;
export const RELEASES_API = "https://api.github.com/repos/robgallardof/renva/releases/latest";
export const RELEASES_PAGE = "https://github.com/robgallardof/renva/releases/latest";

export type UpdateCheckResult =
  | { status: "up-to-date"; currentVersion: string; latestVersion: string }
  | { status: "available"; currentVersion: string; latestVersion: string; url: string }
  | { status: "error"; currentVersion: string; message: string };

export function compareSemver(a: string, b: string): number {
  const pa = a.replace(/^v/i, "").split(".").map((n) => Number.parseInt(n, 10) || 0);
  const pb = b.replace(/^v/i, "").split(".").map((n) => Number.parseInt(n, 10) || 0);
  for (let i = 0; i < 3; i++) {
    const diff = (pa[i] ?? 0) - (pb[i] ?? 0);
    if (diff !== 0) return diff;
  }
  return 0;
}

export async function checkForUpdates(): Promise<UpdateCheckResult> {
  try {
    const res = await fetch(RELEASES_API, {
      cache: "no-store",
      headers: {
        Accept: "application/vnd.github+json",
        "Cache-Control": "no-cache",
      },
    });
    if (!res.ok) {
      return {
        status: "error",
        currentVersion: APP_VERSION,
        message: `GitHub Releases returned HTTP ${res.status}`,
      };
    }
    const data = (await res.json()) as { tag_name?: string; html_url?: string };
    const latest = (data.tag_name ?? "").replace(/^v/i, "");
    if (!latest) {
      return {
        status: "error",
        currentVersion: APP_VERSION,
        message: "Release tag missing in GitHub response",
      };
    }
    if (compareSemver(latest, APP_VERSION) > 0) {
      return {
        status: "available",
        currentVersion: APP_VERSION,
        latestVersion: latest,
        url: data.html_url || RELEASES_PAGE,
      };
    }
    return {
      status: "up-to-date",
      currentVersion: APP_VERSION,
      latestVersion: latest,
    };
  } catch (err) {
    return {
      status: "error",
      currentVersion: APP_VERSION,
      message: err instanceof Error ? err.message : String(err),
    };
  }
}
