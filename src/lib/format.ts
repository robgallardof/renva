export function formatBytes(bytes: number): string {
  if (bytes < 1024) return `${bytes} B`;
  if (bytes < 1024 * 1024) return `${(bytes / 1024).toFixed(1)} KB`;
  return `${(bytes / (1024 * 1024)).toFixed(2)} MB`;
}

export function savingsPercent(original: number, output: number): number {
  if (original <= 0) return 0;
  return Math.round(((original - output) / original) * 100);
}

export function parsePageRange(spec: string, maxPage: number): number[] {
  const result: number[] = [];
  for (const rawPart of spec.split(",")) {
    const part = rawPart.trim();
    if (!part) continue;
    const range = /^(\d+)\s*-\s*(\d+)$/.exec(part);
    if (range) {
      const start = Number(range[1]);
      const end = Number(range[2]);
      if (start < 1 || end < 1 || start > maxPage || end > maxPage) {
        throw new Error(`Page range out of bounds (1-${maxPage}): ${part}`);
      }
      const step = start <= end ? 1 : -1;
      for (let p = start; step > 0 ? p <= end : p >= end; p += step) {
        result.push(p);
      }
      continue;
    }
    if (/^\d+$/.test(part)) {
      const page = Number(part);
      if (page < 1 || page > maxPage) {
        throw new Error(`Page out of bounds (1-${maxPage}): ${page}`);
      }
      result.push(page);
      continue;
    }
    throw new Error(`Invalid page token: ${part}`);
  }
  if (result.length === 0) throw new Error("Specify at least one page (e.g. 1, 3-5).");
  return result;
}

export function replaceExtension(filename: string, nextExt: string): string {
  const clean = filename.replace(/\.[^.]+$/, "");
  return `${clean || "renva-output"}.${nextExt}`;
}

export function downloadBytes(bytes: Uint8Array, filename: string, mime: string) {
  const copy = new Uint8Array(bytes.byteLength);
  copy.set(bytes);
  const url = URL.createObjectURL(new Blob([copy], { type: mime }));
  const link = document.createElement("a");
  link.href = url;
  link.download = filename;
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 2500);
}
