# Architecture

Alfred runs `fuss` anew for every character typed, so a search should finish within one 120 Hz frame (8.3 ms), including starting the process. Within that budget, we value simplicity over speed.

Timings here are for whole `fuss` processes on an M4 Pro Mac Mini in December 2026, unless noted. Measure with e.g. `hyperfine -N --warmup 20 "target/release/fuss capital delta"`. An empty Rust program takes 1.2 ms. Most queries take 1.5–2.5 ms, `rarr` takes 4 ms because its letters are so common, and the slowest one we found (`a e i`) takes 5–6 ms.

## Data flow

1. `examples/update_symbols.rs` downloads Unicode and HTML entity data and generates `src/symbols.txt`, which is checked in. Each line is `symbol| name| alias alias # keyword keyword`, where aliases and keywords are optional.
2. `build.rs` computes an index of `symbols.txt`. Both are embedded in the executable.
3. `src/search.rs` finds and ranks matches.
4. `src/alfred.rs` renders them as JSON for Alfred, and `src/bin/main.rs` ties it all together.

## Search strategy

**Skip lines that cannot match.** For each line, the index has a bit mask of the letters in it (`src/letter_mask.rs`). If a line lacks a letter of the query, we skip it without looking at its text. Lines with non-ASCII text are never skipped, because the matcher can match `e` to `é`. The index also has line lengths, which saves searching for newlines. Checking all 41,000 lines takes a small fraction of a millisecond, so nearly all the remaining time goes to lines that pass.

**Score the rest with [nucleo-matcher](https://github.com/helix-editor/nucleo).** It provides fzf's style of scoring and query operators. We always ignore case, rather than using fzf's "smart case", because names are all lowercase and `Capital Delta` would find nothing.

**Add bonuses.** fzf's scoring alone put `≂` first for `not equal` and `⊻` first for `x`. So we add points if the query is the symbol itself, an entire name or alias (`right arrow` is `RightArrow`), or contains whole words. Exact case is worth one point, just enough to tell `Delta` from `delta`. Ties go to the shortest name.

**Only compute bonuses for the best 4,000 matches** (`MAX_CANDIDATES`). Bonuses are slow to compute, and broad queries match most lines, so without a limit the slowest ones would miss our 8.3 ms target. This is the one approximation: a match outside the best 4,000 cannot be rescued by its bonus. We compared limits using 511 queries, deliberately including many broad ones:

| Limit | `a e i` | Queries with different results |
|---:|---:|---:|
| none | 9.4 ms | 0 |
| 4,000 | 5.5 ms | 8 |
| 1,000 | 4.7 ms | 36 |
| 100 | 4.7 ms | 119 |

The tests in `src/search.rs` pin down the rankings we care about. When changing scoring, add the query that motivated it.

## Evaluated and discarded

Some of these were measured on earlier versions of the code, so treat the numbers as relative.

| Technique | Why not |
|---|---|
| Search the whole text for the longest query word, then find the line around each hit | Very fast for exact matches (`rarr`: 0.05 ms instead of 1.4 ms of search time), but fuzzy matching still needs the full scan as a fallback. Two code paths, and slower for short words. |
| Track the 10 best hits and skip bonuses that cannot affect them | Exact, but more code than `MAX_CANDIDATES` and no faster for broad queries. |
| Multiple threads | 4 threads took `rarr` from 3.0 to 2.0 ms, but saved at most 0.2 ms on typical queries. The first thing to revisit if broad queries ever feel slow. |
| No index; split lines and compute masks while searching | Simpler, but adds over 1 ms to every query. |
| Letter masks in an array of their own | No faster. |
| Compress the embedded data | Even LZ4 takes 0.2 ms to decompress `symbols.txt`, longer than many searches; zstd takes 0.7 ms and LZMA 7 ms. The `.alfredworkflow` file is compressed anyway. |
| Split words by bytes instead of chars | Slightly slower. |
| Run `fzf --filter` | Users would need to install a second program. |
| A background process, to avoid startup time | Too complex to save about 1 ms. |

## Known limitations

- Like fzf, we tolerate skipped letters (`grk delta`) but not swapped ones (`rihgt arrow`).
- There is no minimum score, so the end of the results can be far-fetched, e.g. cuneiform signs for `plusm`.
