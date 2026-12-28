import { AppBar } from "@kit/ui";
import { useEffect, useState } from "react";
import { practiceText, text } from "./data";
import { Practice } from "./practice";
import { Progress } from "./progress";
import { Report } from "./report";
import { Typing } from "./typing";

const places = [
  { id: "test", label: "Test" },
  { id: "practice", label: "Practice" },
  { id: "progress", label: "Progress" },
];

const typedPart = "their house would never change aftwr thre";
const correctedPart = [8, 14, 25];

/** The whole trainer. The address after # opens one screen: test, typing, report, practice, practising, progress. */
export default function Trainer() {
  const [screen, setScreen] = useState(globalThis.location.hash.slice(1) || "test");
  const [spots, setSpots] = useState("th r ou");
  const place = { typing: "test", report: "test", practising: "practice" }[screen] ?? screen;

  useEffect(() => {
    if (screen !== "report") return undefined;
    function press(event: KeyboardEvent) {
      if (event.key !== "Tab") return;
      event.preventDefault();
      setScreen("test");
    }
    globalThis.addEventListener("keydown", press);
    return () => {
      globalThis.removeEventListener("keydown", press);
    };
  }, [screen]);

  function show() {
    if (screen === "report") {
      return (
        <Report
          onPractice={() => {
            setScreen("practising");
          }}
          onTest={() => {
            setScreen("test");
          }}
        />
      );
    }
    if (screen === "practice") {
      return (
        <Practice
          onStart={(chosen) => {
            setSpots(chosen);
            setScreen("practising");
          }}
        />
      );
    }
    if (screen === "progress") return <Progress />;
    return (
      <Typing
        key={screen}
        text={screen === "practising" ? practiceText : text}
        {...(screen === "typing" ? { typedFirst: typedPart, correctedFirst: correctedPart } : {})}
        {...(screen === "practising" ? { practice: spots } : {})}
        onFinish={() => {
          setScreen("report");
        }}
      />
    );
  }

  return (
    <div className="bg-background text-text">
      <AppBar brand="typetrainer" places={places} current={place} onCurrentChange={setScreen} />
      <main className="px-8">{show()}</main>
    </div>
  );
}
