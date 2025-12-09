use anyhow::{Context, Result};
use clap::{Parser, Subcommand};
use dotenvy::dotenv;
use ethers::types::Address;

mod web3;

// Examples:
// ETH_RPC_URL=https://rpc.ankr.com/eth cargo run -- balance 0x0000000000000000000000000000000000000000
// ETH_RPC_URL=https://rpc.ankr.com/eth cargo run -- txs 0x0000000000000000000000000000000000000000 --limit 3

#[derive(Parser)]
#[command(
    name = "rust-web3-tool",
    version,
    author,
    about = "Small CLI for basic Ethereum reads"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Print the ETH balance for the given address
    Balance {
        /// Address to query
        address: Address,
    },
    /// List the most recent transactions involving the address
    Txs {
        /// Address to inspect
        address: Address,
        /// How many transactions to return
        #[arg(long, default_value_t = 5, value_parser = clap::value_parser!(u64).range(1..=100))]
        limit: u64,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    dotenv().ok();

    let cli = Cli::parse();
    let rpc_url =
        std::env::var("ETH_RPC_URL").context("Set ETH_RPC_URL to your Ethereum RPC endpoint")?;
    let provider = web3::build_provider(&rpc_url)?;

    match cli.command {
        Commands::Balance { address } => {
            let balance = web3::get_balance(&provider, address).await?;
            let eth = ethers::utils::format_ether(balance);
            println!("Balance for {}: {} ETH", address, eth);
        }
        Commands::Txs { address, limit } => {
            let txs = web3::get_recent_transactions(&provider, address, limit).await?;
            if txs.is_empty() {
                println!("No transactions found for {}", address);
            } else {
                for tx in txs {
                    let to_display = tx
                        .to
                        .map(|addr| addr.to_string())
                        .unwrap_or_else(|| "contract creation".to_string());
                    let block_display = tx
                        .block_number
                        .map(|b| b.to_string())
                        .unwrap_or_else(|| "pending".to_string());
                    let value_eth = ethers::utils::format_ether(tx.value);

                    println!(
                        "- {hash} | from: {from} -> {to} | value: {value} ETH | block: {block}",
                        hash = tx.hash,
                        from = tx.from,
                        to = to_display,
                        value = value_eth,
                        block = block_display
                    );
                }
            }
        }
    }

    Ok(())
}
