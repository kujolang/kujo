// Adapter for the optional Dither Proof narration helper.
import { layout } from "./layout.mjs";
export function plan(story) {
  layout(story);
  return { seconds: 30 };
}
