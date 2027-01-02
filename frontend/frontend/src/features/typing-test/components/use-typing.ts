import { useEffect, useState, useSyncExternalStore } from "react";
import type { Clock } from "../../../shared/clock";
import { trainerCalls } from "../data";
import { TypingSession, type TypingStart, type TypingView } from "../model";

function isTextField(target: EventTarget | null): boolean {
  return target instanceof HTMLInputElement && target.type === "text";
}

/** Tells the keys of a text field, which are no typing: also their repeats and releases after the field closed. */
function watchFields(): (event: KeyboardEvent) => boolean {
  const pressed = new Set<string>();
  return ({ type, target, code, repeat }) => {
    const isPress = type === "keydown";
    const isOfField = isTextField(target) || (pressed.has(code) && (repeat || !isPress));
    if (isOfField && isPress) pressed.add(code);
    else pressed.delete(code);
    return isOfField;
  };
}

/** Gives the session every key typed outside a text field and tells it when the page may be closed. */
function listen(session: TypingSession): () => void {
  const listening = new AbortController();
  const { signal } = listening;
  const isOfField = watchFields();
  globalThis.addEventListener(
    "keydown",
    (event) => {
      if (!isOfField(event) && session.press(event)) event.preventDefault();
    },
    { signal },
  );
  globalThis.addEventListener(
    "keyup",
    (event) => {
      if (!isOfField(event)) session.release(event);
    },
    { signal },
  );
  const hide = () => {
    session.hide();
  };
  globalThis.addEventListener("pagehide", hide, { signal });
  globalThis.addEventListener(
    "blur",
    () => {
      session.letGo();
    },
    { signal },
  );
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

/** The tests the user types on this page; the first one is that of `start`. */
export function useTyping(
  clock: Clock,
  start?: TypingStart,
): { readonly view: TypingView; readonly session: TypingSession } {
  const [session] = useState(() => new TypingSession(trainerCalls, clock, start));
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
