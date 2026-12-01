import pkg from "../../package.json";

export const APP_VERSION = pkg.version;
export const RELEASES_API = "https://api.github.com/repos/robgallardof/renva/releases/latest";
export const TAGS_API = "https://api.github.com/repos/robgallardof/renva/tags?per_page=10";
export const RELEASES_PAGE = "https://github.com/robgallardof/renva/releases/latest";

export type UpdateCheckResult =
  | { status: "up-to-date"; currentVersion: string; latestVersion: string; url: string }
  | { status: "available"; currentVersion: string; latestVersion: string; url: string }
  | { status: "error"; currentVersion: string; message: string; url: string };

export function compareSemver(a: string, b: string): number {
  const pa = a.replace(/^v/i, "").split(".").map((n) => Number.parseInt(n, 10) || 0);
  const pb = b.replace(/^v/i, "").split(".").map((n) => Number.parseInt(n, 10) || 0);
  for (let i = 0; i < 3; i++) {
    const diff = (pa[i] ?? 0) - (pb[i] ?? 0);
    if (diff !== 0) return diff;
  }
  return 0;
}

function buildResult(latest: string, url: string): UpdateCheckResult {
  if (compareSemver(latest, APP_VERSION) > 0) {
    return { status: "available", currentVersion: APP_VERSION, latestVersion: latest, url };
  }
  return { status: "up-to-date", currentVersion: APP_VERSION, latestVersion: latest, url };
}

export async function checkForUpdates(): Promise<UpdateCheckResult> {
  try {
    // Only CORS-safelisted headers (never Cache-Control!) so browsers & WebView2
    // perform a simple CORS GET without triggering a rejected preflight OPTIONS request.
    const res = await fetch(RELEASES_API, {
      method: "GET",
      cache: "no-store",
      headers: { Accept: "application/vnd.github+json" },
    });

    if (res.status === 404) {
      // Fallback to published tags if no formal release is published yet
      const tagsRes = await fetch(TAGS_API, {
        method: "GET",
        cache: "no-store",
        headers: { Accept: "application/vnd.github+json" },
      });
      if (tagsRes.ok) {
        const tags = (await tagsRes.json()) as { name?: string }[];
        const stable = tags
          .map((item) => item.name ?? "")
          .filter((name) => /^v?\d+\.\d+\.\d+$/.test(name))
          .sort((a, b) => compareSemver(b, a))[0];
        if (stable) {
          const clean = stable.replace(/^v/i, "");
          return buildResult(clean, `https://github.com/robgallardof/renva/releases/tag/v${clean}`);
        }
      }
      return {
        status: "up-to-date",
        currentVersion: APP_VERSION,
        latestVersion: APP_VERSION,
        url: RELEASES_PAGE,
      };
    }

    if (res.status === 403 || res.status === 429) {
      return {
        status: "error",
        currentVersion: APP_VERSION,
        message: `GitHub API rate limit (HTTP ${res.status})`,
        url: RELEASES_PAGE,
      };
    }

    if (!res.ok) {
      return {
        status: "error",
        currentVersion: APP_VERSION,
        message: `GitHub Releases returned HTTP ${res.status}`,
        url: RELEASES_PAGE,
      };
    }

    const data = (await res.json()) as { tag_name?: string; html_url?: string };
    const latest = (data.tag_name ?? "").replace(/^v/i, "");
    if (!latest) {
      return {
        status: "error",
        currentVersion: APP_VERSION,
        message: "Release tag missing in GitHub response",
        url: RELEASES_PAGE,
      };
    }
    return buildResult(latest, data.html_url || RELEASES_PAGE);
  } catch (err) {
    return {
      status: "error",
      currentVersion: APP_VERSION,
      message: err instanceof Error ? err.message : String(err),
      url: RELEASES_PAGE,
    };
  }
}
