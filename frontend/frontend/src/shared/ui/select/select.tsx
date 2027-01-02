const ICON = 14;

interface SelectProps<Id extends string> {
  /** What is chosen, for a screen reader. */
  readonly label: string;
  /** The name of each group with the id and the name of its options. */
  readonly groups: readonly (readonly [string, readonly (readonly [Id, string])[]])[];
  readonly chosen: Id;
  readonly onChoose: (id: Id) => void;
}

/** One choice of many named options in the grouped list of the browser. */
export function Select<Id extends string>({ label, groups, chosen, onChoose }: SelectProps<Id>) {
  return (
    <div className="relative flex items-center">
      <select
        aria-label={label}
        value={chosen}
        className="cursor-pointer rounded-control border border-border bg-surface"
        style={{ appearance: "none", width: "9rem", padding: "0.375rem 2rem 0.375rem 0.625rem" }}
        onChange={({ currentTarget }) => {
          const picked = groups.flatMap(([, options]) => options).find(([id]) => id === currentTarget.value);
          if (picked !== undefined) onChoose(picked[0]);
        }}
      >
        {groups.map(([group, options]) => (
          <optgroup key={group} label={group}>
            {options.map(([id, name]) => (
              <option key={id} value={id}>
                {name}
              </option>
            ))}
          </optgroup>
        ))}
      </select>
      <svg
        aria-hidden="true"
        viewBox="0 0 24 24"
        width={ICON}
        height={ICON}
        fill="none"
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
        className="absolute stroke-text-muted"
        style={{ right: "0.6875rem", pointerEvents: "none" }}
      >
        <path d="M6 9l6 6 6-6" />
      </svg>
    </div>
  );
}
