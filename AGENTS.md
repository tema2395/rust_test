# AGENTS.md

## Project goals

- Build small, production-ready Web3 tools in Rust.
- Focus on Ethereum-compatible chains (EVM) for now.
- Prioritize clear, idiomatic Rust.

## Tech stack

- Language: Rust (edition 2021 or newer)
- Build tool: Cargo
- Async runtime: `tokio`
- Web3 crate: `ethers` (ethers-rs)
- Other crates:
  - `anyhow` for error handling
  - `dotenvy` for env vars
  - `clap` for CLI
  - `serde` / `serde_json` for JSON if needed

## Setup commands

- Install Rust toolchain:
  - `curl https://sh.rustup.rs -sSf | sh`
- Initialize project:
  - `cargo init --bin rust-web3-tool`
- Install dependencies:
  - `cargo build`

## Run commands

- Check build:
  - `cargo build`
- Run CLI:
  - `cargo run -- <args>`
- Example:
  - `ETH_RPC_URL=<your_rpc> cargo run -- balance 0xYourAddress`

## Code style

- Use `Result<T, anyhow::Error>` for fallible funcs.
- Avoid `unwrap`/`expect` в прод-коде, используй `?`.
- Разносить логику:
  - `src/main.rs` — CLI и парсинг аргументов.
  - `src/web3.rs` — логика работы с Ethereum.
  - `src/config.rs` — конфиг и env-переменные.

## Security

- Никогда не коммитить приватные ключи.
- RPC и ключи только через env:
  - `ETH_RPC_URL`, `PRIVATE_KEY` (если нужно).
- По умолчанию — read-only операции.
