<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# Examples

One directory per runnable example; the full table with what each proves and
how it is exercised is [`docs/examples.md`](../docs/examples.md).

```sh
cargo run -p floom-showcase          # the application (window)
cargo run -p floom-showcase -- --headless
cargo build --release -p floom-showcase --no-default-features   # without /gallery
cargo run -p floom-native-plugin     # native plugin + slot pooling, headless
cargo run -p floom-window --features real
cargo run -p floom-window-software
```

Device-, display- and target-gated examples carry a `README.md` with the
command they need; `scripts/run-golden-examples.sh` runs the headless ones and
`crates/app/floom/tests/docs_parity.rs` keeps this tree and that table in step.
