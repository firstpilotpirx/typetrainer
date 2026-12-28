import type { ReactNode } from "react";

interface ButtonProps {
  readonly children: ReactNode;
  readonly onClick: () => void;
}

/** A large button. */
export function Button({ children, onClick }: ButtonProps) {
  return (
    <button
      type="button"
      className="flex cursor-pointer items-center gap-1.5 rounded-pill border border-border bg-surface px-5.5 py-2.75 text-large font-semibold shadow-raised hover:bg-surface-hover"
      onClick={onClick}
    >
      {children}
    </button>
  );
}
