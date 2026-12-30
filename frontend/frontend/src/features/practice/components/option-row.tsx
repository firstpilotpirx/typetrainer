import { ChoiceGroup, ChoiceOption } from "../../../shared/ui/choice-group";

interface OptionRowProps<Id extends string> {
  readonly label: string;
  /** The id and the name of each option. */
  readonly options: readonly (readonly [Id, string])[];
  readonly chosen: string;
  readonly onChoose: (id: Id) => void;
}

/** One choice of the kind or of the group. */
export function OptionRow<Id extends string>({ label, options, chosen, onChoose }: OptionRowProps<Id>) {
  return (
    <ChoiceGroup label={label}>
      {options.map(([id, name]) => (
        <ChoiceOption
          key={id}
          group={label}
          look="tall"
          label={name}
          checked={id === chosen}
          onChange={() => {
            onChoose(id);
          }}
        />
      ))}
    </ChoiceGroup>
  );
}
