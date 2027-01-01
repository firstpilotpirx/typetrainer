import { useState } from "react";
import { Courses } from "./courses-screen";
import { LessonResults } from "./lesson-results";
import { LessonTyping } from "./lesson-typing";

/** The screens one after another: a lesson opens its text, a click on the text its results. */
export default function Lessons() {
  const [screen, setScreen] = useState("courses");
  if (screen === "courses") return <Courses onStart={() => { setScreen("typing"); }} />;
  if (screen === "typing") return <LessonTyping onEnd={() => { setScreen("results"); }} />;
  return <LessonResults onNext={() => { setScreen("courses"); }} />;
}
