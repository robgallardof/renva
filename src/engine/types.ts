export type FileKind =
  | "png"
  | "jpeg"
  | "webp"
  | "gif"
  | "bmp"
  | "ico"
  | "tiff"
  | "svg"
  | "tga"
  | "qoi"
  | "pnm"
  | "dds"
  | "hdr"
  | "pdf"
  | "docx"
  | "xlsx"
  | "pptx"
  | "odt"
  | "ods"
  | "epub"
  | "rtf"
  | "markdown"
  | "html"
  | "text"
  | "json"
  | "yaml"
  | "toml"
  | "xml"
  | "csv"
  | "tsv"
  | "ini"
  | "env"
  | "ndjson"
  | "zip"
  | "tar"
  | "targz"
  | "tarbr"
  | "gzip"
  | "brotli"
  | "mp3"
  | "wav"
  | "ogg"
  | "flac"
  | "m4a"
  | "mp4"
  | "webm"
  | "mov"
  | "unknown";

export type ToolAction =
  | "image-convert"
  | "image-compress"
  | "image-resize"
  | "pdf-merge"
  | "pdf-organize"
  | "pdf-to-images"
  | "images-to-pdf"
  | "archive-create"
  | "archive-inspect"
  | "data-convert"
  | "markdown-to-html"
  | "hash-file";

export type DetectedFile = {
  kind: FileKind;
  mime: string;
  extension: string;
  category: string;
  sizeBytes: number;
  sha256: string;
  suggestedTools: ToolAction[];
  supportedTargets: string[];
  extensionMismatch: boolean;
};

export type UniversalConvertOptions = {
  quality?: number;
  pretty?: boolean;
  svgScale?: number;
  compressionLevel?: number;
};

export type UniversalConvertOutput = {
  bytes: Uint8Array;
  mime: string;
  extension: string;
  sourceKind: FileKind;
  originalSize: number;
  outputSize: number;
  warnings: string[];
};

export type ImageFormatTarget =
  | "png"
  | "jpeg"
  | "webp"
  | "bmp"
  | "ico"
  | "gif"
  | "tiff"
  | "tga"
  | "qoi"
  | "pnm";

export type CropRect = {
  x: number;
  y: number;
  width: number;
  height: number;
};

export type CompressionMode = "lossless" | "balanced" | "max";

export type ImageTransformOptions = {
  targetFormat: ImageFormatTarget;
  quality: number;
  compressionMode?: CompressionMode;
  targetMaxKb?: number;
  maxWidth?: number;
  maxHeight?: number;
  preserveAspect?: boolean;
  scaleFactor?: number;
  crop?: CropRect;
  rotateDegrees: 0 | 90 | 180 | 270;
  flipHorizontal: boolean;
  flipVertical: boolean;
  grayscale: boolean;
  autoEnhance?: boolean;
  sharpen?: number;
  denoise?: number;
  brightness?: number;
  contrast?: number;
  saturation?: number;
  backgroundHex?: string;
  svgScale?: number;
};

export type ImageOutput = {
  bytes: Uint8Array;
  mime: string;
  extension: string;
  width: number;
  height: number;
  originalSize: number;
  outputSize: number;
  metadataStripped: boolean;
  warnings: string[];
};

export type FaviconAsset = {
  name: string;
  mime: string;
  bytes: Uint8Array;
};

export type PdfInfo = {
  pageCount: number;
  version: string;
  encrypted: boolean;
  title?: string | null;
  author?: string | null;
  subject?: string | null;
  sizeBytes: number;
};

export type PdfMetadataPatch = {
  title?: string;
  author?: string;
  subject?: string;
  stripAll?: boolean;
};

export type PdfCompressOutput = {
  bytes: Uint8Array;
  originalSize: number;
  outputSize: number;
  recompressedImages: number;
  warnings: string[];
};

export type PdfTextExtraction = {
  pageCount: number;
  pages: string[];
  likelyScanned: boolean;
  warnings: string[];
};

export type PdfDocxOutput = {
  bytes: Uint8Array;
  pageCount: number;
  likelyScanned: boolean;
  warnings: string[];
};

export type PageRotation = {
  page: number;
  degrees: number;
};

export type TextAnnotation = {
  page: number;
  xNorm: number;
  yNorm: number;
  text: string;
  fontSize: number;
  colorHex: string;
};

export type RectAnnotation = {
  page: number;
  xNorm: number;
  yNorm: number;
  wNorm: number;
  hNorm: number;
  colorHex: string;
  redact: boolean;
};

export type StrokeAnnotation = {
  page: number;
  points: [number, number][];
  colorHex: string;
  width: number;
};

export type WatermarkOptions = {
  text: string;
  fontSize: number;
  colorHex: string;
};

export type PdfEditRequest = {
  texts: TextAnnotation[];
  rects: RectAnnotation[];
  strokes: StrokeAnnotation[];
  watermark?: WatermarkOptions;
  addPageNumbers: boolean;
};

export type ArchiveEntryInfo = {
  name: string;
  compressedSize: number;
  uncompressedSize: number;
  isDir: boolean;
  safePath: boolean;
};

export type ArchiveFileInput = {
  name: string;
  bytes: Uint8Array;
};

export type DataFormat =
  | "json"
  | "yaml"
  | "toml"
  | "xml"
  | "csv"
  | "tsv"
  | "ini"
  | "env"
  | "ndjson";

export type ImageMetadataEntry = {
  group: string;
  tag: string;
  value: string;
};

export type ImageMetadataReport = {
  format: string;
  width: number;
  height: number;
  colorType: string;
  hasAlpha: boolean;
  fileSize: number;
  hasExif: boolean;
  camera?: string | null;
  dateTaken?: string | null;
  gpsCoordinates?: string | null;
  entries: ImageMetadataEntry[];
};

export type PdfSplitPage = {
  page: number;
  name: string;
  bytes: Uint8Array;
};

export type ExtractedPdfImage = {
  name: string;
  mime: string;
  width: number;
  height: number;
  bytes: Uint8Array;
};

export type CodecKind =
  | "base64"
  | "base64-url"
  | "base32"
  | "base58"
  | "hex"
  | "binary"
  | "url"
  | "unicode-escape"
  | "html-entities"
  | "rot13"
  | "morse";

export type CodecDirection = "encode" | "decode";

export type MultiHashOutput = {
  sizeBytes: number;
  crc32: string;
  md5: string;
  sha256: string;
  sha384: string;
  sha512: string;
};

export type UnicodeCharInfo = {
  ch: string;
  codePoint: string;
  utf8Hex: string;
  utf16Escape: string;
  htmlEntity: string;
};

export type JwtDecoded = {
  headerJson: string;
  payloadJson: string;
  signatureB64url: string;
  warnings: string[];
};
