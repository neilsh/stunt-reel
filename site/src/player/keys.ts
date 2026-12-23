// Which key presses the player's page shortcuts take. No DOM, so `bun test` covers it.

/** The parts of a key event's target the shortcuts look at. */
export interface KeyTarget {
  tagName?: string;
  type?: string;
}

/** Input types that take no letters or commas, so a shortcut pressed on one is for the page. */
const NOT_TEXT = new Set(["range", "checkbox", "button"]);

/** Whether a key pressed on `target` is for the page: not in a text field or a menu, nor while
 *  the film library is open. */
export function forPage(target: KeyTarget | null, libraryOpen: boolean): boolean {
  if (libraryOpen) return false;
  const tag = target?.tagName;
  if (tag === "SELECT" || tag === "TEXTAREA") return false;
  return tag !== "INPUT" || NOT_TEXT.has(target?.type ?? "text");
}
