import { AppBar } from "@kit/ui";
import type { ReactNode } from "react";

const places = ["Test", "Courses", "Repeat", "Statistics"].map((label) => ({ id: label, label }));

export function Frame({ children }: { readonly children: ReactNode }) {
  return (
    <div className="bg-background text-text">
      <AppBar brand="typetrainer" places={places} current="Courses" onCurrentChange={() => undefined} />
      {children}
    </div>
  );
}
