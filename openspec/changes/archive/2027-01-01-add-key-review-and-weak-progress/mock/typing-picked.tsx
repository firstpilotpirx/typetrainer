import { combinations } from "./statistics-data";
import { Typing } from "./typing-screen";

export default function Mock() {
  return <Typing firstMeasure="accuracy" firstSpot={combinations.find(({ name }) => name === "th")} />;
}
