import { useRef, useState, type ReactNode } from "react";
import { Plus, UploadCloud } from "lucide-react";
import { cn } from "../../lib/cn";

type FileDropzoneProps = {
  title: string;
  subtitle?: string;
  buttonLabel: string;
  accept?: string;
  multiple?: boolean;
  compact?: boolean;
  badges?: string[];
  icon?: ReactNode;
  onFiles: (files: FileList) => void;
  className?: string;
};

export function FileDropzone({
  title,
  subtitle,
  buttonLabel,
  accept,
  multiple = false,
  compact = false,
  badges,
  icon,
  onFiles,
  className,
}: FileDropzoneProps) {
  const inputRef = useRef<HTMLInputElement>(null);
  const [dragging, setDragging] = useState(false);

  return (
    <div
      className={cn(
        "ui-dropzone",
        compact && "ui-dropzone-compact",
        dragging && "ui-dropzone-dragging",
        className,
      )}
      onDragOver={(e) => {
        e.preventDefault();
        setDragging(true);
      }}
      onDragLeave={() => setDragging(false)}
      onDrop={(e) => {
        e.preventDefault();
        setDragging(false);
        if (e.dataTransfer.files.length > 0) onFiles(e.dataTransfer.files);
      }}
      onClick={() => inputRef.current?.click()}
    >
      <input
        ref={inputRef}
        className="sr-only"
        type="file"
        accept={accept}
        multiple={multiple}
        onClick={(e) => e.stopPropagation()}
        onChange={(e) => {
          if (e.target.files && e.target.files.length > 0) {
            onFiles(e.target.files);
          }
          e.target.value = "";
        }}
      />

      {compact ? (
        <div className="ui-dropzone-compact-inner">
          <div className="ui-dropzone-compact-copy">
            <span className="ui-dropzone-icon-sm">
              {icon ?? <UploadCloud size={16} />}
            </span>
            <div>
              <strong>{title}</strong>
              {subtitle && <small className="muted">{subtitle}</small>}
            </div>
          </div>
          <button
            type="button"
            className="ui-btn ui-btn-outline ui-btn-sm"
            onClick={(e) => {
              e.stopPropagation();
              inputRef.current?.click();
            }}
          >
            <Plus size={14} />
            {buttonLabel}
          </button>
        </div>
      ) : (
        <div className="ui-dropzone-hero">
          <div className="ui-dropzone-icon">{icon ?? <UploadCloud size={26} />}</div>
          <div className="ui-dropzone-text">
            <strong>{title}</strong>
            {subtitle && <p className="muted">{subtitle}</p>}
          </div>
          {badges && badges.length > 0 && (
            <div className="ui-dropzone-badges">
              {badges.map((b) => (
                <span key={b} className="ui-pill-tag">
                  {b}
                </span>
              ))}
            </div>
          )}
          <button
            type="button"
            className="ui-btn ui-btn-primary ui-btn-md"
            onClick={(e) => {
              e.stopPropagation();
              inputRef.current?.click();
            }}
          >
            <UploadCloud size={15} />
            {buttonLabel}
          </button>
        </div>
      )}
    </div>
  );
}
