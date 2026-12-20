# SigmaOS-guide-translations

Translation catalog tooling: gettext-style `msgid`/`msgstr` entries
with plural forms, fuzzy and obsolete flags, per-locale catalogs —
the engine behind SigmaOS translation workflows.

> **Consolidation:** this repo is consolidated into
> [SigmaOS-locale-manager](https://github.com/AaryanSinghChauhan09/SigmaOS-locale-manager)
> (working implementation) and archived; kept for reference.
> See `COMPONENT.toml` `[consolidation]`.

- **Category:** Documentation / i18n tooling
- **Language:** Rust

## Build & Test

```sh
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## See Also

- [COMPONENT.toml](COMPONENT.toml) — component contract
- [STATUS.md](STATUS.md) — working status and agent rules
