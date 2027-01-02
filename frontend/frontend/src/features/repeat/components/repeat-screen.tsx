import type { MistakePracticeResponse, MistakeWishRequest } from "../../../shared/api";
import { KINDS } from "../../../shared/kind-name";
import { Button } from "../../../shared/ui/button";
import { OptionRow } from "../../../shared/ui/choice-group";
import { MistakeList } from "./mistake-list";

/** Whose mistakes can be trained, with the name of its button. */
const MISTAKE_KINDS: readonly (readonly [MistakeWishRequest, string])[] = [["all", "All"], ...KINDS];

interface RepeatScreenProps {
  /** Whose worst mistakes the trainer picks. */
  readonly of: MistakeWishRequest;
  /** The mistakes of every kind; nothing until they are known. */
  readonly mistakes: MistakePracticeResponse | undefined;
  readonly onChange: (of: MistakeWishRequest) => void;
  readonly onStart: () => void;
}

/** Practice of the worst mistakes, which the trainer picks, from single keys to words. */
export function RepeatScreen({ of, mistakes, onChange, onStart }: RepeatScreenProps) {
  const list = new Map(Object.entries(mistakes ?? {})).get(of);
  const canStart = list?.state === "found";
  return (
    <div className="mx-auto flex max-w-199 flex-col gap-4 py-8">
      <div>
        <OptionRow label="Which mistakes" options={MISTAKE_KINDS} chosen={of} onChoose={onChange} />
      </div>
      {list !== undefined && <MistakeList list={list} />}
      <div className="flex flex-wrap items-center gap-3">
        <Button look="main" disabled={!canStart} onClick={onStart}>
          Start
        </Button>
        {canStart && (
          <p className="text-text-muted">
            Each mistake goes from keys to words. A line with few mistakes opens the next step.
          </p>
        )}
      </div>
    </div>
  );
}
