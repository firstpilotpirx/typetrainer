import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { Select } from ".";

const GROUPS = [
  [
    "Early",
    [
      ["a", "First"],
      ["b", "Second"],
    ],
  ],
  ["Late", [["y", "Last but one"]]],
] as const;

it("shows the chosen option and tells another one", async () => {
  const onChoose = vi.fn();
  render(<Select label="Letter" groups={GROUPS} chosen="a" onChoose={onChoose} />);
  const select = screen.getByRole("combobox", { name: "Letter" });
  expect(select).toHaveDisplayValue("First");

  await userEvent.selectOptions(select, "Last but one");

  expect(onChoose.mock.calls).toEqual([["y"]]);
});

it("shows the options in their groups", () => {
  render(<Select label="Letter" groups={GROUPS} chosen="a" onChoose={vi.fn()} />);

  const optionsOf = (name: string) =>
    within(screen.getByRole("group", { name }))
      .getAllByRole("option")
      .map(({ textContent }) => textContent);

  expect([optionsOf("Early"), optionsOf("Late")]).toEqual([["First", "Second"], ["Last but one"]]);
});
