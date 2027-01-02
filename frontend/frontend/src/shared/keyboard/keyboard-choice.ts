import type { ChangePageSettingsRequest, KeyboardResponse, LayoutRequest } from "../api";

/** The keyboard and the layout of the user. */
export interface ChosenKeyboard {
  readonly keyboard: KeyboardResponse;
  readonly layout: LayoutRequest;
}

/** The same and what happens when they choose another one. */
export interface KeyboardChoice extends ChosenKeyboard {
  /** Takes only what the user changed. */
  readonly onChoose: (change: Pick<ChangePageSettingsRequest, "keyboard" | "layout">) => void;
}
