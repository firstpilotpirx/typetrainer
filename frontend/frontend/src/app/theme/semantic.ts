import type { PrimitiveName } from "./primitive";

interface LightAndDark {
  readonly light: PrimitiveName;
  readonly dark: PrimitiveName;
}

/** The colours by what they mean, on a light and on a dark screen. */
export const semantic = {
  background: { light: "white", dark: "gray950" },
  surface: { light: "white", dark: "gray850" },
  "surface-hover": { light: "gray50", dark: "gray800" },
  chosen: { light: "gray150", dark: "gray825" },
  border: { light: "gray200", dark: "gray800" },
  text: { light: "gray900", dark: "gray100" },
  "text-muted": { light: "gray600", dark: "gray400" },
  accent: { light: "blue500", dark: "blue400" },
  "on-accent": { light: "white", dark: "gray950" },
  knob: { light: "white", dark: "white" },
  "accent-soft": { light: "blue50", dark: "blue950" },
  danger: { light: "red500", dark: "red400" },
  "danger-soft": { light: "red100", dark: "red950" },
  warning: { light: "orange500", dark: "orange400" },
  "warning-soft": { light: "orange50", dark: "orange950" },
  "shade-near": { light: "shade6", dark: "shade40" },
  // The agreed pictures give a chosen option the same faint shadow on both screens.
  "shade-soft": { light: "shade6", dark: "shade6" },
  "shade-far": { light: "shade6", dark: "shade35" },
} as const satisfies Readonly<Record<string, LightAndDark>>;
