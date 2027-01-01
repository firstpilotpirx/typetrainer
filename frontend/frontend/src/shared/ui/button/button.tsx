import type { ReactNode } from "react";

interface ButtonProps {
  readonly children: ReactNode;
  /** The main button of a screen has the colour of the page; a small one belongs to a part of the screen, "back" leaves it. */
  readonly look: "main" | "plain" | "small" | "back";
  readonly disabled?: boolean;
  readonly onClick: () => void;
}

const LARGE = "border px-5.5 py-2.75 text-large font-semibold shadow-raised";
const SMALL = "w-fit border px-3 py-1 text-small font-semibold hover:bg-surface-hover";

function classesOf(look: ButtonProps["look"]): string {
  if (look === "small") return `${SMALL} border-transparent`;
  if (look === "back") return `${SMALL} border-border bg-surface shadow-raised`;
  if (look === "plain") return `${LARGE} border-border bg-surface hover:bg-surface-hover`;
  return `${LARGE} border-transparent bg-accent text-on-accent`;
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
