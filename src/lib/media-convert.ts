import type { FileKind, UniversalConvertOutput } from "../engine/types";

function encodeWavFromAudioBuffer(buffer: AudioBuffer): Uint8Array {
  const numChannels = buffer.numberOfChannels;
  const sampleRate = buffer.sampleRate;
  const numFrames = buffer.length;
  const bytesPerSample = 2;
  const blockAlign = numChannels * bytesPerSample;
  const dataSize = numFrames * blockAlign;
  const out = new ArrayBuffer(44 + dataSize);
  const view = new DataView(out);

  const writeAscii = (offset: number, str: string) => {
    for (let i = 0; i < str.length; i++) view.setUint8(offset + i, str.charCodeAt(i));
  };

  writeAscii(0, "RIFF");
  view.setUint32(4, 36 + dataSize, true);
  writeAscii(8, "WAVE");
  writeAscii(12, "fmt ");
  view.setUint32(16, 16, true);
  view.setUint16(20, 1, true); // PCM
  view.setUint16(22, numChannels, true);
  view.setUint32(24, sampleRate, true);
  view.setUint32(28, sampleRate * blockAlign, true);
  view.setUint16(32, blockAlign, true);
  view.setUint16(34, 16, true);
  writeAscii(36, "data");
  view.setUint32(40, dataSize, true);

  let offset = 44;
  const channels = Array.from({ length: numChannels }, (_, c) => buffer.getChannelData(c));
  for (let i = 0; i < numFrames; i++) {
    for (let c = 0; c < numChannels; c++) {
      const sample = Math.max(-1, Math.min(1, channels[c][i]));
      view.setInt16(offset, sample < 0 ? sample * 0x8000 : sample * 0x7fff, true);
      offset += 2;
    }
  }
  return new Uint8Array(out);
}

function encodeAiffFromAudioBuffer(buffer: AudioBuffer): Uint8Array {
  const numChannels = buffer.numberOfChannels;
  const sampleRate = buffer.sampleRate;
  const numFrames = buffer.length;
  const dataSize = numFrames * numChannels * 2;
  const totalSize = 54 + dataSize;
  const out = new ArrayBuffer(totalSize);
  const view = new DataView(out);
  const writeAscii = (offset: number, str: string) => {
    for (let i = 0; i < str.length; i++) view.setUint8(offset + i, str.charCodeAt(i));
  };

  writeAscii(0, "FORM");
  view.setUint32(4, totalSize - 8, false);
  writeAscii(8, "AIFF");
  writeAscii(12, "COMM");
  view.setUint32(16, 18, false);
  view.setInt16(20, numChannels, false);
  view.setUint32(22, numFrames, false);
  view.setInt16(26, 16, false);

  // 80-bit IEEE 754 extended float for common sample rates
  const exp = Math.floor(Math.log2(sampleRate));
  const mantissa = Math.round((sampleRate / 2 ** exp) * 2 ** 31);
  view.setUint16(28, 16383 + exp, false);
  view.setUint32(30, mantissa >>> 0, false);
  view.setUint32(34, 0, false);

  writeAscii(38, "SSND");
  view.setUint32(42, dataSize + 8, false);
  view.setUint32(46, 0, false);
  view.setUint32(50, 0, false);

  let offset = 54;
  const channels = Array.from({ length: numChannels }, (_, c) => buffer.getChannelData(c));
  for (let i = 0; i < numFrames; i++) {
    for (let c = 0; c < numChannels; c++) {
      const sample = Math.max(-1, Math.min(1, channels[c][i]));
      view.setInt16(offset, sample < 0 ? sample * 0x8000 : sample * 0x7fff, false);
      offset += 2;
    }
  }
  return new Uint8Array(out);
}

function encodeRawPcm(buffer: AudioBuffer): Uint8Array {
  const numChannels = buffer.numberOfChannels;
  const numFrames = buffer.length;
  const out = new ArrayBuffer(numFrames * numChannels * 2);
  const view = new DataView(out);
  const channels = Array.from({ length: numChannels }, (_, c) => buffer.getChannelData(c));
  let offset = 0;
  for (let i = 0; i < numFrames; i++) {
    for (let c = 0; c < numChannels; c++) {
      const sample = Math.max(-1, Math.min(1, channels[c][i]));
      view.setInt16(offset, sample < 0 ? sample * 0x8000 : sample * 0x7fff, true);
      offset += 2;
    }
  }
  return new Uint8Array(out);
}

export async function convertAudioLocally(
  bytes: Uint8Array,
  sourceKind: FileKind,
  targetExt: "wav" | "aiff" | "raw",
): Promise<UniversalConvertOutput> {
  const AudioCtx = window.AudioContext || (window as unknown as { webkitAudioContext: typeof AudioContext }).webkitAudioContext;
  if (!AudioCtx) {
    throw new Error("Web Audio API is unavailable in this environment");
  }
  const ctx = new AudioCtx();
  try {
    const copy = new Uint8Array(bytes.byteLength);
    copy.set(bytes);
    const decoded = await ctx.decodeAudioData(copy.buffer);
    const encoded =
      targetExt === "wav"
        ? encodeWavFromAudioBuffer(decoded)
        : targetExt === "aiff"
          ? encodeAiffFromAudioBuffer(decoded)
          : encodeRawPcm(decoded);
    const mime =
      targetExt === "wav"
        ? "audio/wav"
        : targetExt === "aiff"
          ? "audio/aiff"
          : "application/octet-stream";
    return {
      bytes: encoded,
      mime,
      extension: targetExt,
      sourceKind,
      originalSize: bytes.length,
      outputSize: encoded.length,
      warnings: [
        `Decoded locally at ${decoded.sampleRate} Hz (${decoded.numberOfChannels} ch, ${decoded.duration.toFixed(1)}s) and encoded to 16-bit PCM ${targetExt.toUpperCase()}.`,
      ],
    };
  } finally {
    await ctx.close();
  }
}

export async function extractVideoFrameLocally(
  bytes: Uint8Array,
  sourceKind: FileKind,
  sourceMime: string,
  targetExt: "png" | "jpg" | "webp",
  quality = 0.9,
): Promise<UniversalConvertOutput> {
  const copy = new Uint8Array(bytes.byteLength);
  copy.set(bytes);
  const url = URL.createObjectURL(new Blob([copy], { type: sourceMime }));
  const video = document.createElement("video");
  video.muted = true;
  video.playsInline = true;
  video.preload = "auto";
  video.src = url;
  try {
    await new Promise<void>((resolve, reject) => {
      video.onloadeddata = () => resolve();
      video.onerror = () => reject(new Error("Could not decode video stream locally"));
    });
    const canvas = document.createElement("canvas");
    canvas.width = Math.max(1, video.videoWidth);
    canvas.height = Math.max(1, video.videoHeight);
    const ctx = canvas.getContext("2d");
    if (!ctx) throw new Error("Canvas 2D context unavailable");
    ctx.drawImage(video, 0, 0, canvas.width, canvas.height);
    const mime =
      targetExt === "jpg" ? "image/jpeg" : targetExt === "webp" ? "image/webp" : "image/png";
    const blob = await new Promise<Blob>((resolve, reject) =>
      canvas.toBlob(
        (b) => (b ? resolve(b) : reject(new Error("Could not encode video frame"))),
        mime,
        quality,
      ),
    );
    const out = new Uint8Array(await blob.arrayBuffer());
    return {
      bytes: out,
      mime,
      extension: targetExt,
      sourceKind,
      originalSize: bytes.length,
      outputSize: out.length,
      warnings: [`Extracted keyframe (${canvas.width}×${canvas.height}) locally from video.`],
    };
  } finally {
    URL.revokeObjectURL(url);
  }
}
