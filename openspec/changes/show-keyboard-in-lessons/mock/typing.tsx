import { Screen } from "./screen";

/** While typing: "r" is held and right, "x" is held and wrong, "d" is next. */
export default function Typing() {
  return <Screen typed={8} start="standard" startLayout="qwerty" startHeld={[["r", true], ["x", false]]} />;
}
