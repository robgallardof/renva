import { useState } from "react";
import { useTranslation } from "react-i18next";
import {
  AlertTriangle,
  ArrowLeftRight,
  Binary,
  Check,
  Copy,
  Download,
  FileUp,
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
import { Button } from "./ui/Button";
import { FileDropzone } from "./ui/FileDropzone";
import { Tabs, TabsList, TabsTrigger } from "./ui/Tabs";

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

  const [unicodeRows, setUnicodeRows] = useState<UnicodeCharInfo[]>([]);
  const [jwtInput, setJwtInput] = useState("");
  const [jwtResult, setJwtResult] = useState<JwtDecoded | null>(null);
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
      <Tabs
        value={subMode}
        onValueChange={(val) => {
          setSubMode(val as CodecSubMode);
          onError("");
        }}
      >
        <TabsList>
          <TabsTrigger value="codecs">
            <Binary size={14} />
            <span>{t("codecTabAll")}</span>
          </TabsTrigger>
          <TabsTrigger value="unicode">
            <Languages size={14} />
            <span>{t("codecTabUnicode")}</span>
          </TabsTrigger>
          <TabsTrigger value="jwt">
            <KeyRound size={14} />
            <span>{t("codecTabJwt")}</span>
          </TabsTrigger>
          <TabsTrigger value="hashes">
            <Hash size={14} />
            <span>{t("codecTabHashes")}</span>
          </TabsTrigger>
        </TabsList>
      </Tabs>

      {subMode === "codecs" && (
        <>
          <div className="card toolbar-card">
            <label className="field field-inline">
              <span>{t("codecTypeLabel")}</span>
              <select value={codec} onChange={(e) => setCodec(e.target.value as CodecKind)}>
                {CODEC_OPTIONS.map((opt) => (
                  <option key={opt.id} value={opt.id}>
                    {opt.label}
                  </option>
                ))}
              </select>
            </label>
            <div className="action-bar">
              <Button variant="primary" disabled={!input} onClick={() => void runCodec("encode")}>
                {t("encodeBtn")}
              </Button>
              <Button variant="secondary" disabled={!input} onClick={() => void runCodec("decode")}>
                {t("decodeBtn")}
              </Button>
              <Button
                variant="outline"
                disabled={!output}
                onClick={() => {
                  setInput(output);
                  setOutput("");
                }}
              >
                <ArrowLeftRight size={14} />
                {t("swapBtn")}
              </Button>
              {(codec === "base64" || codec === "base64-url") && (
                <Button
                  variant="outline"
                  disabled={!input.trim()}
                  onClick={() => void runDownloadBase64File()}
                >
                  <Download size={14} />
                  {t("decodeBase64File")}
                </Button>
              )}
            </div>
          </div>

          <div className="split-editors">
            <div className="code-pane">
              <div className="code-pane-header">
                <span>{t("inputLabel")}</span>
                <small className="muted">{input.length} chars</small>
              </div>
              <textarea
                rows={10}
                spellCheck={false}
                value={input}
                onChange={(e) => setInput(e.target.value)}
              />
            </div>
            <div className="code-pane">
              <div className="code-pane-header">
                <span>{t("outputLabel")}</span>
                {output && (
                  <Button
                    size="sm"
                    variant="ghost"
                    onClick={() => copyValue("codec-out", output)}
                  >
                    {copiedKey === "codec-out" ? <Check size={13} /> : <Copy size={13} />}
                    {t(copiedKey === "codec-out" ? "copied" : "copy")}
                  </Button>
                )}
              </div>
              <textarea rows={10} readOnly spellCheck={false} value={output} />
            </div>
          </div>
        </>
      )}

      {subMode === "unicode" && (
        <div className="tools-stack">
          <div className="code-pane">
            <div className="code-pane-header">
              <span>{t("unicodeInspectHint")}</span>
              <Button
                size="sm"
                variant="primary"
                disabled={!input}
                onClick={() => void runUnicodeInspect()}
              >
                <Languages size={14} />
                {t("inspectUnicodeBtn")}
              </Button>
            </div>
            <textarea
              rows={3}
              value={input}
              onChange={(e) => setInput(e.target.value)}
              placeholder="Hola café 🚀 日本語"
            />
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
          <div className="code-pane">
            <div className="code-pane-header">
              <span>{t("jwtInputLabel")}</span>
              <Button
                size="sm"
                variant="primary"
                disabled={!jwtInput.trim()}
                onClick={() => void runJwtDecode()}
              >
                <KeyRound size={14} />
                {t("decodeJwtBtn")}
              </Button>
            </div>
            <textarea
              rows={4}
              spellCheck={false}
              placeholder="eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9..."
              value={jwtInput}
              onChange={(e) => setJwtInput(e.target.value)}
            />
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
                <div className="code-pane">
                  <div className="code-pane-header">
                    <span>Header</span>
                  </div>
                  <textarea rows={7} readOnly value={jwtResult.headerJson} />
                </div>
                <div className="code-pane">
                  <div className="code-pane-header">
                    <span>Payload</span>
                  </div>
                  <textarea rows={7} readOnly value={jwtResult.payloadJson} />
                </div>
              </div>
            </div>
          )}
        </div>
      )}

      {subMode === "hashes" && (
        <div className="tools-stack">
          <div className="bento-grid-2">
            <div className="code-pane">
              <div className="code-pane-header">
                <span>{t("hashTextLabel")}</span>
                <Button
                  size="sm"
                  variant="primary"
                  disabled={!hashText}
                  onClick={() => void runHashBytes(new TextEncoder().encode(hashText), "text")}
                >
                  <Hash size={14} />
                  {t("computeHashesBtn")}
                </Button>
              </div>
              <textarea
                rows={4}
                value={hashText}
                onChange={(e) => setHashText(e.target.value)}
              />
            </div>

            <FileDropzone
              title={t("hashFileLabel")}
              subtitle="CRC32 · MD5 · SHA-256 · SHA-384 · SHA-512"
              buttonLabel={t("chooseFiles")}
              icon={<FileUp size={22} />}
              onFiles={(list) => {
                const file = list[0];
                if (!file) return;
                void file
                  .arrayBuffer()
                  .then((buf) => runHashBytes(new Uint8Array(buf), file.name));
              }}
            />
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
                    <Button
                      size="icon"
                      variant="ghost"
                      onClick={() => copyValue(algo, val)}
                      aria-label={t("copy")}
                    >
                      {copiedKey === algo ? <Check size={14} /> : <Copy size={14} />}
                    </Button>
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
