use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Unique identifier for a betting market/event
#[derive(Debug, Clone, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarketId(pub String);

/// Represents a specific outcome within a market (e.g., "Team A wins", "Over 2.5 goals")
#[derive(Debug, Clone, Hash, PartialEq, Eq, Serialize, Deserialize)]
pub struct OutcomeId(pub String);

/// Source of the odds data
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BookmakerSource {
    Polymarket,
    Bet9ja,
    SportyBet,
    OneXBet,
}

impl BookmakerSource {
    pub fn as_str(&self) -> &str {
        match self {
            Self::Polymarket => "polymarket",
            Self::Bet9ja => "bet9ja",
            Self::SportyBet => "sportybet",
            Self::OneXBet => "1xbet",
        }
    }
}

/// A single price level in an order book
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceLevel {
    pub price: f64,
    pub quantity: f64,
}

/// Full order book with bid/ask depth
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrderBook {
    pub market_id: MarketId,
    pub outcome_id: OutcomeId,
    pub bids: Vec<PriceLevel>,  // Buy orders (sorted descending by price)
    pub asks: Vec<PriceLevel>,  // Sell orders (sorted ascending by price)
    pub timestamp: DateTime<Utc>,
}

/// A single odds quote from a bookmaker
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OddsQuote {
    pub market_id: MarketId,
    pub outcome_id: OutcomeId,
    pub source: BookmakerSource,
    pub implied_probability: f64,
    pub raw_odds: f64,
    pub liquidity_available: Option<f64>, // Available liquidity (for Polymarket)
    pub order_book: Option<OrderBook>,     // Full order book depth (if available)
    pub timestamp: DateTime<Utc>,
}

/// An arbitrage opportunity detected between two bookmakers
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ArbOpportunity {
    pub market_id: MarketId,
    pub outcome_id: OutcomeId,
    pub polymarket_price: f64,
    pub sportsbook_price: f64,
    pub sportsbook_source: BookmakerSource,
    pub edge_percent: f64, // Expected profit after fees
    pub recommended_stake_usdc: f64,
    pub recommended_stake_sportsbook: f64,
    pub detected_at: DateTime<Utc>,
}

/// Current balance across different currencies
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Balance {
    pub usdc: Decimal,
    pub naira: Decimal,
    pub ruble: Decimal,
    pub updated_at: DateTime<Utc>,
}

/// A position on a specific outcome
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub market_id: MarketId,
    pub outcome_id: OutcomeId,
    pub source: BookmakerSource,
    pub stake: f64,
    pub avg_price: f64,
    pub opened_at: DateTime<Utc>,
}

/// Status of a trade execution
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TradeStatus {
    Pending,
    Submitted,
    PartiallyFilled,
    Filled,
    Failed,
    Cancelled,
}

/// A trade execution record
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Trade {
    pub id: String,
    pub market_id: MarketId,
    pub outcome_id: OutcomeId,
    pub source: BookmakerSource,
    pub stake: f64,
    pub price: f64,
    pub status: TradeStatus,
    pub submitted_at: DateTime<Utc>,
    pub filled_at: Option<DateTime<Utc>>,
    pub tx_hash: Option<String>, // For Polymarket blockchain trades
}

/// Risk check result
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RiskCheckResult {
    Approved,
    Rejected(RiskRejectionReason),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RiskRejectionReason {
    InsufficientBalance,
    ExcessiveExposure,
    InsufficientLiquidity,
    EdgeTooSmall,
}

impl RiskCheckResult {
    pub fn is_approved(&self) -> bool {
        matches!(self, RiskCheckResult::Approved)
    }
}
