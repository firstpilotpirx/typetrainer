import type { ChangeEventHandler } from "react";

interface SwitchProps {
  readonly label: string;
  /** The label stands right of the switch. */
  readonly isLabelLast?: boolean;
  readonly isOn: boolean;
  readonly onChange: ChangeEventHandler<HTMLInputElement>;
}

/** Turns one thing on and off. */
export function Switch({ label, isLabelLast = false, isOn, onChange }: SwitchProps) {
  return (
    <label
      className="flex cursor-pointer items-center gap-2"
      style={isLabelLast ? { flexDirection: "row-reverse" } : undefined}
    >
      {label}
      <input type="checkbox" role="switch" className="peer sr-only" checked={isOn} onChange={onChange} />
      <span
        aria-hidden="true"
        className="flex h-5 w-9 items-center rounded-pill border border-border bg-border pl-0.5 peer-checked:justify-end peer-checked:border-accent peer-checked:bg-accent peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-accent"
      >
        <span className="size-4 rounded-pill bg-surface shadow-option" />
      </span>
    </label>
  );
}
