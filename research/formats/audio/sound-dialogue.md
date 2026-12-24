---
summary: "The 110 spoken lines of DIALOG.RES: chunk id, text, length (117 s in all), how the lines group into greetings, messages, hospital reports and director calls, and that no corpus film cues one."
sidebar_label: "Dialogue lines"
---
# Dialogue Lines

`DIALOG.RES` (res index `0xBF`) holds 110 spoken lines, 117.0 s in all ([`sound-files.md`](sound-files.md)).
Item 0 is the text of every line, NUL-separated and without a title; item `n` is the recording of line `n`, a type-2 sound chunk ([`sound-chunk.md`](sound-chunk.md)) with chunk id `0xBF00 + n + 1`.
The seconds are decoded samples at 13,889 Hz.
The text and the lengths are game data, `[Established]`; the grouping and its reading are from the text, `[Supported Inference]`, and what triggers each line is `[Hypothesis]`, unread in `STUNT.EXE`.
The table is written from [`sounds.csv`](sounds.csv) by `mise run sound-catalogue -- --pages`, as [`sound-effects.md`](sound-effects.md) describes; its figures are in the work journal cited at the end.

## What the lines are

The 17 nicknames in the greetings and the winner call are the 17 names `STUNT.EXE` lists after its `I'm not listed` pilot prompt (Ace, Porkins, Stunty, Weasel, Wolverine, Killer, Bailout, Cobra, Ladyhawk, Crash, Sparrow, Slash, Screamer, Raven, Pawnbroker, Avenger, Vampire), `[Established]` for the match and `[Supported Inference]` that they are pilot nicknames the game says aloud.
The sentences read as parts of one spoken message: `Hey Ace,` then a body, `O.K. Ace,` then a remark, `You have` then a run of injuries then `and ...` then a closing line.
A greeting and the line after it fit grammatically, so a game that joins them would say one sentence; whether and when it does is `[Hypothesis]` (no film cues a `0xBF` id, and the code that plays them was not read).

| Ids | Lines | Seconds | What the text is |
|---|---|---|---|
| `0xBF02`-`0xBF04` | 3 | 5.8 | Remarks on a crash or a fan call, one starting lowercase |
| `0xBF05`-`0xBF15` | 17 | 10.6 | Openers `Hey <nickname>,` |
| `0xBF16`-`0xBF1E` | 9 | 24.6 | Message bodies: rival taunts, fan praise, a phone prank, a union warning |
| `0xBF1F`-`0xBF2F` | 17 | 10.9 | Openers `O.K. <nickname>,` |
| `0xBF30`-`0xBF3A` | 11 | 14.3 | Instructor remarks on difficulty and rank |
| `0xBF3B` | 1 | 0.3 | Hospital report opener `You have` |
| `0xBF3C`-`0xBF45` | 10 | 7.7 | Hospital report injuries, comma endings |
| `0xBF46`-`0xBF4B` | 6 | 5.4 | Hospital report last items, `and ...` |
| `0xBF4C` | 1 | 1.5 | Hospital closing line |
| `0xBF4D`-`0xBF58` | 12 | 15.7 | Director and pilot lines (the same recordings as COMMNSND `0xC308`-`0xC313`) |
| `0xBF59` | 1 | 1.1 | Location-scouting prompt |
| `0xBF5A`-`0xBF6B` | 18 | 13.6 | Contest winner: the announcement, then one nickname each |
| `0xBF6C`-`0xBF6F` | 4 | 5.5 | Hospital doctor remarks |

Twelve of the lines (`0xBF4D`-`0xBF58`) are byte-identical to `COMMNSND.SMP` items `0xC308`-`0xC313`, which films do cue: the dialogue file gives their full text where `COMMNSND.SMP`'s item 0 names some only by their first words ([`sound-effects.md`](sound-effects.md#shared-recordings)).
Of the rest, no corpus film cues any: 0 `0x9C` cues name a `0xBF` id in the 406 distinct films read.

## Catalogue

<!-- sound-catalogue DIALOG.RES -->

| Id | Line | Sec |
|---|---|---|
| `0xBF02` | Dumbo could of flown that last stunt with one ear tied behind his back! | 2.00 |
| `0xBF03` | Wings, baby, call me.  We'll do lunch.  Love you!  Mean it! | 2.07 |
| `0xBF04` | nice crash.  Pilot of the year--Not! | 1.74 |
| `0xBF05` | Hey Ace, | 0.47 |
| `0xBF06` | Hey Porkins, | 0.57 |
| `0xBF07` | Hey Stunty, | 0.59 |
| `0xBF08` | Hey Weasel, | 0.58 |
| `0xBF09` | Hey Wolverine, | 0.81 |
| `0xBF0A` | Hey Killer, | 0.66 |
| `0xBF0B` | Hey Bailout, | 0.60 |
| `0xBF0C` | Hey Cobra, | 0.64 |
| `0xBF0D` | Hey Ladyhawk, | 0.64 |
| `0xBF0E` | Hey Crash, | 0.58 |
| `0xBF0F` | Hey Sparrow, | 0.74 |
| `0xBF10` | Hey Slash, | 0.60 |
| `0xBF11` | Hey Screamer, | 0.68 |
| `0xBF12` | Hey Raven, | 0.45 |
| `0xBF13` | Hey Pawnbroker, | 0.77 |
| `0xBF14` | Hey Avenger, | 0.63 |
| `0xBF15` | Hey Vampire, | 0.63 |
| `0xBF16` | Give up while you still can.  I'm going to win this contest. | 2.78 |
| `0xBF17` | That was some of the best flying I've ever seen--right up to when you blew the stunt. | 2.34 |
| `0xBF18` | Top Gun look out! | 1.02 |
| `0xBF19` | Caught your act today.  Slicker than two eels fighting in a barrel of snot.  Great stuff! | 2.74 |
| `0xBF1A` | Geez, thanks a lot.  You're too good.  Now all the directors will expect that kind of flying.  Please, next time make at least one mistake. | 4.43 |
| `0xBF1B` | Please stay on the line for a very important message from the U.S. Express Credit Card! | 2.71 |
| `0xBF1C` | This is your union rep.  They're talking about cancelling your medical benefits. | 1.97 |
| `0xBF1D` | Hey, Crashboy!  I just saw the director and stunt coordinator with guns.  They weren't props!  I'd hop the ferry now if I was you. | 4.06 |
| `0xBF1E` | Nice crash.  I hear demolitions has a slot open.  You're a shoe-in. | 2.53 |
| `0xBF1F` | O.K. Ace, | 0.57 |
| `0xBF20` | O.K. Porkins, | 0.58 |
| `0xBF21` | O.K. Stunty, | 0.51 |
| `0xBF22` | O.K. Weasel, | 0.57 |
| `0xBF23` | O.K. Wolverine, | 0.78 |
| `0xBF24` | O.K. Killer, | 0.65 |
| `0xBF25` | O.K. Bailout, | 0.64 |
| `0xBF26` | O.K. Cobra, | 0.66 |
| `0xBF27` | O.K. Ladyhawk, | 0.77 |
| `0xBF28` | O.K. Crash, | 0.70 |
| `0xBF29` | O.K. Sparrow, | 0.65 |
| `0xBF2A` | O.K. Slash, | 0.64 |
| `0xBF2B` | O.K. Screamer, | 0.65 |
| `0xBF2C` | O.K. Raven, | 0.53 |
| `0xBF2D` | O.K. Pawnbroker, | 0.69 |
| `0xBF2E` | O.K. Avenger, | 0.58 |
| `0xBF2F` | O.K. Vampire, | 0.68 |
| `0xBF30` | maybe you should try something easier, like taking off. | 1.88 |
| `0xBF31` | I'm downgrading your certification.  If you want to fly with the big boys, you've gotta earn your stripes. | 2.84 |
| `0xBF32` | maybe that last one was too tough.  Why don't you try something easier. | 1.98 |
| `0xBF33` | congratulations, you made it to the show. | 1.06 |
| `0xBF34` | now try something even harder. | 0.76 |
| `0xBF35` | you're in the big leagues now airman. | 1.12 |
| `0xBF36` | time for you to stop flying those weenie stunts and do something with guts. | 2.12 |
| `0xBF37` | Going for the big bucks, huh. | 0.78 |
| `0xBF38` | Oooh, a tough one! | 0.67 |
| `0xBF39` | Should be a cake walk. | 0.60 |
| `0xBF3A` | See you when you're done. | 0.46 |
| `0xBF3B` | You have | 0.31 |
| `0xBF3C` | a ruptured spleen, | 0.65 |
| `0xBF3D` | a broken leg, | 0.59 |
| `0xBF3E` | a broken arm, | 0.61 |
| `0xBF3F` | a fractured clavicle, | 0.75 |
| `0xBF40` | a concussion, | 0.50 |
| `0xBF41` | eight broken ribs, | 0.83 |
| `0xBF42` | a lacerated forearm, | 0.86 |
| `0xBF43` | a granulated ball joint, | 0.99 |
| `0xBF44` | an ankle bone spur, | 0.86 |
| `0xBF45` | a calcified gall stone, | 1.06 |
| `0xBF46` | and a runny nose. | 0.69 |
| `0xBF47` | and a hang nail. | 0.71 |
| `0xBF48` | and a minor brain tumor (which we've already removed; it's in this jar, see?). | 2.33 |
| `0xBF49` | and bad breath. | 0.54 |
| `0xBF4A` | and a pimple. | 0.53 |
| `0xBF4B` | and a bad haircut. | 0.58 |
| `0xBF4C` | We'll have you patched up and flying again tomorrow. | 1.55 |
| `0xBF4D` | Wait a minute, back is up, up is down, left is... um, left... right? | 3.70 |
| `0xBF4E` | Oh well, any landing I can walk away from.  Geesh, look at that plane! | 2.51 |
| `0xBF4F` | Guess I zigged when I should have zagged. | 1.36 |
| `0xBF50` | Maybe I can sneak away before the camera crew finds me. | 1.63 |
| `0xBF51` | Man, I'm glad my seat back and tray table were in thier full upright and locked postion. | 2.92 |
| `0xBF52` | Cut! | 0.29 |
| `0xBF53` | That's a wrap! | 0.46 |
| `0xBF54` | Let's try it again! | 0.54 |
| `0xBF55` | Quiet on the set ... | 0.48 |
| `0xBF56` | Speed ... | 0.44 |
| `0xBF57` | And action! | 0.87 |
| `0xBF58` | Awesome! | 0.46 |
| `0xBF59` | What plane do you want to scout locations with? | 1.14 |
| `0xBF5A` | And the winner of the Stunt Pilot of the Year contest is ... | 1.95 |
| `0xBF5B` | Ace! | 0.55 |
| `0xBF5C` | Porkins! | 0.69 |
| `0xBF5D` | Stunty! | 0.68 |
| `0xBF5E` | Weasel! | 0.64 |
| `0xBF5F` | Wolverine! | 0.78 |
| `0xBF60` | Killer! | 0.59 |
| `0xBF61` | Bailout! | 0.62 |
| `0xBF62` | Cobra! | 0.64 |
| `0xBF63` | Ladyhawk! | 0.72 |
| `0xBF64` | Crash! | 0.65 |
| `0xBF65` | Sparrow! | 0.80 |
| `0xBF66` | Slash! | 0.72 |
| `0xBF67` | Screamer! | 0.76 |
| `0xBF68` | Raven! | 0.53 |
| `0xBF69` | Pawnbroker! | 0.85 |
| `0xBF6A` | Avenger! | 0.74 |
| `0xBF6B` | Vampire! | 0.72 |
| `0xBF6C` | We may have to amputate.  Nurse Heidi, what do you think?  Ya? No? | 2.42 |
| `0xBF6D` | Just a bruised ego. | 0.88 |
| `0xBF6E` | Get back out there and bring me some REAL wounds next time. | 1.82 |
| `0xBF6F` | Kootchie Koo. | 0.38 |

<!-- /sound-catalogue -->

## Ruled out

- **Dialogue as film sound:** no corpus film cues a `0xBF` id and `COMMNSND.SMP` carries the 12 director and pilot lines that films do use, so no corpus film plays this file's lines directly.
  _Source: [the effect and dialogue catalogue](../../../work/2026-12/2899_sound-effects-catalogue/journal.md#2026-12-21-the-effect-and-dialogue-catalogue)._

## Open questions

1. What starts each line: whether `STUNT.EXE` joins an opener, a body and a closing into one message, and on which events (a crash, a rank change, a hospital visit).
2. How the 17 nicknames are picked (the pilot's own, or a rival's).
