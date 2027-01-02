import { useCallback, useState } from "react";
import type { PeriodRequest } from "../../../shared/api";
import { loadWeakLine, loadWeakProgress } from "../data";
import { type PickedSpot, type StatisticsChoice, WEAK_KINDS, type WeakKind } from "../model";
import { useCounted } from "./use-counted";

/** The weak spots of a period, the shown kind of them and the picked one, at the beginning those of `first`. */
export function useWeakProgress(
  isOpen: boolean,
  period: PeriodRequest,
  first: Pick<StatisticsChoice, "weakKind" | "weakSpot">,
) {
  const [kind, setKind] = useState<WeakKind>(WEAK_KINDS.find(({ what }) => what === first.weakKind) ?? WEAK_KINDS[0]);
  const [spot, setSpot] = useState<PickedSpot | undefined>(first.weakSpot);
  const answer = useCounted(
    isOpen,
    useCallback(() => loadWeakProgress(period), [period]),
  );
  const name = spot?.name ?? "";
  const line = useCounted(
    isOpen && spot !== undefined,
    useCallback(() => loadWeakLine(period, { what: kind.what, name }), [period, kind, name]),
  );
  const isOfSpot = line.counted?.spot.what === spot?.what && line.counted?.spot.name === spot?.name;
  return {
    ...answer,
    kind,
    setKind: (next: WeakKind) => {
      setKind(next);
      setSpot(undefined);
    },
    spot,
    setSpot,
    /** The line of the picked spot; the one before it is gone. */
    line: isOfSpot ? line.counted : undefined,
    hasLineFailed: line.hasFailed,
  };
}

export type WeakProgress = Readonly<ReturnType<typeof useWeakProgress>>;
