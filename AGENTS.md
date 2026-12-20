# Instructions for agents

## Keep THIRD_PARTY_LICENSES.md up to date

We ship it with the `fuss` executable to satisfy the licenses of the code and data in it. Update it in the same change whenever you:

- add, remove, or replace a dependency that ends up in `fuss`, including transitive ones. List them with `cargo tree -e normal -p <dependency>` for each dependency that `fuss` uses. `reqwest` is only used by `update_symbols`, which we don't ship, so it doesn't need a notice.
- upgrade `nucleo-matcher`. It is MPL-2.0, so the version and source link in the file must match `Cargo.toml`. If we ever modify its source, we must publish our changes under MPL-2.0, too.
- change the data sources of `src/symbols.txt` in `src/bin/update_symbols.rs`.

Check the license of every new dependency. If it isn't permissive (MIT, Apache-2.0, BSD, etc.), ask before adding it.
