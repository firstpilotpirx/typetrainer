import type { MixedUpPairResponse } from "../../../shared/api";
import { ENTER_SIGN } from "../../../shared/enter-sign";

/** The letters that are easier to read by a name. */
const NAMES: ReadonlyMap<string, string> = new Map([
  [" ", "space"],
  [ENTER_SIGN, "Enter"],
]);
const shown = (letter: string) => NAMES.get(letter) ?? letter;

interface MixedUpProps {
  readonly pairs: readonly MixedUpPairResponse[];
}

/** The letters typed for other ones, the most frequent first. */
export function MixedUp({ pairs }: MixedUpProps) {
  return (
    <section className="flex flex-col gap-3">
      <h2 className="text-tile font-semibold">Mixed up</h2>
      <ul aria-label="Mixed up" className="flex flex-wrap gap-3">
        {pairs.map(({ expected, typed, times }) => (
          <li
            key={`${expected} ${typed}`}
            className="flex items-baseline gap-4 rounded-card border border-border bg-surface px-5 py-3"
          >
            <span className="font-code text-pair font-semibold">
              {shown(expected)}
              <span className="font-normal text-text-muted"> → </span>
              <span className="text-danger">{shown(typed)}</span>
            </span>
            <span className="text-small text-text-muted">{times === 1 ? "1 time" : `${String(times)} times`}</span>
          </li>
        ))}
      </ul>
    </section>
  );
}
