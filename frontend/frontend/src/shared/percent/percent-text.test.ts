import { expect, it } from "vitest";
import { percentText } from "./percent-text";

it("shows a share as whole percents", () => {
  expect(percentText(83_600)).toBe("84 %");
  expect(percentText(100_000)).toBe("100 %");
});
