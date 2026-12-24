<!-- SPDX-License-Identifier: MIT -->
<!-- SPDX-FileCopyrightText: The Floem Authors -->
# floom-ohos

Minimal renderer sanity check for OpenHarmony: a `Button` proves text measures,
the scale is applied and a tap reaches a click handler. The ArkTS packaging
project that hosts the built library is [`ohos-demo`](ohos-demo).

```sh
cargo build --release -p floom-ohos --target aarch64-unknown-linux-ohos
```

Device-gated; evidence is recorded in
[`docs/gates/ohos.md`](../../docs/gates/ohos.md).
