# Floom CLI skill

Use this skill when building, running, or verifying a Floom application from the `floom` CLI.

## Start with the environment

1. `floom doctor <DIR>` — reports the Rust host and which package targets are installed.
   Missing targets are not errors you can install yourself; report them with the command it prints.
2. `floom errors` — explains user-facing CLI failures and their next step.
3. `floom create <NAME> --platforms desktop` (or `android,ios,...`) — scaffolds an app.
   Build an existing app with `floom run <DIR>`; a single TSX file is `floom run <FILE.tsx>`.

## The shortest closed loop

```sh
floom create demo
cd demo
floom check                 # fmt check + cargo check
floom test                  # project tests
floom verify                # fmt + check + test, one exit code
floom verify --host macos   # then launch on the local desktop host and write verify-report.json
```

`floom verify --host` drives the real window, checks the build is fresh, asks whether it
settles, checks the tree has named controls and that the screenshot has ink. It writes
`verify-report.json` beside the app; a failing check still exits non-zero. `linux` and
`windows` are the other directly driven desktop hosts. Mobile hosts are manual checks
(see `docs/testing/manual-checks.md`); do not claim a phone run you did not perform.

## Interactive checks with the drive channel

Start an app normally or via `verify --host`; the app prints `floom: driving on ADDR`.
With `FLOOM_DRIVE` set (or `--at ADDR`), the driver exposes:

```sh
floom drive tree
floom drive state
floom drive tap-label "Increment"   # or `tap X Y`
floom drive type "hello"
floom drive key tab                 # tab/enter/escape/backspace/space/arrow-*/char
floom drive settle                  # run until the app stops asking for frames
floom drive perf                    # frames, last frame_ms, paint_ms
floom drive screenshot shot.bmp     # last presented frame, not a repaint
floom drive clock 60                # advance logical animation time
floom drive press "Increment"       # deliver an accessibility Activate
```

Use labels or tree rectangles; node ids change between runs. Always read the answer: an
unknown command answers `unknown=...`; `typed=true` means the host buffer changed, not
that pixels changed. For visual claims take a screenshot. Do not treat a missing frame
(`shot=none`, `frame_ms=none`) as evidence of success.

## Where to look

- `docs/developer-experience.md` — CLI lifecycle, hot restart, devtools and what CI proves.
- `docs/ai-first.md` — agent protocol, artifacts and the AI-first contract.
- `docs/testing/manual-checks.md` — work that needs a phone, signature, account, or eyes.
- `floom errors` — error codes, likely cause and next command.
