# The research site takes starlight-blog for its blog

## Status

Accepted 2026-12-24 ([#987](https://github.com/neilsh/stunt-reel/issues/987)).

## Context

The research site is a Starlight site, and a repository serves one GitHub Pages site.
The blog needs a post list, author and tag pages and an RSS feed.

## Decision

* The blog is the [`starlight-blog`](https://github.com/HiDeoo/starlight-blog) plugin on the existing site, pinned at 0.30.2, not a second Astro project with its own workflow.
