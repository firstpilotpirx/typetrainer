import { AppBar } from "@kit/ui";
import type { ReactNode } from "react";

const places = ["Test", "Courses", "Repeat", "Statistics"].map((label) => ({ id: label, label }));

export function stay() {
  return undefined;
}

export function Frame({ place = "Courses", children }: { readonly place?: string; readonly children: ReactNode }) {
  return (
    <div className="bg-background text-text">
      <AppBar brand="typetrainer" places={places} current={place} onCurrentChange={stay} />
      {children}
    </div>
  );
}
