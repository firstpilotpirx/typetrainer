import type { MistakesResponse, PracticeKindRequest, PracticeResponse } from "../../../shared/api";
import type { PracticeChoice } from "../model";
import { KindAndGroup } from "./kind-and-group";
import { MistakePractice } from "./mistake-practice";
import { RandomPractice } from "./random-practice";

interface PracticeScreenProps {
  readonly choice: PracticeChoice;
  /** What can be chosen; nothing until it is known. */
  readonly groups: PracticeResponse | undefined;
  /** The worst mistakes of every group; nothing until they are known. */
  readonly mistakes: MistakesResponse | undefined;
  readonly onChange: (choice: PracticeChoice) => void;
  readonly onStart: () => void;
}

/** The groups of one kind; none until they are known. */
function ofKind<Group>(
  kinds: Readonly<Record<PracticeKindRequest, readonly Group[]>> | undefined,
  what: PracticeKindRequest,
): readonly Group[] {
  return new Map(Object.entries(kinds ?? {})).get(what) ?? [];
}

/** What to train: a kind, one of its groups, and single items of the group or the user's mistakes in it. */
export function PracticeScreen({ choice, groups, mistakes, onChange, onStart }: PracticeScreenProps) {
  const { what, by } = choice;
  const offered = ofKind(groups, what);
  const isChosen = ({ id }: { readonly id: string }) => id === choice.group;
  return (
    <div className={`mx-auto flex flex-col gap-4 py-8 ${by === "random" ? "max-w-215" : "max-w-199"}`}>
      <KindAndGroup choice={choice} offered={offered} onChange={onChange} />
      {by === "random" ? (
        <RandomPractice choice={choice} group={offered.find(isChosen)} onChange={onChange} onStart={onStart} />
      ) : (
        <MistakePractice mistakes={ofKind(mistakes, what).find(isChosen)?.mistakes} onStart={onStart} />
      )}
    </div>
  );
}
