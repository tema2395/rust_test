use std::time::Duration;

use anyhow::{Context, Result};
use ethers::providers::{Http, Middleware, Provider};
use ethers::types::{Address, BlockId, TxHash, U256, U64};

#[derive(Clone, Debug)]
pub struct TxSummary {
    pub hash: TxHash,
    pub from: Address,
    pub to: Option<Address>,
    pub value: U256,
    pub block_number: Option<U64>,
}

/// Build a rate-limited HTTP provider from the RPC URL.
pub fn build_provider(rpc_url: &str) -> Result<Provider<Http>> {
    let provider = Provider::<Http>::try_from(rpc_url)
        .context("Failed to create HTTP provider from ETH_RPC_URL")?
        .interval(Duration::from_millis(200));
    Ok(provider)
}

/// Return the account balance for the given address.
pub async fn get_balance(provider: &Provider<Http>, address: Address) -> Result<U256> {
    let balance = provider
        .get_balance(address, None)
        .await
        .context("Failed to fetch balance")?;
    Ok(balance)
}

/// Fetch the most recent transactions touching the address by walking blocks backwards.
pub async fn get_recent_transactions(
    provider: &Provider<Http>,
    address: Address,
    limit: u64,
) -> Result<Vec<TxSummary>> {
    let mut collected: Vec<TxSummary> = Vec::new();
    let mut current_block = provider
        .get_block_number()
        .await
        .context("Failed to fetch latest block number")?
        .as_u64();

    while collected.len() < limit as usize {
        let block_id = BlockId::Number(current_block.into());
        let block_opt = provider
            .get_block_with_txs(block_id)
            .await
            .context("Failed to fetch block with transactions")?;

        if let Some(block) = block_opt {
            for tx in block.transactions {
                if collected.len() >= limit as usize {
                    break;
                }

                if tx.from == address || tx.to == Some(address) {
                    collected.push(TxSummary {
                        hash: tx.hash,
                        from: tx.from,
                        to: tx.to,
                        value: tx.value,
                        block_number: tx.block_number,
                    });
                }
            }
        }

        if current_block == 0 {
            break;
        }
        current_block -= 1;
    }

    Ok(collected)
}
