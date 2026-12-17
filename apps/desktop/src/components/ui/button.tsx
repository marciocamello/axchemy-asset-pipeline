import * as React from "react"
import { cva, type VariantProps } from "class-variance-authority"
import { cn } from "@/lib/utils"
import { Slot } from "radix-ui"

const buttonVariants = cva(
  "group/button inline-flex shrink-0 items-center justify-center rounded-lg border border-transparent bg-clip-padding text-sm font-medium whitespace-nowrap transition-all outline-none select-none focus-visible:border-ring focus-visible:ring-3 focus-visible:ring-ring/50 active:not-aria-[haspopup]:translate-y-px disabled:pointer-events-none disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-3 aria-invalid:ring-destructive/20 dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*='size-'])]:size-4",
  {
    variants: {
      variant: {
        // Botão principal do design: teal com texto escuro
        default:
          "border-ax-accent bg-ax-accent text-ax-accent-ink hover:border-ax-accent-hover hover:bg-ax-accent-hover",
        // Botão secundário do design
        outline:
          "border-ax-control-line bg-ax-control text-ax-text hover:bg-ax-control-hover hover:text-ax-text aria-expanded:bg-ax-control-hover",
        secondary:
          "bg-secondary text-secondary-foreground hover:bg-ax-control-hover",
        ghost:
          "hover:bg-ax-hover hover:text-ax-text aria-expanded:bg-ax-hover",
        destructive:
          "bg-destructive/10 text-destructive hover:bg-destructive/20 focus-visible:border-destructive/40 focus-visible:ring-destructive/20",
        link: "text-ax-link underline-offset-4 hover:underline",
      },
      size: {
        default: "h-10 gap-2 px-4 font-semibold",
        sm: "h-8 gap-1.5 rounded-md px-3 text-[0.8rem] font-semibold [&_svg:not([class*='size-'])]:size-3.5",
        lg: "h-11 gap-2 px-5 font-semibold",
        icon: "size-10",
        "icon-sm": "size-8 rounded-md",
      },
    },
    defaultVariants: {
      variant: "default",
      size: "default",
    },
  }
)

function Button({
  className,
  variant = "default",
  size = "default",
  asChild = false,
  ...props
}: React.ComponentProps<"button"> &
  VariantProps<typeof buttonVariants> & {
    asChild?: boolean
  }) {
  const Comp = asChild ? Slot.Root : "button"

  return (
    <Comp
      data-slot="button"
      data-variant={variant}
      data-size={size}
      className={cn(buttonVariants({ variant, size, className }))}
      {...props}
    />
  )
}

export { Button, buttonVariants }
