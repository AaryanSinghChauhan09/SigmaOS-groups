# AGENTS.md — SigmaOS-groups

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## Rules

- GPL-3.0-or-later. SigmaOS identity only; no upstream project references.
- No hardcoded secrets — env vars or secret manager only.
- Single `main` branch; tests follow AAA pattern.
- Component manifest: `COMPONENT.toml`. Interconnect: `tools-sigmaos.sh`.
- NO DEMO & NO STUB — real working code only.
- Fidelity target: byte-identical observable behaviour vs the reference
  tool where applicable.
- `unsafe` is confined to FFI blocks (getpwuid/getpwnam, getgrgid,
  getgrouplist/getgroups, setlocale/nl_langinfo).

## Component notes

- groups(1)-compatible group membership tool (GNU coreutils 9.4):
  permuting getopt_long with empty optstring (--help/--version only),
  per-operand "no such user" with locale_quoting_style (‘...’/’...’
  via nl_langinfo CODESET), print_group_list rgid/egid/supplementary
  ordering, mgetgroups getgrouplist growth loop + getgroups fallback
  with adjacent-duplicate reduction, unknown-gid decimal fallback.

## Repository Skill

- Read `.agents/skills/sigmaos-groups-maintenance/SKILL.md` before changing code, tests, manifests, or documentation.
- Also load `~/.agents/skills/sigmaos-universal-component-maintenance/SKILL.md` (universal rules for all SigmaOS repos).
- Also load `~/.agents/skills/sigmaos-engineering-principles-extended/SKILL.md` (domain-specific rules).
- Also load `.agents/skills/sigmaos-debian-mint-parity/SKILL.md`, `.agents/skills/sigmaos-testing-and-verification/SKILL.md`, and `.agents/skills/sigmaos-docs-wiki-and-security/SKILL.md`.
