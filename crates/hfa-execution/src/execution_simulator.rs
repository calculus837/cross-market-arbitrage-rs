use anyhow::Result;
use hfa_core::{ArbOpportunity, OrderBook};

/// Pre-flight simulation result
#[derive(Debug, Clone)]
pub struct ExecutionSimulation {
    pub polymarket_vwap: f64,
    pub sportsbook_price: f64,
    pub total_cost_usdc: f64,
    pub expected_payout_usdc: f64,
    pub net_profit_usdc: f64,
    pub slippage_percent: f64,
    pub is_profitable: bool,
}

/// Simulate execution of an arbitrage opportunity
/// Returns expected profit/loss based on current order book
pub fn simulate_execution(
    opportunity: &ArbOpportunity,
    order_book: Option<&OrderBook>,
    usdc_stake: f64,
) -> ExecutionSimulation {
    // Calculate VWAP execution price if order book available
    let pm_execution_price = if let Some(book) = order_book {
        // Use VWAP for realistic fill price
        book.estimate_buy_vwap(usdc_stake)
            .unwrap_or(opportunity.polymarket_price)
    } else {
        // No order book, use quoted price
        opportunity.polymarket_price
    };

    // Calculate slippage
    let slippage = if let Some(book) = order_book {
        book.calculate_buy_slippage(usdc_stake).unwrap_or(0.0)
    } else {
        0.0
    };

    // Calculate costs and payouts
    let total_cost = usdc_stake; // Cost to buy on Polymarket
    
    // Expected payout if sportsbook wins (we bet YES)
    // If sportsbook has 55% probability, we expect to win 55% of the time
    // Payout = stake / price (e.g., $50 / 0.50 = $100 if we win)
    let polymarket_payout_if_win = usdc_stake / pm_execution_price;
    
    // Probability of winning (from sportsbook's perspective)
    let win_probability = opportunity.sportsbook_price;
    
    // Expected value = probability * payout
    let expected_payout = win_probability * polymarket_payout_if_win;
    
    // Net profit = expected payout - cost
    let net_profit = expected_payout - total_cost;
    
    // Profit threshold: $0.50 minimum
    let is_profitable = net_profit > 0.50 && slippage < 0.02;

    ExecutionSimulation {
        polymarket_vwap: pm_execution_price,
        sportsbook_price: opportunity.sportsbook_price,
        total_cost_usdc: total_cost,
        expected_payout_usdc: expected_payout,
        net_profit_usdc: net_profit,
        slippage_percent: slippage * 100.0,
        is_profitable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hfa_core::{MarketId, OutcomeId, BookmakerSource, PriceLevel};
    use chrono::Utc;

    #[test]
    fn test_simulation_without_order_book() {
        let opportunity = ArbOpportunity {
            market_id: MarketId("test".to_string()),
            outcome_id: OutcomeId("yes".to_string()),
            polymarket_price: 0.45,
            sportsbook_price: 0.55,
            sportsbook_source: BookmakerSource::Bet9ja,
            edge_percent: 10.0,
            recommended_stake_usdc: 100.0,
            recommended_stake_sportsbook: 0.0,
            detected_at: Utc::now(),
        };

        let sim = simulate_execution(&opportunity, None, 100.0);

        // With no order book, should use quoted price
        assert_eq!(sim.polymarket_vwap, 0.45);
        assert_eq!(sim.slippage_percent, 0.0);
        
        // Expected payout: (100 / 0.45) * 0.55 = 222.22 * 0.55 = 122.22
        // Net profit: 122.22 - 100 = 22.22 (profitable!)
        assert!(sim.net_profit_usdc > 0.0);
        assert!(sim.is_profitable);
    }

    #[test]
    fn test_simulation_with_order_book() {
        let opportunity = ArbOpportunity {
            market_id: MarketId("test".to_string()),
            outcome_id: OutcomeId("yes".to_string()),
            polymarket_price: 0.45,
            sportsbook_price: 0.55,
            sportsbook_source: BookmakerSource::Bet9ja,
            edge_percent: 10.0,
            recommended_stake_usdc: 100.0,
            recommended_stake_sportsbook: 0.0,
            detected_at: Utc::now(),
        };

        let order_book = OrderBook {
            market_id: MarketId("test".to_string()),
            outcome_id: OutcomeId("yes".to_string()),
            bids: vec![],
            asks: vec![
                PriceLevel { price: 0.45, quantity: 50.0 },
                PriceLevel { price: 0.46, quantity: 100.0 },
            ],
            timestamp: Utc::now(),
        };

        let sim = simulate_execution(&opportunity, Some(&order_book), 100.0);

        // VWAP: (50*0.45 + 50*0.46) / 100 = 0.455
        assert!((sim.polymarket_vwap - 0.455).abs() < 0.001);
    }
}
