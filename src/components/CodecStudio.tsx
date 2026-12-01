import { useState } from "react";
import { useTranslation } from "react-i18next";
import {
  AlertTriangle,
  ArrowLeftRight,
  Binary,
  Check,
  Copy,
  Download,
  Hash,
  KeyRound,
  Languages,
} from "lucide-react";
import { engine } from "../engine";
import type {
  CodecKind,
  JwtDecoded,
  MultiHashOutput,
  UnicodeCharInfo,
} from "../engine/types";
import { downloadBytes, formatBytes } from "../lib/format";

type CodecSubMode = "codecs" | "unicode" | "jwt" | "hashes";

const CODEC_OPTIONS: { id: CodecKind; label: string }[] = [
  { id: "base64", label: "Base64" },
  { id: "base64-url", label: "Base64URL" },
  { id: "base32", label: "Base32 (RFC 4648)" },
  { id: "base58", label: "Base58 (Bitcoin/IPFS)" },
  { id: "url", label: "URL (%XX)" },
  { id: "unicode-escape", label: "Unicode (\\uXXXX / \\u{...})" },
  { id: "html-entities", label: "HTML Entities (&amp; / &#x...;)" },
  { id: "hex", label: "Hexadecimal" },
  { id: "binary", label: "Binary (01010101)" },
  { id: "rot13", label: "ROT13" },
  { id: "morse", label: "Morse Code" },
];

type Props = {
  onError: (msg: string) => void;
};

export default function CodecStudio({ onError }: Props) {
  const { t } = useTranslation();
  const [subMode, setSubMode] = useState<CodecSubMode>("codecs");
  const [codec, setCodec] = useState<CodecKind>("base64");
  const [input, setInput] = useState("");
  const [output, setOutput] = useState("");
  const [copiedKey, setCopiedKey] = useState("");

  // Unicode inspector
  const [unicodeRows, setUnicodeRows] = useState<UnicodeCharInfo[]>([]);

  // JWT decoder
  const [jwtInput, setJwtInput] = useState("");
  const [jwtResult, setJwtResult] = useState<JwtDecoded | null>(null);

  // Multi-hash
  const [hashText, setHashText] = useState("");
  const [hashFileLabel, setHashFileLabel] = useState("");
  const [hashes, setHashes] = useState<MultiHashOutput | null>(null);

  function copyValue(key: string, text: string) {
    void navigator.clipboard.writeText(text).then(() => {
      setCopiedKey(key);
      setTimeout(() => setCopiedKey(""), 1500);
    });
  }

  async function runCodec(direction: "encode" | "decode") {
    onError("");
    try {
      setOutput(await engine.transformCodec(input, codec, direction));
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    }
  }

  async function runDownloadBase64File() {
    onError("");
    try {
      const bytes = await engine.base64ToBytes(input);
      const info = await engine.detectFile(bytes);
      downloadBytes(bytes, `renva-decoded.${info.extension}`, info.mime);
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    }
  }

  async function runUnicodeInspect() {
    onError("");
    try {
      setUnicodeRows(await engine.inspectUnicode(input));
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    }
  }

  async function runJwtDecode() {
    onError("");
    try {
      setJwtResult(await engine.decodeJwt(jwtInput));
    } catch (err) {
      setJwtResult(null);
      onError(err instanceof Error ? err.message : String(err));
    }
  }

  async function runHashBytes(bytes: Uint8Array, label: string) {
    onError("");
    try {
      setHashFileLabel(label);
      setHashes(await engine.computeHashes(bytes));
    } catch (err) {
      onError(err instanceof Error ? err.message : String(err));
    }
  }

  return (
    <div className="tools-stack">
      <div className="segmented">
        {(
          [
            ["codecs", Binary, "codecTabAll"],
            ["unicode", Languages, "codecTabUnicode"],
            ["jwt", KeyRound, "codecTabJwt"],
            ["hashes", Hash, "codecTabHashes"],
          ] as const
        ).map(([id, Icon, labelKey]) => (
          <button
            key={id}
            type="button"
            className={subMode === id ? "active" : ""}
            onClick={() => {
              setSubMode(id);
              onError("");
            }}
          >
            <Icon size={14} />
            <span>{t(labelKey)}</span>
          </button>
        ))}
      </div>

      {subMode === "codecs" && (
        <>
          <div className="card controls-grid">
            <label className="field">
              <span>{t("codecTypeLabel")}</span>
              <select value={codec} onChange={(e) => setCodec(e.target.value as CodecKind)}>
                {CODEC_OPTIONS.map((opt) => (
                  <option key={opt.id} value={opt.id}>
                    {opt.label}
                  </option>
                ))}
              </select>
            </label>
          </div>

          <div className="split-editors">
            <label className="field card editor-card">
              <span>{t("inputLabel")}</span>
              <textarea
                rows={8}
                spellCheck={false}
                value={input}
                onChange={(e) => setInput(e.target.value)}
              />
            </label>
            <label className="field card editor-card">
              <span className="output-header">
                <span>{t("outputLabel")}</span>
                {output && (
                  <button
                    type="button"
                    className="action-button"
                    onClick={() => copyValue("codec-out", output)}
                  >
                    {copiedKey === "codec-out" ? <Check size={13} /> : <Copy size={13} />}
                    {t(copiedKey === "codec-out" ? "copied" : "copy")}
                  </button>
                )}
              </span>
              <textarea rows={8} readOnly spellCheck={false} value={output} />
            </label>
          </div>

          <div className="action-bar">
            <button
              type="button"
              className="primary-button"
              disabled={!input}
              onClick={() => void runCodec("encode")}
            >
              {t("encodeBtn")}
            </button>
            <button
              type="button"
              className="primary-button"
              disabled={!input}
              onClick={() => void runCodec("decode")}
            >
              {t("decodeBtn")}
            </button>
            <button
              type="button"
              className="action-button"
              disabled={!output}
              onClick={() => {
                setInput(output);
                setOutput("");
              }}
            >
              <ArrowLeftRight size={14} />
              {t("swapBtn")}
            </button>
            {(codec === "base64" || codec === "base64-url") && (
              <button
                type="button"
                className="action-button"
                disabled={!input.trim()}
                onClick={() => void runDownloadBase64File()}
              >
                <Download size={14} />
                {t("decodeBase64File")}
              </button>
            )}
          </div>
        </>
      )}

      {subMode === "unicode" && (
        <div className="tools-stack">
          <div className="card">
            <label className="field">
              <span>{t("unicodeInspectHint")}</span>
              <textarea
                rows={3}
                value={input}
                onChange={(e) => setInput(e.target.value)}
                placeholder="Hola café 🚀 日本語"
              />
            </label>
            <div className="action-bar" style={{ marginTop: "0.7rem" }}>
              <button
                type="button"
                className="primary-button"
                disabled={!input}
                onClick={() => void runUnicodeInspect()}
              >
                <Languages size={15} />
                {t("inspectUnicodeBtn")}
              </button>
            </div>
          </div>

          {unicodeRows.length > 0 && (
            <div className="card table-scroll">
              <table className="meta-table">
                <thead>
                  <tr>
                    <th>Char</th>
                    <th>Code Point</th>
                    <th>UTF-8 Hex</th>
                    <th>UTF-16 Escape</th>
                    <th>HTML</th>
                  </tr>
                </thead>
                <tbody>
                  {unicodeRows.map((row, idx) => (
                    <tr key={idx}>
                      <td>
                        <strong>{row.ch}</strong>
                      </td>
                      <td>
                        <code>{row.codePoint}</code>
                      </td>
                      <td>
                        <code>{row.utf8Hex}</code>
                      </td>
                      <td>
                        <code>{row.utf16Escape}</code>
                      </td>
                      <td>
                        <code>{row.htmlEntity}</code>
                      </td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          )}
        </div>
      )}

      {subMode === "jwt" && (
        <div className="tools-stack">
          <div className="card">
            <label className="field">
              <span>{t("jwtInputLabel")}</span>
              <textarea
                rows={4}
                spellCheck={false}
                placeholder="eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
                value={jwtInput}
                onChange={(e) => setJwtInput(e.target.value)}
              />
            </label>
            <div className="action-bar" style={{ marginTop: "0.7rem" }}>
              <button
                type="button"
                className="primary-button"
                disabled={!jwtInput.trim()}
                onClick={() => void runJwtDecode()}
              >
                <KeyRound size={15} />
                {t("decodeJwtBtn")}
              </button>
            </div>
          </div>

          {jwtResult && (
            <div className="tools-stack">
              {jwtResult.warnings.map((w, i) => (
                <p key={i} className="warning-banner">
                  <AlertTriangle size={14} />
                  {w}
                </p>
              ))}
              <div className="split-editors">
                <label className="field card editor-card">
                  <span>Header</span>
                  <textarea rows={7} readOnly value={jwtResult.headerJson} />
                </label>
                <label className="field card editor-card">
                  <span>Payload</span>
                  <textarea rows={7} readOnly value={jwtResult.payloadJson} />
                </label>
              </div>
            </div>
          )}
        </div>
      )}

      {subMode === "hashes" && (
        <div className="tools-stack">
          <div className="card controls-grid">
            <label className="field">
              <span>{t("hashTextLabel")}</span>
              <textarea
                rows={3}
                value={hashText}
                onChange={(e) => setHashText(e.target.value)}
              />
            </label>
            <label className="field">
              <span>{t("hashFileLabel")}</span>
              <input
                type="file"
                onChange={(e) => {
                  const file = e.target.files?.[0];
                  if (!file) return;
                  void file
                    .arrayBuffer()
                    .then((buf) => runHashBytes(new Uint8Array(buf), file.name));
                  e.target.value = "";
                }}
              />
            </label>
          </div>
          <div className="action-bar">
            <button
              type="button"
              className="primary-button"
              disabled={!hashText}
              onClick={() => void runHashBytes(new TextEncoder().encode(hashText), "text")}
            >
              <Hash size={15} />
              {t("computeHashesBtn")}
            </button>
          </div>

          {hashes && (
            <div className="card">
              <div className="card-header">
                <span className="eyebrow">
                  {hashFileLabel} · {formatBytes(hashes.sizeBytes)}
                </span>
              </div>
              <div className="hash-grid">
                {(
                  [
                    ["CRC32", hashes.crc32],
                    ["MD5", hashes.md5],
                    ["SHA-256", hashes.sha256],
                    ["SHA-384", hashes.sha384],
                    ["SHA-512", hashes.sha512],
                  ] as const
                ).map(([algo, val]) => (
                  <div className="hash-item" key={algo}>
                    <strong>{algo}</strong>
                    <code>{val}</code>
                    <button
                      type="button"
                      className="action-button"
                      onClick={() => copyValue(algo, val)}
                    >
                      {copiedKey === algo ? <Check size={13} /> : <Copy size={13} />}
                    </button>
                  </div>
                ))}
              </div>
            </div>
          )}
        </div>
      )}
    </div>
  );
}
