import { render, screen } from "@testing-library/react";
import { expect, it } from "vitest";
import { Banner } from "./banner";

it("tells what is wrong and what to do", () => {
  render(<Banner title="It stopped.">Start it again.</Banner>);

  expect(screen.getByRole("alert")).toHaveTextContent("It stopped. Start it again.");
});
