interface Place {
  readonly id: string;
  readonly label: string;
}

interface AppBarProps {
  readonly places: readonly Place[];
  /** The id of the open place. */
  readonly current: string;
  readonly onOpen?: (id: string) => void;
}

function lookOf(isCurrent: boolean): string {
  return isCurrent ? "bg-accent-soft text-accent" : "text-text-muted hover:bg-surface-hover";
}

/** The name of the program and its places. */
export function AppBar({ places, current, onOpen }: AppBarProps) {
  return (
    <header className="flex items-center gap-4 border-b border-border bg-surface px-4 py-2">
      <span className="text-large font-semibold">typetrainer</span>
      <nav aria-label="Places">
        <ul className="flex gap-1">
          {places.map(({ id, label }) => (
            <li key={id}>
              <button
                type="button"
                aria-current={id === current ? "page" : undefined}
                className={`block cursor-pointer rounded-pill px-3 py-1 font-medium ${lookOf(id === current)}`}
                onClick={() => {
                  onOpen?.(id);
                }}
              >
                {label}
              </button>
            </li>
          ))}
        </ul>
      </nav>
    </header>
  );
}
