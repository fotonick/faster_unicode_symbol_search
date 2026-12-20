# Instructions for agents

## Read ARCHITECTURE.md before changing search

It explains the search strategy and lists techniques we already tried and discarded. Update it in the same change when you change the strategy, or when you evaluate something and decide against it. We strongly value simplicity, so a speedup must be noticeable to justify more code.

## Keep THIRD_PARTY_LICENSES.md up to date

We ship it with the `fuss` executable to satisfy the licenses of the code and data in it. Update it in the same change whenever you:

- add, remove, or replace a dependency, including transitive ones, e.g. via `cargo update`. `cargo tree -e normal` lists those that need a notice. Dev-dependencies don't, because we don't ship them.
- upgrade `nucleo-matcher`. It is MPL-2.0, so the version and source link in the file must match `Cargo.toml`. If we ever modify its source, we must publish our changes under MPL-2.0, too.
- change the data sources of `src/symbols.txt` in `examples/update_symbols.rs`.

Check the license of every new dependency. If it isn't permissive (MIT, Apache-2.0, BSD, etc.), ask before adding it.
