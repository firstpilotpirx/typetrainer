import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, it, vi } from "vitest";
import { LengthChoice } from "./length-choice";

function show(seconds = 60) {
  const onChoose = vi.fn();
  render(<LengthChoice seconds={seconds} onChoose={onChoose} />);
  return onChoose;
}

async function openField(name = "Custom") {
  await userEvent.click(screen.getByRole("radio", { name }));
  return screen.getByRole("textbox", { name: "Seconds" });
}

it("offers the six lengths and Custom", async () => {
  const onChoose = show();

  expect(screen.getAllByRole("radio").map((radio) => radio.parentElement?.textContent)).toEqual([
    "30 s",
    "1 min",
    "2 min",
    "3 min",
    "4 min",
    "5 min",
    "Custom",
  ]);
  expect(screen.getByRole("radio", { name: "1 min" })).toBeChecked();
  await userEvent.click(screen.getByRole("radio", { name: "5 min" }));
  expect(onChoose).toHaveBeenCalledExactlyOnceWith(300);
});

it("takes a length of the user and gives the keyboard back", async () => {
  const onChoose = show();
  const field = await openField();
  expect(field).toHaveFocus();
  expect(field).toHaveValue("60");
  expect(onChoose).not.toHaveBeenCalled();

  await userEvent.keyboard("90{Enter}");

  expect(onChoose).toHaveBeenCalledExactlyOnceWith(90);
  expect(screen.queryByRole("textbox")).toBeNull();
  expect(document.body).toHaveFocus();
});

it("shows the length of the user on the button and opens the field again", async () => {
  show(90);

  expect(screen.getByRole("radio", { name: "1:30" })).toBeChecked();
  expect(await openField("1:30")).toHaveValue("90");
});

it("names the allowed lengths beside a wrong one and keeps the length", async () => {
  const onChoose = show();
  const field = await openField();

  await userEvent.keyboard("5{Enter}");

  expect(screen.getByRole("alert")).toHaveTextContent("10 to 300 seconds");
  expect(field).toBeInvalid();
  expect(field).toHaveAccessibleDescription("10 to 300 seconds");
  expect(field).toHaveFocus();
  expect(onChoose).not.toHaveBeenCalled();
  await userEvent.keyboard("0");
  expect(screen.queryByRole("alert")).toBeNull();
});

it.each(["{Escape}", "{Tab}"])("%s closes the field without a change", async (key) => {
  const onChoose = show();
  await openField();

  await userEvent.keyboard(`90${key}`);

  expect(screen.queryByRole("textbox")).toBeNull();
  expect(onChoose).not.toHaveBeenCalled();
});
