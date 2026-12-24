import { expect, test } from "bun:test";
import { followTab, soundRuns } from "./tab-sound";

test("the sound runs only when it is on, the film plays, the tab is shown and no load holds it", () => {
  for (const soundOn of [false, true]) {
    for (const paused of [false, true]) {
      for (const hidden of [false, true]) {
        for (const held of [false, true]) {
          expect(soundRuns(soundOn, paused, hidden, held)).toBe(soundOn && !paused && !hidden && !held);
        }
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
