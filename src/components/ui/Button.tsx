import type { ButtonHTMLAttributes } from "react";
import { cva, type VariantProps } from "class-variance-authority";
import { cn } from "../../lib/cn";

const buttonVariants = cva("ui-btn", {
  variants: {
    variant: {
      primary: "ui-btn-primary",
      secondary: "ui-btn-secondary",
      outline: "ui-btn-outline",
      ghost: "ui-btn-ghost",
      destructive: "ui-btn-destructive",
    },
    size: {
      sm: "ui-btn-sm",
      md: "ui-btn-md",
      lg: "ui-btn-lg",
      icon: "ui-btn-icon",
    },
  },
  defaultVariants: {
    variant: "outline",
    size: "md",
  },
});

export type ButtonProps = ButtonHTMLAttributes<HTMLButtonElement> &
  VariantProps<typeof buttonVariants>;

export function Button({
  className,
  variant,
  size,
  type = "button",
  ...props
}: ButtonProps) {
  return (
    <button
      type={type}
      className={cn(buttonVariants({ variant, size }), className)}
      {...props}
    />
  );
}
