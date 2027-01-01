interface SpotButtonProps {
  readonly name: string;
  readonly isPicked: boolean;
  readonly onPick: () => void;
}

/** A letter, combination or word in a table; a click shows its progress. */
export function SpotButton({ name, isPicked, onPick }: SpotButtonProps) {
  return (
    <button
      type="button"
      aria-pressed={isPicked}
      className={`block cursor-pointer font-code text-tile font-semibold hover:text-accent ${isPicked ? "text-accent" : ""}`}
      onClick={onPick}
    >
      {name}
    </button>
  );
}
