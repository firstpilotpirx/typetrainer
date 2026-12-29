import type { PracticeGroupResponse } from "../../../shared/api";
import { chooseGroup, chooseKind, groupLabel, hasCapitals, KINDS, type PracticeChoice, WAYS } from "../model";
import { CapitalsSwitch } from "./capitals-switch";
import { OptionRow } from "./option-row";

interface KindAndGroupProps {
  readonly choice: PracticeChoice;
  /** The groups of the chosen kind. */
  readonly offered: readonly PracticeGroupResponse[];
  readonly onChange: (choice: PracticeChoice) => void;
}

/** Each way has the look of its own agreed picture. */
const LOOKS = {
  random: { options: "flat", gap: "gap-3", toggle: "w-8.5" },
  mistakes: { options: "tall", gap: "gap-4", toggle: "w-9 px-0.75" },
} as const;
const ROW = "flex flex-wrap items-center justify-between gap-3";

function KindRow({ choice, onChange }: Omit<KindAndGroupProps, "offered">) {
  const { what, capitals } = choice;
  return (
    <div className={ROW}>
      <OptionRow
        label="What to train"
        look={LOOKS[choice.by].options}
        options={KINDS}
        chosen={what}
        onChoose={(kind) => {
          onChange(chooseKind(choice, kind));
        }}
      />
      {hasCapitals(what) && (
        <CapitalsSwitch
          isOn={capitals}
          width={LOOKS[choice.by].toggle}
          onChange={(isOn) => {
            onChange({ ...choice, capitals: isOn });
          }}
        />
      )}
    </div>
  );
}

function GroupRow({ choice, offered, onChange }: KindAndGroupProps) {
  return (
    <div className={ROW}>
      <OptionRow
        label="Group"
        look={LOOKS[choice.by].options}
        options={offered.map(({ id }) => [id, groupLabel(choice.what, id)])}
        chosen={choice.group}
        onChoose={(id) => {
          onChange(chooseGroup(choice, id));
        }}
      />
      <OptionRow
        label="How to pick"
        look={LOOKS[choice.by].options}
        options={WAYS}
        chosen={choice.by}
        onChoose={(by) => {
          onChange({ ...choice, by });
        }}
      />
    </div>
  );
}

/** The kind of practice, its group, and who picks from it. */
export function KindAndGroup({ choice, offered, onChange }: KindAndGroupProps) {
  return (
    <div className={`flex flex-col ${LOOKS[choice.by].gap}`}>
      <KindRow choice={choice} onChange={onChange} />
      {offered.length > 0 && <GroupRow choice={choice} offered={offered} onChange={onChange} />}
    </div>
  );
}
