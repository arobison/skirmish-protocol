# 0014. Write faction data in TOML and parse it outside the rules crate

- Status: Accepted
- Date: 2026-12-17
- Decided by: Austin (format chosen in explore on 2026-12-17; merging the `add-army-data` spec PR accepts it, per ADR 0008)
- Source: `add-army-data` design.md
- Enforced by: `scripts/fitness/rules-crate-purity.sh` (the rules crate stays dependency-free); review

## Context

Units, models and weapons are data, not rules: a balance tweak must not need a spec change (`openspec/config.yaml`). They need a file format that a person edits by hand, often, with notes on why a number is what it is. The rules crate has no dependencies (ADR 0003), and every match runs the same rules on the server and in the browser. The UI stack is not chosen yet (#9), so the format may also be read outside Rust.

## Decision

- Faction files are TOML, one faction per file.
- Parsing lives in `crates/content`, which depends on `crates/rules` and the `toml` crate. `crates/rules` never depends on a parser.
- `crates/content` does no file I/O: it takes a file name and the file's text, so it runs on the server and in WebAssembly.
- The rules crate's profile types validate their own values on construction, so a parsed army can't hold a value the rules would reject.
- Content files are data: changing a number in one never needs a spec change. Adding or changing a field does, because it changes what the format accepts.

## Alternatives considered

- **RON:** compact nesting and maps straight to Rust types, but few tools outside Rust read it, which matters if the UI ends up in TypeScript.
- **JSON:** read everywhere, including natively in the browser, but has no comments, so balance notes can't sit beside the numbers.
- **Parsing inside `crates/rules`:** would need a superseding ADR for 0003, and puts a third-party parser in the authority on game outcomes.

## Consequences

- Designers edit plain, commented files; the loader reports every problem at once.
- `crates/content` is a second crate that later changes extend when the format grows (move distance in `add-movement`, terrain later).
- Revisit if files grow deep enough that TOML's nested tables get hard to read, or if a schema for editor tooling becomes worth adding.
