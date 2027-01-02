import type { ChangePageSettingsRequest, PageSettingsResponse } from "../api";

/** The keyboard and the layout of the user and what happens when they choose another one. */
export interface KeyboardChoice extends Pick<PageSettingsResponse, "keyboard" | "layout"> {
  /** Takes only what the user changed. */
  readonly onChoose: (change: Pick<ChangePageSettingsRequest, "keyboard" | "layout">) => void;
}
