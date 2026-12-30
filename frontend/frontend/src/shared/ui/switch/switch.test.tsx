import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { Switch } from "./switch";

it("has a name and tells a change", async () => {
  const onChange = vi.fn<(isOn: boolean) => void>();
  render(
    <Switch
      label="Capitals"
      isOn={false}
      onChange={(event) => {
        onChange(event.currentTarget.checked);
      }}
    />,
  );
  expect(screen.getByRole("switch", { name: "Capitals" })).not.toBeChecked();

  await userEvent.click(screen.getByText("Capitals"));

  expect(onChange).toHaveBeenCalledExactlyOnceWith(true);
});
