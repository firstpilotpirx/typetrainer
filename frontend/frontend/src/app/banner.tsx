import type { ReactNode } from "react";

interface BannerProps {
  readonly title: string;
  readonly children?: ReactNode;
}

/** A message above the screen; it hides nothing below it. */
export function Banner({ title, children }: BannerProps) {
  return (
    <div role="alert" className="border-b border-warning bg-warning-soft px-4 py-2">
      <span className="font-semibold">{title}</span> {children}
    </div>
  );
}
