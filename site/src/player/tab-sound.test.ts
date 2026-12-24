import { expect, test } from "bun:test";
import { followTab, soundRuns } from "./tab-sound";

test("the sound runs only when it is on, the film plays and the tab is shown", () => {
  for (const soundOn of [false, true]) {
    for (const paused of [false, true]) {
      for (const hidden of [false, true]) {
        expect(soundRuns(soundOn, paused, hidden)).toBe(soundOn && !paused && !hidden);
      }
    }
  }
});

test("a recording pauses in a hidden tab and resumes on return", () => {
  const calls: string[] = [];
  const recorder = {
    state: "recording" as RecordingState,
    pause() {
      calls.push("pause");
      this.state = "paused";
    },
    resume() {
      calls.push("resume");
      this.state = "recording";
    },
  };
  followTab(recorder, false);
  followTab(recorder, true);
  followTab(recorder, true);
  followTab(recorder, false);
  expect(calls).toEqual(["pause", "resume"]);
});

test("a stopped recorder is left alone", () => {
  const recorder = {
    state: "inactive" as RecordingState,
    pause: () => expect.unreachable(),
    resume: () => expect.unreachable(),
  };
  followTab(recorder, true);
  followTab(recorder, false);
});
