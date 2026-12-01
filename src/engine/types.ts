export type FileKind =
  | "png"
  | "jpeg"
  | "webp"
  | "gif"
  | "bmp"
  | "ico"
  | "tiff"
  | "svg"
  | "pdf"
  | "zip"
  | "gzip"
  | "json"
  | "yaml"
  | "xml"
  | "csv"
  | "toml"
  | "markdown"
  | "html"
  | "text"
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
  sizeBytes: number;
  sha256: string;
  suggestedTools: ToolAction[];
  extensionMismatch: boolean;
};

export type ImageFormatTarget = "png" | "jpeg" | "webp" | "bmp" | "ico" | "gif";

export type ImageTransformOptions = {
  targetFormat: ImageFormatTarget;
  quality: number;
  maxWidth?: number;
  maxHeight?: number;
  rotateDegrees: 0 | 90 | 180 | 270;
  flipHorizontal: boolean;
  flipVertical: boolean;
  grayscale: boolean;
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

export type PdfInfo = {
  pageCount: number;
  version: string;
  encrypted: boolean;
  title?: string | null;
  author?: string | null;
  subject?: string | null;
  sizeBytes: number;
};

export type PageRotation = {
  page: number;
  degrees: number;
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

export type DataFormat = "json" | "yaml" | "toml" | "csv";
