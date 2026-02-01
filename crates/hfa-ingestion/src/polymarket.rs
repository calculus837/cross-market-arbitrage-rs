use anyhow::{Context, Result};
use chrono::Utc;
use futures::{SinkExt, StreamExt};
use hfa_core::{BookmakerSource, MarketId, OddsQuote, OutcomeId};
use serde::{Deserialize, Serialize};
use tokio::time::{sleep, Duration};
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tracing::{error, info, warn};

/// Polymarket CLOB WebSocket listener
pub struct PolymarketListener {
    ws_url: String,
}

#[derive(Debug, Deserialize)]
struct PolymarketOrderBook {
    market: String,
    asset_id: String,
    bids: Vec<OrderLevel>,
    asks: Vec<OrderLevel>,
    timestamp: i64,
}

#[derive(Debug, Deserialize)]
struct OrderLevel {
    price: String,
    size: String,
}

#[derive(Debug, Serialize)]
struct SubscribeMessage {
    #[serde(rename = "type")]
    msg_type: String,
    markets: Vec<String>,
}

impl PolymarketListener {
    pub fn new(ws_url: String) -> Self {
        Self { ws_url }
    }

    /// Start listening to Polymarket CLOB WebSocket
    /// Returns a stream of OddsQuote updates
    pub async fn listen(
        &self,
        market_ids: Vec<String>,
    ) -> Result<tokio::sync::mpsc::Receiver<OddsQuote>> {
        let (tx, rx) = tokio::sync::mpsc::channel(1000);
        let ws_url = self.ws_url.clone();
        let market_ids_clone = market_ids.clone();

        tokio::spawn(async move {
            loop {
                match Self::connect_and_stream(&ws_url, &market_ids_clone, tx.clone()).await {
                    Ok(_) => {
                        warn!("WebSocket connection closed cleanly");
                    }
                    Err(e) => {
                        error!("WebSocket error: {:#}", e);
                    }
                }

                info!("Reconnecting in 5 seconds...");
                sleep(Duration::from_secs(5)).await;
            }
        });

        Ok(rx)
    }

    async fn connect_and_stream(
        ws_url: &str,
        market_ids: &[String],
        tx: tokio::sync::mpsc::Sender<OddsQuote>,
    ) -> Result<()> {
        info!("Connecting to Polymarket CLOB at {}", ws_url);
        
        let (ws_stream, _) = connect_async(ws_url)
            .await
            .context("Failed to connect to WebSocket")?;

        info!("WebSocket connected");

        let (mut write, mut read) = ws_stream.split();

        // Subscribe to markets
        let subscribe_msg = SubscribeMessage {
            msg_type: "subscribe".to_string(),
            markets: market_ids.to_vec(),
        };

        let subscribe_json = serde_json::to_string(&subscribe_msg)?;
        write.send(Message::Text(subscribe_json)).await?;

        info!("Subscribed to {} markets", market_ids.len());

        // Process incoming messages
        while let Some(msg) = read.next().await {
            match msg {
                Ok(Message::Text(text)) => {
                    if let Err(e) = Self::process_message(&text, &tx).await {
                        warn!("Failed to process message: {:#}", e);
                    }
                }
                Ok(Message::Ping(data)) => {
                    write.send(Message::Pong(data)).await?;
                }
                Ok(Message::Close(_)) => {
                    info!("WebSocket closed by server");
                    break;
                }
                Err(e) => {
                    error!("WebSocket error: {:#}", e);
                    break;
                }
                _ => {}
            }
        }

        Ok(())
    }

    async fn process_message(
        text: &str,
        tx: &tokio::sync::mpsc::Sender<OddsQuote>,
    ) -> Result<()> {
        let orderbook_msg: PolymarketOrderBook = serde_json::from_str(text)?;

        // Parse ALL bid levels (not just first)
        let bids: Vec<hfa_core::PriceLevel> = orderbook_msg
            .bids
            .iter()
            .filter_map(|level| {
                let price = level.price.parse::<f64>().ok()?;
                let quantity = level.size.parse::<f64>().ok()?;
                Some(hfa_core::PriceLevel { price, quantity })
            })
            .collect();

        // Parse ALL ask levels (not just first)
        let asks: Vec<hfa_core::PriceLevel> = orderbook_msg
            .asks
            .iter()
            .filter_map(|level| {
                let price = level.price.parse::<f64>().ok()?;
                let quantity = level.size.parse::<f64>().ok()?;
                Some(hfa_core::PriceLevel { price, quantity })
            })
            .collect();

        // Create full order book
        let order_book = if !bids.is_empty() && !asks.is_empty() {
            Some(hfa_core::OrderBook {
                market_id: MarketId(orderbook_msg.market.clone()),
                outcome_id: OutcomeId(orderbook_msg.asset_id.clone()),
                bids,
                asks,
                timestamp: Utc::now(),
            })
        } else {
            None
        };

        // Calculate mid-price from best bid/ask
        let mid_price = order_book
            .as_ref()
            .and_then(|book| book.mid_price());

        if let Some(price) = mid_price {
            // Get total liquidity at best bid
            let liquidity_available = order_book
                .as_ref()
                .map(|book| book.total_bid_liquidity());

            let quote = OddsQuote {
                market_id: MarketId(orderbook_msg.market),
                outcome_id: OutcomeId(orderbook_msg.asset_id),
                source: BookmakerSource::Polymarket,
                implied_probability: price, // Polymarket prices are already probabilities
                raw_odds: price,
                liquidity_available,
                order_book, // ✅ Full order book attached
                timestamp: Utc::now(),
            };

            tx.send(quote).await.ok();
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    #[ignore] // Requires actual WebSocket connection
    async fn test_polymarket_listener() {
        let listener = PolymarketListener::new(
            "wss://clob.polymarket.com/ws/markets".to_string()
        );

        let mut rx = listener
            .listen(vec!["test-market-id".to_string()])
            .await
            .unwrap();

        // Listen for 10 seconds
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(10)) => {
                println!("Test completed");
            }
            Some(quote) = rx.recv() => {
                println!("Received quote: {:?}", quote);
            }
        }
    }
}
