import * as SliderPrimitive from "@radix-ui/react-slider";
import { cn } from "../../lib/cn";

type SliderFieldProps = {
  label: string;
  valueLabel?: string;
  value: number;
  min: number;
  max: number;
  step?: number;
  onChange: (value: number) => void;
  className?: string;
};

export function SliderField({
  label,
  valueLabel,
  value,
  min,
  max,
  step = 1,
  onChange,
  className,
}: SliderFieldProps) {
  return (
    <div className={cn("ui-slider-field", className)}>
      <div className="ui-slider-header">
        <span className="ui-field-label">{label}</span>
        <span className="ui-slider-value">{valueLabel ?? value}</span>
      </div>
      <SliderPrimitive.Root
        className="ui-slider-root"
        value={[value]}
        min={min}
        max={max}
        step={step}
        aria-label={label}
        onValueChange={(vals) => {
          if (typeof vals[0] === "number") onChange(vals[0]);
        }}
      >
        <SliderPrimitive.Track className="ui-slider-track">
          <SliderPrimitive.Range className="ui-slider-range" />
        </SliderPrimitive.Track>
        <SliderPrimitive.Thumb className="ui-slider-thumb" />
      </SliderPrimitive.Root>
    </div>
  );
}
