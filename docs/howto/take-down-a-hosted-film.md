# Take down a hosted film

The project site serves the community film scripts that `data/films/catalogue.csv` hosts, as `films/v1/<id>.flm.gz` ([ADR 0070](../adr/0070-the-web-player-hosts-community-film-scripts.md)).
A film's author or the archive's curator may ask for one to come down; so may a readme found later that forbids passing it on.

1. Find the film's 16-hex `id` in `data/films/catalogue.csv`, by its file name in `names`.
   A name can belong to two films (`X.FLM`, `BOMBING.FLM`, `CARRIER.FLM`), so check `collection` and `names` against the request.
2. Add a row to [`data/films/held.toml`](../../data/films/held.toml) with the `id` and a `why` giving the date and who asked, never their full name or email.
3. Merge it to `main`.
   The Pages deploy stages every hosted film but the held ones, so the next deploy drops the file; Pages' cache can serve it for ten more minutes.
   The catalogue need not be regenerated, and no git history is rewritten, since the repository never holds the bytes.
4. Check the deploy's `check-films` job passed, then fetch `https://neilsh.github.io/stunt-reel/films/v1/<id>.flm.gz`: it answers 404 once the cache expires.
   The player's film library deletes a visitor's cached copy the next time it starts on a catalogue built after that deploy: on every visit once the library opens by default, and until then, while the owner decides the long films' memory (#2136), only with `?films` or a `?film=` link.

`mise run film-hosting -- list` prints how many films are hosted and held.
