import { useEffect, useId, useRef, useState } from "react";
import { ALLOWED_LENGTHS, parseLength } from "../model";

interface LengthFieldProps {
  /** The present length, in seconds. */
  readonly seconds: number;
  readonly onChoose: (seconds: number) => void;
  readonly onClose: () => void;
}

/** The field's value: it is read when the user confirms it. */
function useLengthEntry({ onChoose, onClose }: Pick<LengthFieldProps, "onChoose" | "onClose">) {
  const [wrong, setWrong] = useState(false);
  const field = useRef<HTMLInputElement>(null);
  useEffect(() => {
    field.current?.focus();
    field.current?.select();
  }, []);
  const confirm = () => {
    const chosen = parseLength(field.current?.value ?? "");
    setWrong(chosen === undefined);
    if (chosen === undefined) return;
    onClose();
    onChoose(chosen);
  };
  const change = () => {
    setWrong(false);
  };
  return { field, wrong, confirm, change };
}

/** Takes a length of the user's own: Enter confirms it, Escape or leaving the field gives it up. */
export function LengthField({ seconds, onChoose, onClose }: LengthFieldProps) {
  const { field, wrong, confirm, change } = useLengthEntry({ onChoose, onClose });
  const wrongId = useId();
  return (
    <div className="flex items-center gap-1 text-small font-medium text-text-muted">
      {wrong && (
        <span id={wrongId} role="alert" className="mr-1 text-danger">
          {ALLOWED_LENGTHS}
        </span>
      )}
      <label className="flex items-center gap-1">
        Seconds
        <input
          ref={field}
          type="text"
          inputMode="numeric"
          autoComplete="off"
          defaultValue={seconds}
          aria-invalid={wrong}
          aria-describedby={wrong ? wrongId : undefined}
          className="h-7 w-20.5 rounded-control border border-accent bg-background px-1.75 text-text outline-none"
          onChange={change}
          onKeyDown={({ key }) => {
            if (key === "Enter") confirm();
            if (key === "Escape") onClose();
          }}
          onBlur={onClose}
        />
      </label>
      Enter
    </div>
  );
}
