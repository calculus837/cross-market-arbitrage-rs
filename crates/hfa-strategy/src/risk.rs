use hfa_core::{
    ArbOpportunity, Balance, Position, RiskCheckResult, config::RiskConfig, RiskRejectionReason,
};
use std::collections::HashMap;
use tracing::{info, warn};

/// Risk manager that validates trades before execution
pub struct RiskManager {
    config: RiskConfig,
    current_balance: Balance,
    open_positions: HashMap<String, Position>,
}

impl RiskManager {
    pub fn new(config: RiskConfig, initial_balance: Balance) -> Self {
        Self {
            config,
            current_balance: initial_balance,
            open_positions: HashMap::new(),
        }
    }

    /// Check if an arbitrage opportunity passes all risk checks
    pub fn check_opportunity(
        &self,
        opportunity: &ArbOpportunity,
    ) -> RiskCheckResult {
        // 1. Edge check
        if opportunity.edge_percent < self.config.min_edge_percent {
            return RiskCheckResult::Rejected(RiskRejectionReason::EdgeTooSmall);
        }

        // 2. Calculate optimal stake using Kelly Criterion
        let (usdc_stake, sportsbook_stake) = self.calculate_kelly_stake(opportunity);

        // 3. Balance check
        if !self.has_sufficient_balance(usdc_stake, sportsbook_stake, &opportunity.sportsbook_source) {
            return RiskCheckResult::Rejected(RiskRejectionReason::InsufficientBalance);
        }

        // 4. Exposure check
        if !self.is_within_exposure_limits(usdc_stake) {
            return RiskCheckResult::Rejected(RiskRejectionReason::ExcessiveExposure);
        }

        info!(
            "✅ Risk check passed: USDC ${:.2}, Edge {:.2}%",
            usdc_stake, opportunity.edge_percent
        );

        RiskCheckResult::Approved
    }

    /// Calculate optimal stake using fractional Kelly Criterion
    ///
    /// Kelly formula: f* = (bp - q) / b
    /// where:
    /// - b = odds received on the bet (net odds)
    /// - p = probability of winning
    /// - q = probability of losing (1 - p)
    /// - f* = fraction of bankroll to bet
    fn calculate_kelly_stake(&self, opportunity: &ArbOpportunity) -> (f64, f64) {
        let edge = opportunity.edge_percent / 100.0;
        let win_prob = opportunity.sportsbook_price;
        let lose_prob = 1.0 - win_prob;

        // Net odds on Polymarket
        let net_odds = if opportunity.polymarket_price > 0.0 {
            (1.0 / opportunity.polymarket_price) - 1.0
        } else {
            0.0
        };

        // Kelly fraction
        let kelly_fraction = if net_odds > 0.0 {
            (net_odds * win_prob - lose_prob) / net_odds
        } else {
            0.0
        };

        // Apply fractional Kelly (e.g., 25% of full Kelly for safety)
        let adjusted_kelly = kelly_fraction * self.config.kelly_fraction;

        // Calculate stake as percentage of bankroll
        let total_bankroll = self.current_balance.usdc.to_string().parse::<f64>().unwrap_or(0.0);
        let max_position_value = total_bankroll * (self.config.max_position_percent / 100.0);

        // Take the minimum of Kelly and max position size
        let usdc_stake = (adjusted_kelly * total_bankroll).min(max_position_value).max(10.0);

        // Corresponding sportsbook stake (based on edge calculation)
        let sportsbook_stake = usdc_stake * (opportunity.polymarket_price / opportunity.sportsbook_price);

        (usdc_stake, sportsbook_stake)
    }

    /// Check if we have sufficient balance for the trade
    fn has_sufficient_balance(
        &self,
        usdc_stake: f64,
        sportsbook_stake: f64,
        source: &hfa_core::BookmakerSource,
    ) -> bool {
        let usdc_available = self.current_balance.usdc.to_string().parse::<f64>().unwrap_or(0.0);
        
        if usdc_stake > usdc_available {
            warn!("Insufficient USDC: need ${:.2}, have ${:.2}", usdc_stake, usdc_available);
            return false;
        }

        // Check sportsbook currency balance
        match source {
            hfa_core::BookmakerSource::Bet9ja | hfa_core::BookmakerSource::SportyBet => {
                let naira_available = self.current_balance.naira.to_string().parse::<f64>().unwrap_or(0.0);
                if sportsbook_stake > naira_available {
                    warn!("Insufficient Naira: need ₦{:.2}, have ₦{:.2}", sportsbook_stake, naira_available);
                    return false;
                }
            }
            hfa_core::BookmakerSource::OneXBet => {
                let ruble_available = self.current_balance.ruble.to_string().parse::<f64>().unwrap_or(0.0);
                if sportsbook_stake > ruble_available {
                    warn!("Insufficient Rubles: need ₽{:.2}, have ₽{:.2}", sportsbook_stake, ruble_available);
                    return false;
                }
            }
            _ => {}
        }

        true
    }

    /// Check if adding this position would exceed exposure limits
    fn is_within_exposure_limits(&self, new_stake: f64) -> bool {
        let total_bankroll = self.current_balance.usdc.to_string().parse::<f64>().unwrap_or(0.0);
        
        // Sum up all open positions
        let current_exposure: f64 = self.open_positions
            .values()
            .map(|pos| pos.stake)
            .sum();

        let total_exposure = current_exposure + new_stake;
        let exposure_percent = (total_exposure / total_bankroll) * 100.0;

        if exposure_percent > self.config.max_total_exposure {
            warn!(
                "Exposure limit exceeded: {:.1}% > {:.1}%",
                exposure_percent, self.config.max_total_exposure
            );
            return false;
        }

        true
    }

    /// Update balance after a trade
    pub fn update_balance(&mut self, new_balance: Balance) {
        self.current_balance = new_balance;
    }

    /// Add an open position
    pub fn add_position(&mut self, position: Position) {
        let key = format!("{}:{}", position.market_id.0, position.outcome_id.0);
        self.open_positions.insert(key, position);
    }

    /// Remove a closed position
    pub fn remove_position(&mut self, market_id: &str, outcome_id: &str) {
        let key = format!("{}:{}", market_id, outcome_id);
        self.open_positions.remove(&key);
    }

    /// Get current balance
    pub fn get_balance(&self) -> &Balance {
        &self.current_balance
    }

    /// Get all open positions
    pub fn get_positions(&self) -> Vec<&Position> {
        self.open_positions.values().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use hfa_core::{BookmakerSource, MarketId, OutcomeId, config::{RiskConfig, TransactionCosts}};
    use rust_decimal::Decimal;

    fn mock_config() -> RiskConfig {
        RiskConfig {
            min_edge_percent: 2.0,
            max_position_percent: 10.0,
            kelly_fraction: 0.25,
            max_total_exposure: 80.0,
            transaction_costs: TransactionCosts {
                polygon_gas_gwei: 50.0,
                polymarket_maker_fee: 0.002,
                polymarket_taker_fee: 0.005,
                sportsbook_margin: 0.05,
            },
        }
    }

    fn mock_balance() -> Balance {
        Balance {
            usdc: Decimal::from(1000),
            naira: Decimal::from(500000),
            ruble: Decimal::from(50000),
            updated_at: Utc::now(),
        }
    }

    #[test]
    fn test_risk_check_approval() {
        let risk_manager = RiskManager::new(mock_config(), mock_balance());

        let opportunity = ArbOpportunity {
            market_id: MarketId("test".to_string()),
            outcome_id: OutcomeId("home".to_string()),
            polymarket_price: 0.45,
            sportsbook_price: 0.55,
            sportsbook_source: BookmakerSource::Bet9ja,
            edge_percent: 3.0,
            recommended_stake_usdc: 0.0,
            recommended_stake_sportsbook: 0.0,
            detected_at: Utc::now(),
        };

        let result = risk_manager.check_opportunity(&opportunity);
        assert!(result.is_approved());
    }

    #[test]
    fn test_risk_check_edge_too_small() {
        let risk_manager = RiskManager::new(mock_config(), mock_balance());

        let opportunity = ArbOpportunity {
            market_id: MarketId("test".to_string()),
            outcome_id: OutcomeId("home".to_string()),
            polymarket_price: 0.49,
            sportsbook_price: 0.50,
            sportsbook_source: BookmakerSource::Bet9ja,
            edge_percent: 1.0, // Below 2% threshold
            recommended_stake_usdc: 0.0,
            recommended_stake_sportsbook: 0.0,
            detected_at: Utc::now(),
        };

        let result = risk_manager.check_opportunity(&opportunity);
        assert!(!result.is_approved());
    }
}
