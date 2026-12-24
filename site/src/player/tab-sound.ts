// The sound and a clip recording follow the film when the tab is hidden (#3221): the film runs on
// `requestAnimationFrame`, which stops there, so they stop too and go on with it.

/** Whether the audio context should be running. */
export function soundRuns(soundOn: boolean, paused: boolean, hidden: boolean): boolean {
  return soundOn && !paused && !hidden;
}

/** Pauses a running clip recording while the tab is hidden and resumes it on return, so the clip
 *  skips the hidden time. */
export function followTab(recorder: Pick<MediaRecorder, "state" | "pause" | "resume">, hidden: boolean) {
  if (hidden && recorder.state === "recording") recorder.pause();
  else if (!hidden && recorder.state === "paused") recorder.resume();
}
