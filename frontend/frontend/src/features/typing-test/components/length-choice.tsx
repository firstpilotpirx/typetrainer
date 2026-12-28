import { TEST_LENGTHS, type TestSeconds } from "../model";

interface LengthChoiceProps {
  readonly seconds: TestSeconds;
  readonly onChoose: (seconds: TestSeconds) => void;
}

/** How long the next test lasts; the arrow keys move the choice. */
export function LengthChoice({ seconds, onChoose }: LengthChoiceProps) {
  return (
    <div
      role="radiogroup"
      aria-label="Length of the test"
      className="flex gap-0.5 rounded-control border border-border bg-background p-0.5"
    >
      {TEST_LENGTHS.map((length) => (
        <label
          key={length}
          className="cursor-pointer rounded-control px-3 py-1 text-small font-medium text-text-muted has-checked:bg-surface has-checked:text-text has-checked:shadow-raised has-focus-visible:outline-2 has-focus-visible:outline-accent"
        >
          <input
            type="radio"
            name="test-length"
            className="sr-only"
            checked={length === seconds}
            onChange={(event) => {
              // The next key is a letter of the test, not a move of the choice.
              event.currentTarget.blur();
              onChoose(length);
            }}
          />
          {length} s
        </label>
      ))}
    </div>
  );
}
