import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { Select } from ".";

const OPTIONS = [
  ["a", "First"],
  ["b", "Second"],
] as const;

it("shows the chosen option and tells another one", async () => {
  const onChoose = vi.fn();
  render(<Select label="Letter" options={OPTIONS} chosen="a" onChoose={onChoose} />);
  const select = screen.getByRole("combobox", { name: "Letter" });
  expect(select).toHaveDisplayValue("First");

  await userEvent.selectOptions(select, "Second");

  expect(onChoose.mock.calls).toEqual([["b"]]);
});
