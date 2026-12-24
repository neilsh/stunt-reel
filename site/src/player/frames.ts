// The player's frame loop (#3222). A frame that throws (a lost graphics device makes the wasm
// panic) ends the loop and is reported, rather than leaving a player that silently never draws.

/** Calls `frame` once a browser frame until the device is `lost` or a frame throws; then calls
 *  `stopped` once, with what was thrown, and asks for no further frame. */
export function runFrames(
  frame: (now: number) => void,
  lost: () => boolean,
  stopped: (error?: unknown) => void,
  request: (step: (now: number) => void) => void = (step) => requestAnimationFrame(step),
) {
  const step = (now: number) => {
    let ended = false;
    let thrown: unknown;
    try {
      if (lost()) ended = true;
      else frame(now);
    } catch (error) {
      ended = true;
      thrown = error;
    }
    // Outside the `try`, so a `stopped` that throws is not called a second time.
    if (!ended) request(step);
    else if (thrown === undefined) stopped();
    else stopped(thrown);
  };
  request(step);
}
