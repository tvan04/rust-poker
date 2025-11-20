# rust-poker

Lightweight Texas Hold'em server and CLI client written in Rust.

## Description

`rust-poker` is a small implementation of a Texas Hold'em
engine with a TCP-based server and a terminal client. The project separates
core game logic (deck, hand evaluation, betting flow) from networking and
presentation. It uses `tokio` for async networking and `serde_json` with a
length-prefixed framing for exchanging JSON messages between server and
clients. It also uses `ratatui` for a clean user interface in the terminal. 

This repository provides two binaries (in the `rust-poker` crate): a
`server` that accepts player connections, and a `client` that runs a text
UI for a player to join a table and play.

## Features

- Multiplayer server with basic betting rounds (small/big blinds)
- Hand evaluation for 5/7-card combinations
- Length-prefixed JSON framing for robust TCP messaging
- Terminal client (TUI) for interactive play
- Unit and integration tests (see `tests/`)

## Prerequisites

- Rust toolchain (stable) and `cargo` installed. On macOS you can install
  Rust via `rustup`:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Installation / Build

From the repository root, build the project and both binaries:

```bash
cd rust-poker
cargo build --release --bins
```

For development builds (faster iteration):

```bash
cargo build
```

## Running

Start the server in a terminal (default binds to `127.0.0.1:7000`):

```bash
cd rust-poker
cargo run --bin server -- 127.0.0.1:7000
```

Open one or more additional terminals to run clients. Each client accepts
the server address and an optional player name:

```bash
cargo run --bin client -- 127.0.0.1:7000 Alice
cargo run --bin client -- 127.0.0.1:7000 Bob
```

The client runs an interactive terminal UI. Use the on-screen prompts to
take actions (call, raise, fold, etc.).

## Tests

Run the full test suite (unit + integration):

```bash
cd rust-poker
cargo test
```

There is an integration test that spawns an in-process server and two
clients to validate a simple end-to-end betting flow.

## Documentation

Generate API documentation from the doc comments with:

```bash
cd rust-poker
cargo doc --open
```

## Project Structure

- `src/` - library and binaries: core game logic under `core/`, network
  code under `network/`, and binaries under `src/bin/`.
- `tests/` - unit and integration tests used for CI and development.
- `Cargo.toml` - workspace crate for `rust-poker` and dependency manifest.
