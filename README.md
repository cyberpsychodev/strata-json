# Strata
**Profile JSON and NDJSON locally with Rust.** Find missing keys, explicit nulls and mixed types in API responses, model outputs and event logs. Use the browser dashboard or pipe a report into your own tools.

![Strata dashboard showing field coverage for 1,200 inference events](docs/overview.png)

## Run

Install [stable Rust](https://rustup.rs/), then run these commands.

```sh
git clone https://github.com/cyberpsychodev/strata-json.git
cd strata-json
cargo run --locked
```

Open [127.0.0.1:7341](http://127.0.0.1:7341). The dashboard starts with synthetic inference events. Select **Mixed** to see why averaging `latency_ms` could fail. Drop [events.ndjson](examples/events.ndjson) onto the page to try a smaller example. **Export report** saves all field statistics, even with a filter applied.

The HTML, CSS and JavaScript ship inside the binary. The browser sends records only to the local Rust process. No external APIs, analytics or database.

## Command line

```sh
cargo run --quiet --locked -- examples/events.ndjson > report.json
```

Passing a path prints a JSON report and exits. Invalid data returns a nonzero exit code. The sample has three records. Its `score` field illustrates the difference between a null value and an absent key.

```json
{"name":"score","types":["number"],"filled":1,"nulls":1,"missing":1}
```

<img src="docs/mobile.png" width="270" align="right" alt="Incomplete fields on a narrow screen">

## Reading the results

- **Filled** counts present, non-null values. Zero, false and empty strings count as filled.
- **Mixed** flags more than one non-null type. Integers and decimals both count as numbers.
- **Incomplete** includes any field with a missing key or null.
- **Overall coverage** divides filled cells by records × distinct fields.

Reports contain field names and aggregate counts. Review field names before sharing.

## Scope

Accepts a single object, an array of objects or one object per nonblank line. UTF-8, up to 5 MiB and 2,000 distinct top-level fields. Nested arrays and objects are classified without expanding them. Input is parsed in memory. Run the dashboard on a trusted local machine.

## Development

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
```

[MIT license](LICENSE)

