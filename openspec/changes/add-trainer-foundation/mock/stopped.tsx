import { StartPage } from "./start-page";

/** The start page after the trainer stopped. */
export default function Stopped() {
  return <StartPage running={false} />;
}
