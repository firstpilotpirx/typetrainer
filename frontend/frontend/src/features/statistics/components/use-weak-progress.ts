import { useCallback, useState } from "react";
import type { PeriodRequest } from "../../../shared/api";
import { loadWeakLine, loadWeakProgress } from "../data";
import { type PickedSpot, WEAK_KINDS, type WeakKind } from "../model";
import { useCounted } from "./use-counted";

/** The weak spots of a period, the shown kind of them and the picked one. */
export function useWeakProgress(isOpen: boolean, period: PeriodRequest) {
  const [kind, setKind] = useState<WeakKind>(WEAK_KINDS[0]);
  const [spot, setSpot] = useState<PickedSpot>();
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
