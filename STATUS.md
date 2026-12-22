# SigmaOS-groups — Current Working & Connection Status

## Component

- **Name:** SigmaOS-groups
- **Description:** groups(1)-compatible group membership printer
- **Manifest:** `COMPONENT.toml`
- **Agent rules:** `AGENTS.md`

## Working status

- Implementation: Rust crate (`src/lib.rs` + `src/main.rs`), real working code — no stubs.
- Verification gates: `cargo build`, `cargo test`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`.
- Tests: 17 AAA-pattern integration tests under `tests/`.
- Differential verification: byte-identical stdout/stderr/exit status vs GNU coreutils `groups` 9.4 across the full surface — no-arg and multi-user output, `--help`/`--version` verbatim, permuting getopt (options after operands, `--`, lone `-`), invalid/unrecognized/ambiguous options, `doesn't allow an argument`, `no such user` locale-quoting (‘...’ under UTF-8, '...' under C/POSIX via `nl_langinfo(CODESET)`), unknown-gid decimal fallback + `cannot find name for group ID` diagnostics, and `getgrouplist`/`getgroups` group enumeration including >10-group growth and gid-only membership (verified with custom `/etc/passwd`+`/etc/group` under bwrap).
- Faithful port of coreutils `src/groups.c` + `src/group-list.c` + `lib/mgetgroups.c` (glibc `getgrouplist` path): rgid/egid dedup order, adjacent-duplicate reduction, per-operand error accumulation with exit-status rollup.

## Contract

- Provides:  `groups`
- Depends on:
- Interconnect hook: `tools-sigmaos.sh`

## Connection status

- Part of the SigmaOS multi-repository component ecosystem; single `main` branch per repository.
- Cross-component wiring is declared in `COMPONENT.toml` ([contract] provides/depends_on) and exercised through `tools-sigmaos.sh`.
- Gaps and next milestones are tracked in `COMPONENT.toml` ([maturity]) and the project wiki.

## AI agent rules for future development

See `AGENTS.md` — it is the authoritative rule set.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Test evidence:** cargo test
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
