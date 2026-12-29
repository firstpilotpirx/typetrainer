interface KbdProps {
  /** The name of the key. */
  readonly children: string;
}

/** A key of the keyboard. */
export function Kbd({ children }: KbdProps) {
  return (
    <kbd className="rounded-control border border-b-2 border-border bg-surface px-1.5 font-code text-small text-text">
      {children}
    </kbd>
  );
}
