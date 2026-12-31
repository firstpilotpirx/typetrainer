import { AppBar } from "@kit/ui";
import type { ReactNode } from "react";

const places = [
  { id: "test", label: "Test" },
  { id: "practice", label: "Practice" },
  { id: "statistics", label: "Statistics" },
];

export function stay() {
  return undefined;
}

export const options = (labels: readonly string[]) => labels.map((label) => ({ value: label, label }));

export function Frame({ children }: { readonly children: ReactNode }) {
  return (
    <div className="bg-background text-text">
      <AppBar brand="typetrainer" places={places} current="practice" onCurrentChange={stay} />
      {children}
    </div>
  );
}
