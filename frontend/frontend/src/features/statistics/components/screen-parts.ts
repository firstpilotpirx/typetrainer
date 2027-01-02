import { screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";

/** What the tests do on the screen of the statistics and read from it. */
export const choose = (name: string) => userEvent.click(screen.getByRole("radio", { name }));
export const press = async (name: string | RegExp) => userEvent.click(await screen.findByRole("button", { name }));
export const chart = () => screen.getByRole("img");
export const rowsOf = (name: string) =>
  within(screen.getByRole("table", { name }))
    .getAllByRole("row")
    .slice(1)
    .map(({ textContent }) => textContent);
