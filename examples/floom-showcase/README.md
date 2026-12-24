<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# floom-showcase

The one application over the engine: seven routes over `floom-widgets`,
`floom-signal`, the ported material kits, the `floom-ui` gallery in Material,
Cupertino and Fluent, `floom-editor`, and the devtools entry.

```sh
cargo run -p floom-showcase            # opens the window
cargo run -p floom-showcase -- --headless
```

Headless is run by `scripts/run-golden-examples.sh` on every change; see
[`docs/examples.md`](../../docs/examples.md).
