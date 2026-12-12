"""Count the Lua instructions capture-video's recording script runs, offline, on a mock emulator.

Run from the repository root:

    mise exec -- uv run --with lupa python work/2026-12/2443_capture-video-failures/count_lua.py \
        [--ticks 11000] [--palette-every 300]

The mock advances one frame per ``wait_frames(1)``, returns a film clock rising one tick per
1.4 frames to ``--ticks`` then holding, and changes every palette byte every ``--palette-every``
frames. A count hook (Lua 5.4, as lupa bundles) counts only the script's own instructions, as
the emulator's API functions are C and cost none. It prints instructions per recorded frame,
boot included.
"""

from __future__ import annotations

import argparse

import lupa.lua54 as lua54

from stunt_reel.tac import luagen, playone
from stunt_reel.tac.framebuffer import END_HOLD_FRAMES

_MOCK = """
FRAME = 0
local pal = string.rep("a", 768)
dosbox = { output = {} }
function dosbox.frame() return FRAME end
function dosbox.wait_frames(n) FRAME = FRAME + n end
function dosbox.key() end
function dosbox.mouse_move() end
function dosbox.capture_start() START = FRAME end
function dosbox.capture_stop() end
function dosbox.mem_read_word(seg, off)
  if START == nil then return 0 end
  return math.min(math.floor((FRAME - START) / 1.4), TICKS)
end
function dosbox.mem_read(seg, off, n)
  if START and FRAME % EVERY == 0 then pal = string.rep(string.char(FRAME % 64), n) end
  return pal:sub(1, n)
end
function run(src)
  local f = assert(load(src, "=script"))
  local count = 0
  debug.sethook(function()
    if debug.getinfo(2, "S").source == "=script" then count = count + 1 end
  end, "", 1)
  f()
  debug.sethook()
  return count, FRAME - START, dosbox.output["end"]
end
"""


def main() -> None:
    """Print the script's instruction count per recorded frame."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--ticks", type=int, default=11000)
    parser.add_argument("--palette-every", type=int, default=300)
    parser.add_argument("--cap", type=int, default=30000)
    args = parser.parse_args()
    script = luagen.video_script(
        keys=playone.film_selection_names("SZ1"),
        cap=args.cap,
        end_hold=END_HOLD_FRAMES,
        layout=playone.PATCH3,
    )
    runtime = lua54.LuaRuntime()
    runtime.execute(f"TICKS = {args.ticks}; EVERY = {args.palette_every}")
    runtime.execute(_MOCK)
    count, frames, end = runtime.globals().run(script)
    print(f"{count} instructions, {frames} frames ({end}), {count / frames:.1f} a frame")


if __name__ == "__main__":
    main()
