# cpustat-sampler

`cpustat` samples the aggregate CPU counters in `/proc/stat` and prints the busy percentage between consecutive reads. It is a small Linux-only utility with no dependencies outside the Rust standard library.

## Why

Raw `/proc/stat` counters are monotonic totals. To see what a machine is doing right now, you need two samples and the difference between them. This tool keeps that loop short.

## Behavior

- Reads only the aggregate `cpu` line, not per-core `cpu0`... lines.
- Computes busy time as total minus idle and iowait.
- Prints one line per sample after the initial baseline read.
- Uses saturating subtraction so counter resets do not panic.
- Reports `n/a` when the interval contains no measurable CPU time.
- Requires `--interval` and `--count` values greater than zero.

## Usage

```sh
cargo run -- --interval 1 --count 3
```

Example output:

```text
 1  12.40% busy total=250 idle=219
 2   9.80% busy total=255 idle=230
 3  14.10% busy total=248 idle=213
```

Defaults are `--interval 1` and `--count 3`.

## Caveats

- Linux only: the sampler reads `/proc/stat`.
- The first read is a baseline and is never printed.
- Idle includes both `idle` and `iowait` fields.
- Very short intervals can show noisy percentages because the counters move slowly.

## Tests

```sh
cargo test
```
