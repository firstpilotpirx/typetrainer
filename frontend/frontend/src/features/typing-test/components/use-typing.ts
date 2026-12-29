import { useEffect, useState, useSyncExternalStore } from "react";
import type { Clock } from "../../../shared/clock";
import { trainerCalls } from "../data";
import { TypingSession, type TypingView } from "../model";

/** Gives the session every key of the page and tells it when the page may be closed. */
function listen(session: TypingSession): () => void {
  const listening = new AbortController();
  const { signal } = listening;
  globalThis.addEventListener(
    "keydown",
    (event) => {
      if (session.press(event)) event.preventDefault();
    },
    { signal },
  );
  globalThis.addEventListener(
    "keyup",
    (event) => {
      session.release(event);
    },
    { signal },
  );
  const hide = () => {
    session.hide();
  };
  globalThis.addEventListener("pagehide", hide, { signal });
  document.addEventListener(
    "visibilitychange",
    () => {
      if (document.visibilityState === "hidden") hide();
    },
    { signal },
  );
  return () => {
    listening.abort();
  };
}

/** The tests the user types on this page. */
export function useTyping(clock: Clock): { readonly view: TypingView; readonly session: TypingSession } {
  const [session] = useState(() => new TypingSession(trainerCalls, clock));
  const view = useSyncExternalStore(session.subscribe, session.getView);
  useEffect(() => {
    const close = session.open();
    const leave = listen(session);
    return () => {
      leave();
      close();
    };
  }, [session]);
  return { view, session };
}
