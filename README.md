# spans

A small distributed tracing server in Rust with a custom TCP text protocol and filesystem-backed storage.

## What it does

- Accepts span events over TCP (`SPAN` command).
- Persists spans per trace in `./dist/<trace_id>.log`.
- Returns a full trace on request (`TRACE` command).
- Provides a CLI tree visualizer with elapsed time (`end - start`) when timestamps are present.

## Requirements

- Rust (edition 2021)
- `nc` (netcat) for manual protocol testing and `gen-mock.sh`

## Run

Start the TCP server:

```bash
cargo run
```

The server listens on `127.0.0.1:3000`.

## Protocol

Each request is line-based:

1. Command name
2. Number of argument lines
3. `key:value` argument lines

### `SPAN` request

Stores a span.

Required args:

- `trace_id`
- `span_id`

Optional args:

- `parent_id`
- `start`
- `end`

Example:

```text
SPAN
5
trace_id:trace-1
span_id:span-2
parent_id:span-1
start:1700000010
end:1700000080
```

Success response:

```text
OK
```

### `TRACE` request

Returns all stored spans for one trace.

Required args:

- `trace_id`

Example request:

```text
TRACE
1
trace_id:trace-1
```

Example response:

```text
OK
TRACE
2
SPAN
4
trace_id:trace-1
span_id:span-1
start:1700000000
end:1700000100
SPAN
5
trace_id:trace-1
span_id:span-2
parent_id:span-1
start:1700000010
end:1700000080
```

## Quick test with netcat

Send a root span:

```bash
printf 'SPAN\n4\ntrace_id:trace-1\nspan_id:span-1\nstart:1700000000\nend:1700000100\n' | nc localhost 3000
```

Request the trace back:

```bash
printf 'TRACE\n1\ntrace_id:trace-1\n' | nc localhost 3000
```

## Generate mock spans

Use the provided script:

```bash
bash gen-mock.sh
```

It sends a small tree of spans for `trace-1` to `localhost:3000`.

## Visualize a trace in CLI mode

Run the app in CLI mode:

```bash
mode=cli trace_id=trace-1 cargo run
```

Example output shape:

```text
span-1 (100ms)
|\
| \
|  span-2 (70ms)
|  |\
|  | \
|  |  span-4 (10ms)
```

If `start` or `end` is missing or not parseable as integer, elapsed time is shown as `N/A`.

## Storage format

Spans are appended to per-trace log files:

- Path: `dist/<trace_id>.log`
- One span per line
- Field format: `key:value|key:value|...`

Example line:

```text
trace_id:trace-1|span_id:span-2|parent_id:span-1|start:1700000010|end:1700000080
```

## Project layout

- `src/main.rs`: entrypoint, server/CLI mode switch
- `src/tcp_server.rs`: TCP accept loop and per-client handling
- `src/msg_proto.rs`: protocol parsing and encoding
- `src/commander.rs`: command dispatch (`SPAN` / `TRACE`)
- `src/repository.rs`: filesystem repository
- `src/span_tree.rs`: span model and tree building
- `src/visualise.rs`: tree visualization logic
- `gen-mock.sh`: convenience script for local mock data

## Test

```bash
cargo test
```
