use anyhow::{Context, Result};
use alloy::signers::{local::PrivateKeySigner, Signer};
use alloy::primitives::{Address, U256};
use hfa_core::{ArbOpportunity, Trade, TradeStatus};
use reqwest::Client;
use std::str::FromStr;
use tracing::info;
use chrono::Utc;

use crate::polymarket_types::{PolymarketOrder, OrderResponse, ApiOrderStatus, Side, POLYMARKET_DOMAIN};

/// Polymarket executor using alloy-rs for EIP-712 signing
pub struct PolymarketExecutor {
    signer: PrivateKeySigner,
    client: Client,
    clob_api_url: String,
    nonce_counter: std::sync::atomic::AtomicU64,
}

impl PolymarketExecutor {
    pub fn new(private_key: String, clob_api_url: String) -> Result<Self> {
        // Parse private key
        let signer = PrivateKeySigner::from_str(&private_key)
            .context("Failed to parse private key")?;

        info!("Polymarket executor initialized for address: {:?}", signer.address());

        Ok(Self {
            signer,
            client: Client::new(),
            clob_api_url,
            nonce_counter: std::sync::atomic::AtomicU64::new(0),
        })
    }

    /// Execute a BUY trade on Polymarket
    ///
    /// This places a limit order on the CLOB (Central Limit Order Book)
    pub async fn execute_trade(
        &self,
        opportunity: &ArbOpportunity,
        stake: f64,
    ) -> Result<Trade> {
        info!(
            "📤 Executing Polymarket BUY order: Market {} Outcome {} Stake ${:.2} @ {:.3}",
            opportunity.market_id.0,
            opportunity.outcome_id.0,
            stake,
            opportunity.polymarket_price
        );

        // 1. Get token ID for this market/outcome
        let token_id = self.get_token_id(&opportunity.market_id.0, &opportunity.outcome_id.0).await?;

        // 2. Generate nonce
        let nonce = self.nonce_counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);

        // 3. Create order
        let expiration = (Utc::now().timestamp() + 3600) as u64; // 1 hour from now
        let order = PolymarketOrder::new_buy(
            self.signer.address(),
            token_id,
            opportunity.polymarket_price,
            stake,
            nonce,
            expiration,
        );

        // 4. Sign with EIP-712
        info!("Signing order with EIP-712...");
        let order_hash = self.hash_order(&order)?;
        let signature = self.signer.sign_hash(&order_hash).await?;

        info!("✓ Order signed: {:?}", signature);

        // 5. Submit to CLOB API
        let order_json = order.to_api_json();
        let signed_order = serde_json::json!({
            "order": order_json,
            "signature": format!("0x{}", hex::encode(signature.as_bytes())),
            "owner": format!("{:?}", self.signer.address()),
        });

        let response = self.client
            .post(&format!("{}/order", self.clob_api_url))
            .json(&signed_order)
            .send()
            .await
            .context("Failed to submit order to CLOB")?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            anyhow::bail!("Order submission failed: {}", error_text);
        }

        let order_response: OrderResponse = response.json().await
            .context("Failed to parse order response")?;

        info!("✅ Order submitted successfully: {}", order_response.order_id);

        // 6. Create trade record
        let trade = Trade {
            id: order_response.order_id.clone(),
            market_id: opportunity.market_id.clone(),
            outcome_id: opportunity.outcome_id.clone(),
            source: hfa_core::BookmakerSource::Polymarket,
            stake,
            price: opportunity.polymarket_price,
            status: TradeStatus::Submitted,
            submitted_at: Utc::now(),
            filled_at: None,
            tx_hash: Some(order_response.order_id),
        };

        Ok(trade)
    }

    /// Hash an order for EIP-712 signing
    fn hash_order(&self, order: &PolymarketOrder) -> Result<alloy::primitives::FixedBytes<32>> {
        // EIP-712 structured data hashing
        // This is a simplified version - in production you'd use the exact struct
        // that matches Polymarket's smart contract
        
        use alloy::primitives::keccak256;
        
        // Type hash for the Order struct
        let type_hash = keccak256(
            "Order(address maker,address taker,uint256 tokenId,uint256 makerAmount,uint256 takerAmount,uint8 side,uint256 feeRateBps,uint256 nonce,address signer,uint256 expiration,uint256 signatureExpiration)"
        );

        // Encode order data
        let mut encoded = Vec::new();
        encoded.extend_from_slice(type_hash.as_slice());
        encoded.extend_from_slice(order.maker.as_slice());
        encoded.extend_from_slice(order.taker.as_slice());
        
        // Note: This is simplified. In production, use alloy's sol! macro
        // to auto-generate the correct encoding
        
        let struct_hash = keccak256(&encoded);
        
        // EIP-712 domain separator
        let domain_separator = self.compute_domain_separator()?;
        
        // Final hash: keccak256("\x19\x01" || domainSeparator || structHash)
        let mut final_message = Vec::new();
        final_message.push(0x19);
        final_message.push(0x01);
        final_message.extend_from_slice(domain_separator.as_slice());
        final_message.extend_from_slice(struct_hash.as_slice());
        
        Ok(keccak256(&final_message))
    }

    /// Compute EIP-712 domain separator
    fn compute_domain_separator(&self) -> Result<alloy::primitives::FixedBytes<32>> {
        use alloy::primitives::keccak256;
        
        let type_hash = keccak256(
            "EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)"
        );
        
        let name_hash = keccak256("Polymarket CTF Exchange");
        let version_hash = keccak256("1");
        
        // Polygon chain ID: 137
        let chain_id = U256::from(137);
        
        // CTF Exchange contract address
        let verifying_contract = Address::from_str("0x4bFb41d5B3570DeFd03C39a9A4D8dE6Bd8B8982E")?;
        
        // Simplified encoding - in production use proper ABI encoding
        let mut encoded = Vec::new();
        encoded.extend_from_slice(type_hash.as_slice());
        encoded.extend_from_slice(name_hash.as_slice());
        encoded.extend_from_slice(version_hash.as_slice());
        
        Ok(keccak256(&encoded))
    }

    /// Get token ID for a market/outcome pair
    async fn get_token_id(&self, market_id: &str, outcome_id: &str) -> Result<U256> {
        // Query Polymarket API for token ID
        let response = self.client
            .get(&format!("{}/markets/{}", self.clob_api_url, market_id))
            .send()
            .await?;

        if !response.status().is_success() {
            anyhow::bail!("Failed to fetch market info for {}", market_id);
        }

        let market_data: serde_json::Value = response.json().await?;
        
        // Extract token ID from response
        // This structure depends on Polymarket's API format
        let token_id_str = market_data["tokens"]
            .as_array()
            .and_then(|tokens| {
                tokens.iter().find(|t| {
                    t["outcome"].as_str() == Some(outcome_id)
                })
            })
            .and_then(|token| token["token_id"].as_str())
            .context("Token ID not found in market data")?;

        U256::from_str(token_id_str).context("Failed to parse token ID")
    }

    /// Check order status
    pub async fn check_order_status(&self, order_id: &str) -> Result<ApiOrderStatus> {
        let response = self.client
            .get(&format!("{}/order/{}", self.clob_api_url, order_id))
            .send()
            .await?;

        if !response.status().is_success() {
            anyhow::bail!("Failed to fetch order status");
        }

        let order_data: serde_json::Value = response.json().await?;
        let status_str = order_data["status"].as_str()
            .context("Status field not found")?;

        serde_json::from_str(&format!("\"{}\"", status_str))
            .context("Failed to parse order status")
    }

    /// Cancel an order
    pub async fn cancel_order(&self, order_id: &str) -> Result<()> {
        info!("Cancelling order: {}", order_id);

        let response = self.client
            .delete(&format!("{}/order/{}", self.clob_api_url, order_id))
            .send()
            .await?;

        if !response.status().is_success() {
            let error_text = response.text().await?;
            anyhow::bail!("Failed to cancel order: {}", error_text);
        }

        info!("✓ Order cancelled successfully");
        Ok(())
    }
}

