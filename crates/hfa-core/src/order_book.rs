use crate::{OrderBook, PriceLevel};

impl OrderBook {
    /// Estimate Volume-Weighted Average Price for buying a given quantity
    /// Walks through the ask side of the order book
    pub fn estimate_buy_vwap(&self, quantity: f64) -> Option<f64> {
        if quantity <= 0.0 {
            return None;
        }

        let mut remaining = quantity;
        let mut total_cost = 0.0;

        for level in &self.asks {
            let filled = remaining.min(level.quantity);
            total_cost += filled * level.price;
            remaining -= filled;

            if remaining <= 0.0 {
                return Some(total_cost / quantity);
            }
        }

        // Insufficient liquidity
        None
    }

    /// Estimate Volume-Weighted Average Price for selling a given quantity
    /// Walks through the bid side of the order book
    pub fn estimate_sell_vwap(&self, quantity: f64) -> Option<f64> {
        if quantity <= 0.0 {
            return None;
        }

        let mut remaining = quantity;
        let mut total_revenue = 0.0;

        for level in &self.bids {
            let filled = remaining.min(level.quantity);
            total_revenue += filled * level.price;
            remaining -= filled;

            if remaining <= 0.0 {
                return Some(total_revenue / quantity);
            }
        }

        // Insufficient liquidity
        None
    }

    /// Calculate expected slippage for a buy order
    /// Returns percentage difference between VWAP and best ask
    pub fn calculate_buy_slippage(&self, quantity: f64) -> Option<f64> {
        let best_ask = self.best_ask()?;
        let vwap = self.estimate_buy_vwap(quantity)?;

        Some((vwap - best_ask) / best_ask)
    }

    /// Calculate expected slippage for a sell order
    /// Returns percentage difference between best bid and VWAP
    pub fn calculate_sell_slippage(&self, quantity: f64) -> Option<f64> {
        let best_bid = self.best_bid()?;
        let vwap = self.estimate_sell_vwap(quantity)?;

        Some((best_bid - vwap) / best_bid)
    }

    /// Get total available liquidity at or better than a given price (buy side)
    pub fn available_liquidity_at_price(&self, max_price: f64) -> f64 {
        self.asks
            .iter()
            .filter(|level| level.price <= max_price)
            .map(|level| level.quantity)
            .sum()
    }

    /// Get the best bid price
    pub fn best_bid(&self) -> Option<f64> {
        self.bids.first().map(|level| level.price)
    }

    /// Get the best ask price
    pub fn best_ask(&self) -> Option<f64> {
        self.asks.first().map(|level| level.price)
    }

    /// Get the mid-price (average of best bid and best ask)
    pub fn mid_price(&self) -> Option<f64> {
        match (self.best_bid(), self.best_ask()) {
            (Some(bid), Some(ask)) => Some((bid + ask) / 2.0),
            _ => None,
        }
    }

    /// Get the spread (difference between best ask and best bid)
    pub fn spread(&self) -> Option<f64> {
        match (self.best_bid(), self.best_ask()) {
            (Some(bid), Some(ask)) => Some(ask - bid),
            _ => None,
        }
    }

    /// Get total liquidity on the bid side
    pub fn total_bid_liquidity(&self) -> f64 {
        self.bids.iter().map(|level| level.quantity).sum()
    }

    /// Get total liquidity on the ask side
    pub fn total_ask_liquidity(&self) -> f64 {
        self.asks.iter().map(|level| level.quantity).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{MarketId, OutcomeId};
    use chrono::Utc;

    fn create_test_order_book() -> OrderBook {
        OrderBook {
            market_id: MarketId("test-market".to_string()),
            outcome_id: OutcomeId("test-outcome".to_string()),
            bids: vec![
                PriceLevel { price: 0.50, quantity: 100.0 },
                PriceLevel { price: 0.49, quantity: 200.0 },
                PriceLevel { price: 0.48, quantity: 150.0 },
            ],
            asks: vec![
                PriceLevel { price: 0.51, quantity: 100.0 },
                PriceLevel { price: 0.52, quantity: 200.0 },
                PriceLevel { price: 0.53, quantity: 150.0 },
            ],
            timestamp: Utc::now(),
        }
    }

    #[test]
    fn test_best_prices() {
        let book = create_test_order_book();
        
        assert_eq!(book.best_bid(), Some(0.50));
        assert_eq!(book.best_ask(), Some(0.51));
        assert!((book.mid_price().unwrap() - 0.505).abs() < 0.0001);
        assert!((book.spread().unwrap() - 0.01).abs() < 0.0001);
    }

    #[test]
    fn test_buy_vwap_single_level() {
        let book = create_test_order_book();
        
        // Buy 50 tokens, all from first ask level at 0.51
        let vwap = book.estimate_buy_vwap(50.0).unwrap();
        assert!((vwap - 0.51).abs() < 0.0001);
    }

    #[test]
    fn test_buy_vwap_multiple_levels() {
        let book = create_test_order_book();
        
        // Buy 250 tokens: 100@0.51 + 150@0.52 = 51 + 78 = 129 total cost
        // VWAP = 129 / 250 = 0.516
        let vwap = book.estimate_buy_vwap(250.0).unwrap();
        assert!((vwap - 0.516).abs() < 0.0001);
    }

    #[test]
    fn test_buy_vwap_insufficient_liquidity() {
        let book = create_test_order_book();
        
        // Try to buy 500 tokens (only 450 available on ask side)
        let vwap = book.estimate_buy_vwap(500.0);
        assert!(vwap.is_none());
    }

    #[test]
    fn test_sell_vwap() {
        let book = create_test_order_book();
        
        // Sell 150 tokens: 100@0.50 + 50@0.49 = 50 + 24.5 = 74.5 total revenue
        // VWAP = 74.5 / 150 = 0.4967
        let vwap = book.estimate_sell_vwap(150.0).unwrap();
        assert!((vwap - 0.4967).abs() < 0.0001);
    }

    #[test]
    fn test_slippage_calculation() {
        let book = create_test_order_book();
        
        // Buy 250 tokens, VWAP = 0.516, best ask = 0.51
        // Slippage = (0.516 - 0.51) / 0.51 = 0.0118 (1.18%)
        let slippage = book.calculate_buy_slippage(250.0).unwrap();
        assert!((slippage - 0.0118).abs() < 0.0001);
    }

    #[test]
    fn test_available_liquidity_at_price() {
        let book = create_test_order_book();
        
        // At 0.51 or better: 100 tokens
        assert_eq!(book.available_liquidity_at_price(0.51), 100.0);
        
        // At 0.52 or better: 100 + 200 = 300 tokens
        assert_eq!(book.available_liquidity_at_price(0.52), 300.0);
        
        // At 0.60 or better: all asks = 450 tokens
        assert_eq!(book.available_liquidity_at_price(0.60), 450.0);
    }

    #[test]
    fn test_total_liquidity() {
        let book = create_test_order_book();
        
        assert_eq!(book.total_bid_liquidity(), 450.0);
        assert_eq!(book.total_ask_liquidity(), 450.0);
    }
}
