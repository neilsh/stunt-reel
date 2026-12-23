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
    try {
      if (lost()) return stopped();
      frame(now);
    } catch (error) {
      return stopped(error);
    }
    request(step);
  };
  request(step);
}
