# SigmaOS-groups

`groups(1)`-compatible group membership printer.

Part of the SigmaOS multi-repository component ecosystem.

## Usage

```sh
groups [OPTION]... [USERNAME]...
```

With no `USERNAME`, prints the group set of the current process.
With one or more `USERNAME`s, prints `name : group ...` for each.
Only `--help` and `--version` are accepted.

## Build & Test

```sh
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

## License

GPL-3.0-or-later — see [LICENSE](LICENSE).

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector & registry
- [SigmaOS-meta](https://github.com/AaryanSinghChauhan09/SigmaOS-meta) — fleet status & agent guide
- [SigmaOS-ISO](https://github.com/AaryanSinghChauhan09/SigmaOS-ISO) — bootable images + installers
