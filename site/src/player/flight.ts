// Flying a film's plane (#2499): the held keys as a stick, and what the page says as the flight
// changes. No DOM, so `bun test` covers it.

/** Each flight key's axis and direction, by `event.code`. */
const AXES = new Map<string, ["pitch" | "roll" | "throttle", number]>([
  ["KeyW", ["pitch", -1]],
  ["ArrowUp", ["pitch", -1]],
  ["KeyS", ["pitch", 1]],
  ["ArrowDown", ["pitch", 1]],
  ["KeyA", ["roll", -1]],
  ["ArrowLeft", ["roll", -1]],
  ["KeyD", ["roll", 1]],
  ["ArrowRight", ["roll", 1]],
  ["KeyE", ["throttle", 1]],
  ["KeyQ", ["throttle", -1]],
]);

/** Whether `code` is one of the stick's keys. */
export const isFlightKey = (code: string) => AXES.has(code);

/** The stick for the held keys, by `event.code`: +pitch raises the nose, +roll banks right. */
export function stickFrom(held: ReadonlySet<string>): { pitch: number; roll: number; throttle: number } {
  const stick = { pitch: 0, roll: 0, throttle: 0 };
  for (const code of held) {
    const axis = AXES.get(code);
    if (axis) stick[axis[0]] += axis[1];
  }
  const clamp = (value: number) => Math.max(-1, Math.min(1, value));
  return { pitch: clamp(stick.pitch), roll: clamp(stick.roll), throttle: clamp(stick.throttle) };
}

const CONTROLS =
  "You have the plane. W and S or ↑ and ↓ pitch, A and D or ← and → bank, E and Q change the throttle. T goes back to the film.";

/** What the page says when `Player.flight_state` changes from `from` to `to`; null for nothing.
 *  The states: 0 no flight, 1 rolling, 2 flying, 3 crashed on land, 4 crashed in water. */
export function flightMessage(from: number, to: number): string | null {
  if (from === to) return null;
  if (to === 1 || to === 2) return from === 1 || from === 2 ? null : CONTROLS;
  if (to === 3) return "Crashed. Press R to start again or T to go back to the film.";
  if (to === 4) return "Crashed into the water. Press R to start again or T to go back to the film.";
  return null;
}
