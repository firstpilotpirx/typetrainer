import type { ReactNode } from "react";

interface ButtonProps {
  readonly children: ReactNode;
  /** The main button of a screen has the colour of the page; a small one stands closer to its text. */
  readonly look: "main" | "small" | "plain";
  readonly disabled?: boolean;
  readonly onClick: () => void;
}

const LARGE = "border px-5.5 py-2.75 text-large font-semibold shadow-raised";
const SMALL = "px-5 py-1.75 text-button font-medium";

function classesOf(look: ButtonProps["look"]): string {
  if (look === "plain") return `${LARGE} border-border bg-surface hover:bg-surface-hover`;
  return `${look === "main" ? LARGE : SMALL} border-transparent bg-accent text-on-accent`;
}

/** A button of a screen. */
export function Button({ children, look, disabled, onClick }: ButtonProps) {
  return (
    <button
      type="button"
      disabled={disabled}
      className={`flex cursor-pointer items-center gap-1.5 rounded-pill disabled:cursor-default disabled:opacity-40 ${classesOf(look)}`}
      onClick={onClick}
    >
      {children}
    </button>
  );
}
