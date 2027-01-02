import type { ChangePageSettingsRequest, KeyboardRequest, LayoutRequest } from "../api";

/** The keyboard and the layout of the user. */
export interface ChosenKeyboard {
  readonly keyboard: KeyboardRequest;
  readonly layout: LayoutRequest;
}

/** The same and what happens when they choose another one. */
export interface KeyboardChoice extends ChosenKeyboard {
  /** Takes only what the user changed. */
  readonly onChoose: (change: Pick<ChangePageSettingsRequest, "keyboard" | "layout">) => void;
}
