use alloy::primitives::{Address, U256, address};
use alloy::sol_types::eip712_domain;
use serde::{Deserialize, Serialize};

/// Polymarket CLOB domain for EIP-712 signing
/// Chain ID: 137 (Polygon mainnet)
pub const POLYMARKET_DOMAIN: alloy::sol_types::Eip712Domain = eip712_domain! {
    name: "Polymarket CTF Exchange",
    version: "1",
    chain_id: 137,
    verifying_contract: address!("0x4bFb41d5B3570DeFd03C39a9A4D8dE6Bd8B8982E"),
};

/// Order side (BUY or SELL)
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum Side {
    Buy,
    Sell,
}

impl Side {
    pub fn to_u8(&self) -> u8 {
        match self {
            Side::Buy => 0,
            Side::Sell => 1,
        }
    }
}

/// Order type
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum OrderType {
    GTC,  // Good Till Cancelled
    FOK,  // Fill Or Kill
    GTD,  // Good Till Date
}

/// Polymarket order structure for EIP-712 signing
/// 
/// Based on the Polymarket CLOB API specification
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolymarketOrder {
    /// Maker address (your wallet)
    pub maker: Address,
    
    /// Taker address (0x0 for any taker)
    pub taker: Address,
    
    /// Token ID (condition token)
    pub token_id: U256,
    
    /// Maker amount (in USDC, 6 decimals)
    pub maker_amount: U256,
    
    /// Taker amount (in shares)
    pub taker_amount: U256,
    
    /// Side (0 = BUY, 1 = SELL)
    pub side: u8,
    
    /// Fee rate basis points (e.g., 50 = 0.5%)
    pub fee_rate_bps: U256,
    
    /// Nonce (unique per order)
    pub nonce: U256,
    
    /// Signer address (usually same as maker)
    pub signer: Address,
    
    /// Expiration timestamp (Unix seconds)
    pub expiration: U256,
    
    /// Signature expiration (Unix seconds)
    pub signature_expiration: U256,
}

impl PolymarketOrder {
    /// Create a new BUY order
    pub fn new_buy(
        maker: Address,
        token_id: U256,
        price: f64,      // Price in probability (0.0 - 1.0)
        size: f64,       // Size in USDC (e.g., 50.0)
        nonce: u64,
        expiration_seconds: u64,
    ) -> Self {
        // Convert price and size to on-chain amounts
        // Polymarket uses 6 decimals for USDC
        let size_scaled = (size * 1_000_000.0) as u64;
        let shares = ((size / price) * 1_000_000.0) as u64;
        
        Self {
            maker,
            taker: Address::ZERO,  // Any taker
            token_id,
            maker_amount: U256::from(size_scaled),    // USDC amount
            taker_amount: U256::from(shares),          // Share amount
            side: Side::Buy.to_u8(),
            fee_rate_bps: U256::from(50),              // 0.5% taker fee
            nonce: U256::from(nonce),
            signer: maker,
            expiration: U256::from(expiration_seconds),
            signature_expiration: U256::from(expiration_seconds),
        }
    }

    /// Create a new SELL order
    pub fn new_sell(
        maker: Address,
        token_id: U256,
        price: f64,
        size: f64,
        nonce: u64,
        expiration_seconds: u64,
    ) -> Self {
        let size_scaled = (size * 1_000_000.0) as u64;
        let shares = ((size / price) * 1_000_000.0) as u64;
        
        Self {
            maker,
            taker: Address::ZERO,
            token_id,
            maker_amount: U256::from(shares),          // Share amount (what we give)
            taker_amount: U256::from(size_scaled),    // USDC amount (what we get)
            side: Side::Sell.to_u8(),
            fee_rate_bps: U256::from(50),
            nonce: U256::from(nonce),
            signer: maker,
            expiration: U256::from(expiration_seconds),
            signature_expiration: U256::from(expiration_seconds),
        }
    }

    /// Convert to JSON for API submission
    pub fn to_api_json(&self) -> serde_json::Value {
        serde_json::json!({
            "maker": format!("{:?}", self.maker),
            "taker": format!("{:?}", self.taker),
            "tokenId": self.token_id.to_string(),
            "makerAmount": self.maker_amount.to_string(),
            "takerAmount": self.taker_amount.to_string(),
            "side": if self.side == 0 { "BUY" } else { "SELL" },
            "feeRateBps": self.fee_rate_bps.to_string(),
            "nonce": self.nonce.to_string(),
            "signer": format!("{:?}", self.signer),
            "expiration": self.expiration.to_string(),
            "signatureExpiration": self.signature_expiration.to_string(),
        })
    }
}

/// Response from Polymarket CLOB API after order submission
#[derive(Debug, Clone, Deserialize)]
pub struct OrderResponse {
    pub order_id: String,
    pub status: String,
    pub created_at: String,
}

/// Order status from API
#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum ApiOrderStatus {
    Live,
    Matched,
    Canceled,
    Expired,
}
