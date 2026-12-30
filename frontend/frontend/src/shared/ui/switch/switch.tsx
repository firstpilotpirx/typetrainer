import type { ChangeEventHandler } from "react";

interface SwitchProps {
  readonly label: string;
  readonly isOn: boolean;
  readonly onChange: ChangeEventHandler<HTMLInputElement>;
}

/** Turns one thing on and off. */
export function Switch({ label, isOn, onChange }: SwitchProps) {
  return (
    <label className="flex cursor-pointer items-center gap-2">
      {label}
      <input type="checkbox" role="switch" className="peer sr-only" checked={isOn} onChange={onChange} />
      <span
        aria-hidden="true"
        className="flex h-5 w-9 rounded-pill bg-border py-0.5 pr-0.25 pl-0.75 peer-checked:justify-end peer-checked:bg-accent peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-accent"
      >
        <span className="size-4 rounded-pill bg-surface shadow-option" />
      </span>
    </label>
  );
}
