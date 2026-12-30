import { useState } from "react";
import type { StatisticsResponse } from "../../../shared/api";
import { OptionRow } from "../../../shared/ui/choice-group";
import { LENGTHS, ofLength, type PickedSpot } from "../model";
import { SpotTable } from "./spot-table";

interface SpotTablesProps {
  readonly statistics: StatisticsResponse;
  readonly picked: PickedSpot | undefined;
  readonly onPick: (spot: PickedSpot) => void;
}

/** Every letter, combination and word with enough samples. */
export function SpotTables({ statistics, ...choice }: SpotTablesProps) {
  const [length, setLength] = useState("");
  const { letters, combinations, words } = statistics;
  return (
    <div className="grid items-start gap-6 lg:grid-cols-3">
      <SpotTable title="Letters" what="letters" column="Letter" table={letters} {...choice} />
      <SpotTable
        title="Combinations"
        what="combinations"
        column="Letters"
        table={ofLength(combinations, length)}
        {...choice}
      >
        <OptionRow label="Length of a combination" options={LENGTHS} chosen={length} onChoose={setLength} />
      </SpotTable>
      <SpotTable title="Words" what="words" column="Word" table={words} {...choice} />
    </div>
  );
}
