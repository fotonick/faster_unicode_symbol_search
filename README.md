Fuss
====

Fuss is the Faster Unicode Symbol Search workflow for Alfred. It allows for the rapid search and insertion of Unicode into your frontmost app window. Useful for finding the right emoji or the right symbol in specialized applications like science or engineering.

Fuss is a reimplementation of the highly useful [Unicode Symbols Search](https://github.com/bevesce/unicode-symbols-search), but much faster. I was a heavy USS user, but it would take hundreds of milliseconds to perform a search, which is visible when Alfred runs a new search for every character you type. Most searches take around 2 ms on my Mac Mini, which humans perceive as instantaneous.

For example, let us write that the thickness of paper is generally 70–100 µm.

![Animation of fuss search for micro](doc/fuss_micro.gif)

Installation
------------

Fuss is a workflow for [Alfred 5](https://www.alfredapp.com/), a powerful and extensible launcher for macOS. Install Alfred, buy the Powerpack (required to import workflows), then open the [latest fuss workflow release](<https://github.com/fotonick/faster_unicode_symbol_search/releases/latest>).

Because I have not gone through Apple's (non-free) developer signing process, macOS will forbid you running the `fuss` executable. You can whitelist it by:

1. In the Alfred Workflow list, right-click on the Faster Unicode Symbol Search and select Open in Finder.
2. In the Finder window that pops up, right-click on the `fuss` executable and select Open. This will give you the same scary popup as before, but now you have an Open Anyway option.
3. Select Open Anyway and authenticate when prompted.

If you don't trust my release, examine the source code of this repository and build it yourself with the instructions further below. Yay, open source.

Usage
-----

When you invoke Alfred with your assigned hotkey, generally ⌥␣ (option-space), type ``fuss``, a space, then whatever you want to search for.

Search is fuzzy, in the style of [fzf](https://github.com/junegunn/fzf): words can come in any order, capitalization is (mostly) ignored, and you can skip letters, e.g. ``grk delta``. The fzf operators work, too, e.g. ``capital delta !bold`` excludes bold symbols.

Examples
--------

![Image of fuss search for capital delta](doc/fuss_capital_delta.png)
![Image of fuss search for lightning](doc/fuss_lightning.png)
![Image of fuss search for plus or minus](doc/fuss_plusm.png)
![Image of fuss search for speed](doc/fuss_speed.png)

Performance
-----------

On my M4 Pro Mac Mini, I see that

```
hyperfine --export-markdown fuss_performance.md --warmup 3 "fuss capital delta" "python3 unicode_symbols_search.py capital delta"
```
produces:

| Command | Mean [ms] | Min [ms] | Max [ms] | Relative |
|:---|---:|---:|---:|---:|
| `fuss capital delta` | 1.7 ± 0.1 | 1.6 | 2.5 | 1.00 |
| `python3 unicode_symbols_search.py capital delta` | 27.4 ± 0.3 | 26.9 | 28.4 | 16.44 ± 0.68 |

See [ARCHITECTURE.md](ARCHITECTURE.md) for how the search works and why.

Building from source
--------------------

Fuss is written in the Rust programming language. The Rust toolchain can be installed via ``brew install rustup`` if you use Homebrew, or else from the [rustup website](https://rustup.rs/) directly. Then:

```
# one-time setup
cargo install cargo-make

# build and package
cargo make package

# install / import into Alfred
open "Faster Unicode Symbol Search.alfredworkflow"
```

To bump the version number, edit ``version`` in ``Cargo.toml`` and run ``cargo check`` to update ``Cargo.lock``. Packaging copies it into the Alfred workflow.

License
-------

This software is released under the MIT license.

The executable includes [nucleo-matcher](https://github.com/helix-editor/nucleo), which is licensed under the Mozilla Public License 2.0. See [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md) for details, where to get its source code, and the licenses of other included software and data.

Contribution
------------

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion into this project shall be licensed as MIT, without any additional terms or conditions.
