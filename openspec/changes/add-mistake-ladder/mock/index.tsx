import { useState } from "react";
import { Choice } from "./choice";
import { Results } from "./results";
import { Typing } from "./typing";

/** The three screens one after another: Start opens the text, a click on the text its results. */
export default function Ladder() {
  const [screen, setScreen] = useState("choice");
  if (screen === "choice") return <Choice onStart={() => { setScreen("typing"); }} />;
  if (screen === "typing") return <Typing onEnd={() => { setScreen("results"); }} />;
  return <Results onAgain={() => { setScreen("choice"); }} />;
}
