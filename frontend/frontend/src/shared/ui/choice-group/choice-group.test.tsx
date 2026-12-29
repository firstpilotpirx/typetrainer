import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { ChoiceGroup, ChoiceOption } from ".";

it("names the group, marks the chosen option and tells a new choice", async () => {
  const onChange = vi.fn();
  render(
    <ChoiceGroup label="Size">
      <ChoiceOption group="size" look="flat" label="Small" checked onChange={vi.fn()} />
      <ChoiceOption group="size" look="flat" label="Large" checked={false} onChange={onChange} />
    </ChoiceGroup>,
  );

  expect(screen.getByRole("radiogroup", { name: "Size" })).toBeVisible();
  expect(screen.getByRole("radio", { name: "Small" })).toBeChecked();
  await userEvent.click(screen.getByRole("radio", { name: "Large" }));
  expect(onChange).toHaveBeenCalledOnce();
});
