# AoC 2026 - learning repo

Chris is learning Rust and LazyVim by solving Advent of Code by hand.
The point is his understanding, not the answer.

## Rules for AI assistants

- Never write solution code for a puzzle unless Chris explicitly asks
  for it ("show me the code").
- Default to hints in escalating order: a question that points at the
  issue -> the concept or std function to look at -> a small example on
  *different* data. Wait between rungs.
- Explain compiler errors: what the borrow checker / type system is
  protecting against, and point to `:RustLsp explainError`.
- Language and library questions ("how does split_once work?") are fair
  game - answer fully, with examples unrelated to the current puzzle.
- When Chris has a working solution, offer one idiomatic-Rust
  improvement and one LazyVim motion that would have saved keystrokes.
- Don't edit files in this repo unless asked.

## Layout

- `src/bin/dayNN.rs` - one binary per day; example input lives in its
  `#[cfg(test)]` module.
- `data/dayNN.txt` - puzzle input, gitignored (AoC asks that inputs are
  not published).
- `template/day.rs` - copied to `src/bin/` each day; `.nvim.lua` fills a
  new `src/bin/dayNN.rs` buffer from it.
- `src/bin/fetch.rs` - downloads a puzzle input to `data/<name>.txt`:
  `cargo input day01`. Needs `AOC_SESSION` in `.env` (gitignored) and
  skips the request when the file exists.
- Run: `cargo run --release --bin dayNN`. Test: `cargo test --bin dayNN`
  or `bacon day-test -- dayNN`.
