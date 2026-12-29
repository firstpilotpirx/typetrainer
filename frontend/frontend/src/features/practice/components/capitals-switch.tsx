interface CapitalsSwitchProps {
  readonly isOn: boolean;
  readonly width: "w-8.5" | "w-9 px-0.75";
  readonly onChange: (isOn: boolean) => void;
}

/** Turns capital letters on and off. */
export function CapitalsSwitch({ isOn, width, onChange }: CapitalsSwitchProps) {
  return (
    <label className="flex cursor-pointer items-center gap-2">
      Capitals
      <input
        type="checkbox"
        role="switch"
        className="peer sr-only"
        checked={isOn}
        onChange={(event) => {
          onChange(event.currentTarget.checked);
        }}
      />
      <span
        aria-hidden="true"
        className={`flex h-5 rounded-pill bg-border p-0.5 peer-checked:justify-end peer-checked:bg-accent peer-focus-visible:outline-2 peer-focus-visible:outline-offset-2 peer-focus-visible:outline-accent ${width}`}
      >
        <span className={`size-4 rounded-pill ${isOn ? "bg-knob" : "bg-surface shadow-option"}`} />
      </span>
    </label>
  );
}
