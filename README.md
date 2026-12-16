# Strata

**A native Rust desktop app and CLI for inspecting JSON and NDJSON.** Check an API response or a batch of model outputs for missing keys, explicit nulls and unexpected types. All processing stays on your machine.

[![Rust](https://github.com/cyberpsychodev/strata-json/actions/workflows/check.yml/badge.svg)](https://github.com/cyberpsychodev/strata-json/actions/workflows/check.yml)
[![Release](https://img.shields.io/github/v/release/cyberpsychodev/strata-json)](https://github.com/cyberpsychodev/strata-json/releases/latest)
[![MIT](https://img.shields.io/badge/license-MIT-68f0c2)](LICENSE)

**[Download for Windows x64](https://github.com/cyberpsychodev/strata-json/releases/latest/download/strata-windows-x64.zip)** · [Releases](https://github.com/cyberpsychodev/strata-json/releases) · [Türkçe](README.tr.md)

![Strata native desktop showing eight fields from 1,200 synthetic inference records](docs/overview.png)

## Try it in a minute

1. Extract the Windows ZIP and double-click **strata.exe**. The desktop app uses egui and OpenGL. No Rust installation, browser or local server is required.
2. Select **Mixed**. The example contains numbers and strings in `latency_ms`. Averaging this field without checking the types would fail.
3. Choose **Open file**, drop [events.ndjson](examples/events.ndjson) onto the window or paste JSON. Click **Filled** to sort by coverage.
4. **Export report** saves the complete field summary as JSON. Filters affect the view only.

<details>
<summary>What should the three-record sample show?</summary>

![Example input loaded in Strata](docs/sample.png)

The first record has a score, the second explicitly sets it to null and the third omits the key. These three states appear separately.

```json
{"name":"score","types":["number"],"filled":1,"nulls":1,"missing":1}
```

</details>

## Command line

Run these commands from the extracted folder in PowerShell.

```powershell
.\strata-json.exe events.ndjson
Get-Content -Raw events.ndjson | .\strata-json.exe -
.\strata-json.exe --help
```

The CLI writes JSON to stdout and errors to stderr. Invalid input returns a nonzero exit code. The Linux container reads stdin by default.

```sh
docker run --rm -i ghcr.io/cyberpsychodev/strata-json:v0.2.0 < examples/events.ndjson
```

## Build from source

Install stable [Rust](https://rustup.rs/) and the platform build tools. On Windows, use the MSVC toolchain with C++ Build Tools.

```sh
git clone https://github.com/cyberpsychodev/strata-json.git
cd strata-json
cargo run --locked
cargo run --locked --no-default-features --bin strata-json -- examples/events.ndjson
```

## How coverage works

The profiler counts every present, non-null value, including zero, false and empty strings. Coverage is the number of filled cells divided by the number of records times the number of distinct fields. A mixed field contains at least two non-null types. Integers and decimals count as numbers.

Input can be a single object, an array of objects or one object per nonblank line. The limits are 5 MiB of UTF-8 and 2,000 distinct top-level fields. Nested objects and arrays are classified without expanding them. Reports include field names, so review them before sharing.

## Development

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

[MIT license](LICENSE)
