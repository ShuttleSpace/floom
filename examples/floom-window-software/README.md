<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# floom-window-software

A real OS window with the software renderer: no GPU, no display server needed
beyond X + Xvfb. Reports its surface and how many pixels each frame carried,
then exits.

```sh
cargo run -p floom-window-software
```

Run in CI on Linux and Windows (`scripts/manual/desktop-smoke.sh`); see
[`docs/examples.md`](../../docs/examples.md).
