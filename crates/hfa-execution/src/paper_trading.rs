use anyhow::Result;
use chrono::Utc;
use hfa_core::{ArbOpportunity, Balance, Trade, TradeStatus};
use rust_decimal::Decimal;
use std::sync::Arc;
use tokio::sync::Mutex;
use tracing::info;

/// Paper trading executor that simulates trades without real execution
pub struct PaperTradingExecutor {
    balance: Arc<Mutex<Balance>>,
    trade_log: Arc<Mutex<Vec<Trade>>>,
}

impl PaperTradingExecutor {
    pub fn new(initial_balance: Balance) -> Self {
        Self {
            balance: Arc::new(Mutex::new(initial_balance)),
            trade_log: Arc::new(Mutex::new(Vec::new())),
        }
    }

    /// Simulate executing a trade with parallel submission
    /// Both legs execute "simultaneously" (within same timestamp)
    pub async fn execute_trade(
        &self,
        opportunity: &ArbOpportunity,
        usdc_stake: f64,
        sportsbook_stake: f64,
    ) -> Result<(Trade, Trade)> {
        let start_time = std::time::Instant::now();

        info!(
            "📝 [PAPER] Executing arbitrage (PARALLEL):\\n  \
             Market: {}\\n  \
             Polymarket: ${:.2} @ {:.3} (VWAP)\\n  \
             {}: ${:.2} @ {:.3}\\n  \
             Expected Edge: {:.2}%",
            opportunity.market_id.0,
            usdc_stake,
            opportunity.polymarket_price,  // This is now VWAP from detector
            opportunity.sportsbook_source.as_str(),
            sportsbook_stake,
            opportunity.sportsbook_price,
            opportunity.edge_percent
        );

        // Simulate parallel submission: Both legs submitted at same time
        // In real execution, these would be tokio::join!() calls
        let submission_time = Utc::now();

        // Update balance (deducting costs)
        let mut balance = self.balance.lock().await;
        balance.usdc -= Decimal::from_f64_retain(usdc_stake).unwrap_or(Decimal::ZERO);

        match opportunity.sportsbook_source {
            hfa_core::BookmakerSource::Bet9ja | hfa_core::BookmakerSource::SportyBet => {
                balance.naira -= Decimal::from_f64_retain(sportsbook_stake).unwrap_or(Decimal::ZERO);
            }
            hfa_core::BookmakerSource::OneXBet => {
                balance.ruble -= Decimal::from_f64_retain(sportsbook_stake).unwrap_or(Decimal::ZERO);
            }
            _ => {}
        }

        drop(balance);

        // Simulate network latency (5-10ms for parallel submission)
        tokio::time::sleep(tokio::time::Duration::from_millis(7)).await;

        // Both trades "fill" at nearly the same time (simulating atomic execution)
        let fill_time = submission_time + chrono::Duration::milliseconds(10);

        // Create trade records with VWAP pricing
        let pm_trade = Trade {
            id: format!("paper-pm-{}", uuid::Uuid::new_v4()),
            market_id: opportunity.market_id.clone(),
            outcome_id: opportunity.outcome_id.clone(),
            source: hfa_core::BookmakerSource::Polymarket,
            stake: usdc_stake,
            price: opportunity.polymarket_price,  // VWAP price from detector
            status: TradeStatus::Filled,
            submitted_at: submission_time,
            filled_at: Some(fill_time),
            tx_hash: None,
        };

        let sb_trade = Trade {
            id: format!("paper-sb-{}", uuid::Uuid::new_v4()),
            market_id: opportunity.market_id.clone(),
            outcome_id: opportunity.outcome_id.clone(),
            source: opportunity.sportsbook_source,
            stake: sportsbook_stake,
            price: opportunity.sportsbook_price,
            status: TradeStatus::Filled,
            submitted_at: submission_time,  // Same submission time!
            filled_at: Some(fill_time),     // Same fill time!
            tx_hash: None,
        };

        // Log trades
        let mut log = self.trade_log.lock().await;
        log.push(pm_trade.clone());
        log.push(sb_trade.clone());

        let elapsed = start_time.elapsed();
        info!(
            "✅ [PAPER] Both legs executed in {:.0}ms (parallel)",
            elapsed.as_millis()
        );

        Ok((pm_trade, sb_trade))
    }

    /// Get current balance
    pub async fn get_balance(&self) -> Balance {
        self.balance.lock().await.clone()
    }

    /// Get all executed trades
    pub async fn get_trade_log(&self) -> Vec<Trade> {
        self.trade_log.lock().await.clone()
    }

    /// Calculate P&L from trade log
    pub async fn calculate_pnl(&self) -> f64 {
        let trades = self.trade_log.lock().await;
        
        // This is simplified - in reality you'd track settlements
        let total_profit: f64 = trades
            .iter()
            .map(|t| {
                // Estimate profit based on edge
                t.stake * 0.02 // Assume 2% average edge
            })
            .sum();

        total_profit
    }
}

// Add uuid to Cargo.toml
use uuid::Uuid;
