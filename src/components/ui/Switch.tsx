import * as SwitchPrimitive from "@radix-ui/react-switch";
import { cn } from "../../lib/cn";

type SwitchRowProps = {
  checked: boolean;
  onCheckedChange: (checked: boolean) => void;
  label: string;
  description?: string;
  className?: string;
};

export function SwitchRow({
  checked,
  onCheckedChange,
  label,
  description,
  className,
}: SwitchRowProps) {
  return (
    <label className={cn("ui-switch-row", className)}>
      <span className="ui-switch-copy">
        <span className="ui-switch-label">{label}</span>
        {description && <small className="muted">{description}</small>}
      </span>
      <SwitchPrimitive.Root
        className="ui-switch"
        checked={checked}
        onCheckedChange={onCheckedChange}
      >
        <SwitchPrimitive.Thumb className="ui-switch-thumb" />
      </SwitchPrimitive.Root>
    </label>
  );
}
