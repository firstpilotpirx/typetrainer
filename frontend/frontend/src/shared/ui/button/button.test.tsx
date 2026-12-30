import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { Button } from ".";

it("tells a click, but not while it is switched off", async () => {
  const onClick = vi.fn();
  const { rerender } = render(
    <Button look="main" onClick={onClick}>
      Go
    </Button>,
  );
  await userEvent.click(screen.getByRole("button", { name: "Go" }));
  expect(onClick).toHaveBeenCalledOnce();

  rerender(
    <Button look="main" disabled onClick={onClick}>
      Go
    </Button>,
  );
  await userEvent.click(screen.getByRole("button", { name: "Go" }));
  expect(onClick).toHaveBeenCalledOnce();
});
