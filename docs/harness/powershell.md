# Windows PowerShell 5.1

Any harness that shells out through the host's Windows PowerShell 5.1 meets these; observed under DeepSeek Harness (2026-10-25), Claude Code (2026-10-31) and Antigravity (2026-11-13).
They are the shell of the `local-windows` environment ([`working-in-an-environment` § local-windows](../../.agents/skills/working-in-an-environment/local-windows.md)).

* **No `utf8NoBOM`.**
  `Set-Content -Encoding utf8NoBOM` fails with "Unable to match the identifier name utf8NoBOM to a valid enumerator name", and one sweep's writes all failed while the sweep kept going, which reads like "nothing to change". 5.1's `Set-Content` and `Out-File` also write CRLF.
  Write UTF-8 without a BOM and with LF through `[IO.File]::WriteAllText($path, $text, (New-Object System.Text.UTF8Encoding($false)))`, with `` "`n" `` as the only line break in `$text`, and read one file back before running such a write over many.
* **Reads garble UTF-8 without a BOM.**
  5.1's `Get-Content` decodes such a file in the ANSI code page, so `§` reads as `Â§` and `❓` as `â“`; observed under Codex (2026-11-28).
  Read with `Get-Content -Encoding utf8`, or with the harness's file-read tool.
* **Commit messages from a file.**
  A here-string piped to `git commit -F -` does not reach git.
  Write the message with `WriteAllText` above and run `git commit -F <file>`.
* **Issue and PR bodies from a file.**
  Double-quoted PowerShell strings (`"..."` and `@"..."@`) treat backticks (`` ` ``) as escape characters and corrupt Markdown code spans.
  Write the body to `build/scratch/<name>.md` (with the harness's file-write tool, or `WriteAllText` with a single-quoted `@'...'@` string) and pass `--body-file <file>` to `gh issue` and `gh pr`.
* **Python one-offs go in a file.**
  A nested `python -c "..."` loses backslashes and quotes through PowerShell 5.1, as a heredoc (`python - <<'EOF'`) does through Claude Code's Bash tool; write the script to `build/scratch/<name>.py` with the file-write tool and run `python build/scratch/<name>.py`.
  A long JSON request body for `gh api` goes in a file with `gh api --input <file>`; a long jq filter has no from-file form, so ask for the fields with `--json` and filter with `ConvertFrom-Json` below.
* **`;`, not `&&`.** 5.1 rejects `cmd1 && cmd2` with a `ParserError`; chain with `;`, and put a step that must stop on failure in its own call.
* **Here-strings keep their text.**
  `@'` must end its line (`$x = @'`) and `'@` must start one, at column 0; the single-quoted form passes text unchanged, while `@"..."@` expands `$` and backtick escapes.
* **JSON written with a BOM.** 5.1's `-Encoding UTF8` writes a BOM, which Python's `json` rejects (`Unexpected UTF-8 BOM`); read such a file with `encoding="utf-8-sig"`, which strips it, or write the JSON from Python.
* **Search with the Grep tool, not a shell.**
  A pattern with quotes in it does not survive 5.1's quoting into a native command's arguments intact; the harness's own search tool takes it as written.
* **Parse `gh` output with `ConvertFrom-Json`.**
  A `gh ... --jq '<expression>'` filter loses its quotes the same way; ask for `--json <fields>` and pipe it to `ConvertFrom-Json` instead.
