import { useState } from "react";
import type { MistakeWishRequest } from "../../../shared/api";
import { useAnswer } from "../../../shared/answer";
import { loadMistakes } from "../data";

/** Whose mistakes to practise, `first` at the beginning and kept while the page is open; the mistakes are asked for each time the screen opens. */
export function useRepeat(isOpen: boolean, first: MistakeWishRequest = "all") {
  const [of, setOf] = useState(first);
  return { of, setOf, ...useAnswer(isOpen, loadMistakes) };
}
