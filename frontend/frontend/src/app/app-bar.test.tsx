import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { AppBar } from "./app-bar";

const places = [
  { id: "test", label: "Test" },
  { id: "other", label: "Other" },
];

it("marks the open place", () => {
  render(<AppBar places={places} current="test" />);

  expect(screen.getByRole("button", { name: "Test" })).toHaveAttribute("aria-current", "page");
  expect(screen.getByRole("button", { name: "Other" })).not.toHaveAttribute("aria-current");
});

it("tells which place the user opens", async () => {
  const onOpen = vi.fn();
  render(<AppBar places={places} current="test" onOpen={onOpen} />);

  await userEvent.click(screen.getByRole("button", { name: "Other" }));

  expect(onOpen).toHaveBeenCalledExactlyOnceWith("other");
});
