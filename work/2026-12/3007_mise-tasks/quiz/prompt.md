# Name quiz prompt

Each agent was a fresh Haiku at `xhigh` effort that read one file and nothing else.
The file held this text, a task list and [`requests.md`](requests.md):

> A project has the command-line tasks listed below, grouped by area. For each of the 40 developer requests that follow, pick the ONE task that does it. Always answer; guess if unsure.

The task list was one line per visible task, grouped by area as `mise run help` prints it.
"Names" lists showed the name alone; "described" lists added the first clause of its description.
"Today" lists used the current names, and "full" lists used the `full_name` column of [`names.csv`](../names.csv), also inside the descriptions.
[`answers.csv`](answers.csv) holds the right task and each run's answer.
An answer is right only when it equals the listed name: `task` for the "today" columns, `full_name` for the "full" ones.

A separate Sonnet agent wrote the requests from the 40 full descriptions, with each `mise run <name>` replaced by "this tool".
The 40 tasks were drawn at random: 26 whose full name changes the wording, 7 that only swap a hyphen for a colon and 7 that do not change.
