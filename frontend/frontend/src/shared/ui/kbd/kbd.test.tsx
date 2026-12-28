import { render, screen } from "@testing-library/react";
import { expect, it } from "vitest";
import { Kbd } from "./kbd";

it("shows the name of a key as a key", () => {
  render(<Kbd>Tab</Kbd>);

  expect(screen.getByText("Tab").tagName).toBe("KBD");
});
