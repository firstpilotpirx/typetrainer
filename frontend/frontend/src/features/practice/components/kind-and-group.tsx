import type { PracticeGroupResponse } from "../../../shared/api";
import { OptionRow } from "../../../shared/ui/choice-group";
import { Switch } from "../../../shared/ui/switch";
import { chooseGroup, chooseKind, groupLabel, hasCapitals, KINDS, type PracticeChoice, WAYS } from "../model";

interface KindAndGroupProps {
  readonly choice: PracticeChoice;
  /** The groups of the chosen kind. */
  readonly offered: readonly PracticeGroupResponse[];
  readonly onChange: (choice: PracticeChoice) => void;
}

const ROW = "flex flex-wrap items-center justify-between gap-3";

function KindRow({ choice, onChange }: Omit<KindAndGroupProps, "offered">) {
  const { what, capitals } = choice;
  return (
    <div className={ROW}>
      <OptionRow
        label="What to train"
        options={KINDS}
        chosen={what}
        onChoose={(kind) => {
          onChange(chooseKind(choice, kind));
        }}
      />
      {hasCapitals(what) && (
        <Switch
          label="Capitals"
          isOn={capitals}
          onChange={({ currentTarget }) => {
            onChange({ ...choice, capitals: currentTarget.checked });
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
        options={offered.map(({ id }) => [id, groupLabel(choice.what, id)])}
        chosen={choice.group}
        onChoose={(id) => {
          onChange(chooseGroup(choice, id));
        }}
      />
      <OptionRow
        label="How to pick"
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
    <div className="flex flex-col gap-4">
      <KindRow choice={choice} onChange={onChange} />
      {offered.length > 0 && <GroupRow choice={choice} offered={offered} onChange={onChange} />}
    </div>
  );
}
