# 0090. Exports don't wait for hashes

- Status: Accepted
- Date: 2026-12-17
- Supersedes: the last bullet of point 3 of [0005](0005-storage-location-and-hashing.md) (an
  export waits for unfinished hashes)

## Context

Decision 0005 made file hashes (fingerprints) lazy: they're computed in the background, and an
export that needed hashes that weren't ready was to wait for them and show progress. That wait
was never built. The rest of point 3 was: the background work, the status indicator, the cache
by size and modification time, resuming on the next launch, and the warning when quitting
mid-hash (built with [0033](0033-resuming-downloads-and-quit-warning.md)).

A hash is only a matching aid. Relinking a moved or missing file matches by file name and size
first, and only needs the hash to choose between several files with the same name and size.

## Decision

An export doesn't wait for hashes. Sounds and videos whose hash isn't ready yet are exported
without one, and the export starts at once.

## Consequences

- Exporting is never held up by a large project still being fingerprinted.
- In the rare case of several files with the same name and size, relinking a project exported
  before its hashes were ready can't tell them apart and takes the first (they're very likely
  the same file anyway).
- Nothing changes in the save format: `sha256` was always optional.
