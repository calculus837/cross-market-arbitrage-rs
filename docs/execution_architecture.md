# Execution Layer Architecture

## Overview

The execution layer is the "actuators" of the HFA system, responsible for placing trades on Polymarket and sportsbooks after opportunities are validated by the risk manager. It supports two execution modes:

1. **Live Mode**: Real trades on Polymarket CLOB via EIP-712 signed orders
2. **Paper Mode**: Simulated trades for testing and validation

## System Architecture

```mermaid
graph TD
    A[Risk Manager<br/>Approved Opportunity] -->|execute_trade| B{Execution<br/>Mode?}
    
    B -->|Live| C[PolymarketExecutor]
    B -->|Paper| D[PaperTradingExecutor]
    
    C -->|1. Create Order| E[PolymarketOrder]
    E -->|2. EIP-712 Sign| F[hash_order<br/>+ signer.sign]
    F -->|3. Submit| G[POST /orders<br/>CLOB API]
    G -->|4. Response| H[OrderResponse<br/>order_id]
    H -->|5. Monitor| I[check_order_status]
    I -->|Filled| J[Trade Record]
    I -->|Timeout| K[cancel_order]
    
    D -->|Simulate| L[Update Balance]
    L -->|Log| M[Trade Record]
    
    style C fill:#8b5cf6
    style D fill:#10b981
    style F fill:#ef4444
```

---

## 1. Polymarket Executor (Live Mode)

**File**: [`hfa-execution/src/polymarket.rs`](file:///C:/Users/Kabir/.gemini/antigravity/scratch/polymarket-hfa/crates/hfa-execution/src/polymarket.rs)

### EIP-712 Signing Process

**What is EIP-712?**

EIP-712 is an Ethereum standard for typed structured data hashing and signing. Unlike traditional message signing (EIP-191), it allows users to see exactly what they're signing in a human-readable format.

**Comparison**:

| EIP-191 (personal_sign) | EIP-712 (typed data) |
|------------------------|----------------------|
| `0x3a5f7d...` (opaque hex) | Shows: "Buy 50 USDC worth at 0.63 probability" |
| ⚠️ Phishing risk | ✅ User can verify exact parameters |
| Simple to implement | Requires domain + struct hashing |

### EIP-712 Implementation

#### Step 1: Domain Separator

The domain separator identifies the application and prevents cross-domain replay attacks.

**Code** ([`polymarket_types.rs:7-12`](file:///C:/Users/Kabir/.gemini/antigravity/scratch/polymarket-hfa/crates/hfa-execution/src/polymarket_types.rs#L7-L12)):
```rust
pub const POLYMARKET_DOMAIN: Eip712Domain = eip712_domain! {
    name: "Polymarket CTF Exchange",
    version: "1",
    chain_id: 137,  // Polygon mainnet
    verifying_contract: address!("0x4bFb41d5B3570DeFd03C39a9A4D8dE6Bd8B8982E"),
};
```

**Domain Separator Formula**:
```
domainSeparator = keccak256(
    keccak256("EIP712Domain(string name,string version,uint256 chainId,address verifyingContract)") ||
    keccak256("Polymarket CTF Exchange") ||
    keccak256("1") ||
    uint256(137) ||
    address(0x4bFb...82E)
)
```

#### Step 2: Struct Hash

The struct hash represents the order data in a canonical format.

**Order Type**:
```solidity
Order(
    address maker,
    address taker,
    uint256 tokenId,
    uint256 makerAmount,
    uint256 takerAmount,
    uint8 side,
    uint256 feeRateBps,
    uint256 nonce,
    address signer,
    uint256 expiration,
    uint256 signatureExpiration
)
```

**Struct Hash Formula**:
```
structHash = keccak256(
    typeHash ||
    abi.encode(order.maker, order.taker, order.tokenId, ...)
)
```

#### Step 3: Final Message Hash

**EIP-712 Final Hash** ([`polymarket.rs:145-152`](file:///C:/Users/Kabir/.gemini/antigravity/scratch/polymarket-hfa/crates/hfa-execution/src/polymarket.rs#L145-L152)):
```rust
let mut final_message = Vec::new();
final_message.push(0x19);  // EIP-712 magic byte
final_message.push(0x01);  // Version
final_message.extend_from_slice(domain_separator.as_slice());
final_message.extend_from_slice(struct_hash.as_slice());

let message_hash = keccak256(&final_message);
```

**Formula**:
```
messageHash = keccak256("\x19\x01" || domainSeparator || structHash)
```

#### Step 4: Signature Generation

**Using alloy-rs `Signer`** ([`polymarket.rs:85-107`](file:///C:/Users/Kabir/.gemini/antigravity/scratch/polymarket-hfa/crates/hfa-execution/src/polymarket.rs#L85-L107)):
```rust
let message_hash = self.hash_order(&order)?;
let signature = self.signer.sign_hash(&message_hash).await?;
```

**Output**: 65-byte signature (r, s, v)

---

### Order Lifecycle

#### 1. Order Creation

```rust
let order = PolymarketOrder::new_buy(
    maker,         // Your wallet address
    token_id,      // Condition token ID (from market)
    price,         // e.g., 0.63 (63% probability)
    size,          // e.g., 50.0 USDC
    nonce,         // Unique ID (timestamp + random)
    expiration,    // Unix timestamp (now + 1 hour)
);
```

**Price Calculation**:
- **BUY**: You give USDC, receive shares
  - `maker_amount` = stake in USDC (e.g., 50 * 10^6 = 50,000,000)
  - `taker_amount` = shares received (stake / price = 50 / 0.63 = 79.36 shares)

- **SELL**: You give shares, receive USDC
  - `maker_amount` = shares (calculated from position)
  - `taker_amount` = USDC received

#### 2. Order Submission

**HTTP Request**:
```http
POST https://clob.polymarket.com/orders
Content-Type: application/json

{
  "maker": "0x1234...5678",
  "taker": "0x0000...0000",
  "tokenId": "0xabcd...ef00",
  "makerAmount": "50000000",
  "takerAmount": "79365079",
  "side": "BUY",
  "feeRateBps": "50",
  "nonce": "1705422000123",
  "signer": "0x1234...5678",
  "expiration": "1705425600",
  "signatureExpiration": "1705425600",
  "signature": "0x3a2f..."
}
```

**Response**:
```json
{
  "order_id": "0x9876...4321",
  "status": "LIVE",
  "created_at": "2024-01-16T20:00:00Z"
}
```

#### 3. Order Status Monitoring

**Polling Strategy** (recommended):
```rust
loop {
    let status = executor.check_order_status(&order_id).await?;
    
    match status {
        ApiOrderStatus::Live => {
            // Still on order book, waiting for fill
            sleep(Duration::from_millis(500)).await;
        }
        ApiOrderStatus::Matched => {
            // Fully filled!
            return Ok(Trade { status: Filled, ... });
        }
        ApiOrderStatus::Expired | ApiOrderStatus::Canceled => {
            // Order no longer active
            return Err(...);
        }
    }
    
    // Timeout after 10 seconds
    if elapsed > Duration::from_secs(10) {
        executor.cancel_order(&order_id).await?;
        break;
    }
}
```

#### 4. Order Cancellation

**Cancel Request**:
```rust
async fn cancel_order(&self, order_id: &str) -> Result<()> {
    let url = format!("{}/orders/{}/cancel", self.clob_api_url, order_id);
    
    // Sign cancellation message
    let cancel_hash = keccak256(format!("Cancel order {}", order_id));
    let signature = self.signer.sign_hash(&cancel_hash).await?;
    
    self.client.post(&url)
        .json(&json!({ "signature": signature }))
        .send()
        .await?;
    
    Ok(())
}
```

---

## 2. Paper Trading Executor

**File**: [`hfa-execution/src/paper_trading.rs`](file:///C:/Users/Kabir/.gemini/antigravity/scratch/polymarket-hfa/crates/hfa-execution/src/paper_trading.rs)

### Purpose

Simulate trade execution without real API calls or fund transfers. Used for:
- Development and testing
- Strategy validation
- Dry-run before live deployment

### Architecture

**State Management**:
```rust
pub struct PaperTradingExecutor {
    balance: Arc<Mutex<Balance>>,       // Thread-safe balance
    trade_log: Arc<Mutex<Vec<Trade>>>,  // Trade history
}
```

**Why `Arc<Mutex>`?**
- `Arc`: Shared ownership across threads
- `Mutex`: Ensures atomic balance updates

### Trade Simulation

**Flow**:
```rust
async fn execute_trade(
    &self,
    opportunity: &ArbOpportunity,
    usdc_stake: f64,
    sportsbook_stake: f64,
) -> Result<(Trade, Trade)> {
    // 1. Update balance
    let mut balance = self.balance.lock().await;
    balance.usdc -= Decimal::from_f64(usdc_stake);
    balance.naira -= Decimal::from_f64(sportsbook_stake); // Nigerian books
    drop(balance);
    
    // 2. Create trade records (immediate fills)
    let pm_trade = Trade {
        id: format!("paper-pm-{}", Uuid::new_v4()),
        status: TradeStatus::Filled,  // Instant fill
        filled_at: Some(Utc::now()),
        ...
    };
    
    let sb_trade = Trade {
        id: format!("paper-sb-{}", Uuid::new_v4()),
        status: TradeStatus::Filled,
        ...
    };
    
    // 3. Log trades
    let mut log = self.trade_log.lock().await;
    log.push(pm_trade.clone());
    log.push(sb_trade.clone());
    
    Ok((pm_trade, sb_trade))
}
```

**Key Difference from Live**:
- ✅ Balance updates immediately
- ✅ Trades always fill instantly
- ✅ No API calls
- ❌ No slippage modeling
- ❌ No partial fills

### P&L Calculation

**Simplified Method**:
```rust
async fn calculate_pnl(&self) -> f64 {
    let trades = self.trade_log.lock().await;
    
    trades.iter()
        .map(|t| t.stake * 0.02)  // Assume 2% average profit
        .sum()
}
```

**Limitation**: This is a rough estimate. Real P&L requires tracking:
- Market settlements (winners paid out)
- Losers forfeit stakes
- Fees and gas costs

**Phase 8 Improvement**: Implement full P&L tracking with settlement logic.

---

## Configuration

**File**: [`config.toml`](file:///C:/Users/Kabir/.gemini/antigravity/scratch/polymarket-hfa/config.toml)

```toml
[execution]
mode = "paper"                           # "paper" or "live"
paper_initial_balance_usdc = 1000.0      # Starting capital
paper_initial_balance_naira = 500000.0
paper_initial_balance_ruble = 50000.0

[polymarket]
clob_ws_url = "wss://clob.polymarket.com/ws/markets"
polygon_rpc = "https://polygon-mainnet.g.alchemy.com/v2/YOUR_KEY"
private_key = "YOUR_PRIVATE_KEY_HERE"    # ⚠️ NEVER commit to Git!
```

---

## Security Considerations

### Private Key Management

**Current (Development)**:
```toml
# config.toml (⚠️ INSECURE for production)
private_key = "0x1234567890abcdef..."
```

**Production (Phase 8)**:
```bash
# Environment variable
export HFA_PRIVATE_KEY="0x..."

# Or hardware wallet
export HFA_HARDWARE_WALLET="ledger://m/44'/60'/0'/0/0"
```

**Best Practices**:
1. ✅ Use environment variables
2. ✅ Encrypt at rest (e.g., KMS)
3. ✅ Rotate keys periodically
4. ✅ Use hardware wallet for large balances ($10k+)
5. ❌ Never commit keys to version control
6. ❌ Never log private keys

### Nonce Management

**Replay Attack Protection**:

Each order needs a unique nonce to prevent replay attacks.

**Recommended Strategy**:
```rust
fn generate_nonce() -> u64 {
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis() as u64;
    
    let random = rand::thread_rng().gen::<u32>() as u64;
    
    timestamp * 1000 + random  // Unique across ~1000 orders per millisecond
}
```

**Why Timestamp + Random?**
- Prevents collisions even if multiple orders submitted simultaneously
- Ascending nonces make debugging easier
- Random suffix prevents predictability

### One-Sided Fill Protection

**Problem**: What if Polymarket order fills but sportsbook rejects?

**Risk**: You're left with an unhedged position.

**Mitigation** (Phase 8):

```rust
// 1. Place Polymarket order first
let pm_order_id = executor.execute_trade(...).await?;

// 2. Wait for fill confirmation (with timeout)
let pm_filled = executor.wait_for_fill(&pm_order_id, Duration::from_secs(10)).await?;

if !pm_filled {
    // Cancel and retry
    executor.cancel_order(&pm_order_id).await?;
    return Err("Polymarket order not filled");
}

// 3. Now place sportsbook bet
let sb_result = sportsbook_client.place_bet(...).await;

if sb_result.is_err() {
    // Emergency: Close Polymarket position
    warn!("⚠️ Sportsbook failed! Closing Polymarket position...");
    executor.place_sell_order(pm_order_id).await?;
}
```

---

## Testing Strategy

### Unit Tests (Not Implemented Yet)

Recommended tests for Phase 6:

```rust
#[tokio::test]
async fn test_paper_trading() {
    let executor = PaperTradingExecutor::new(mock_balance());
    let opp = mock_opportunity();
    
    let (pm, sb) = executor.execute_trade(&opp, 100.0, 50000.0).await.unwrap();
    
    assert_eq!(pm.status, TradeStatus::Filled);
    assert_eq!(sb.status, TradeStatus::Filled);
    
    let balance = executor.get_balance().await;
    assert_eq!(balance.usdc, Decimal::from(900)); // 1000 - 100
}

#[test]
fn test_eip712_domain_separator() {
    // Verify domain separator matches expected hash
    let expected = "0x1234...5678"; // From Polymarket docs
    let actual = compute_domain_separator();
    assert_eq!(actual, expected);
}
```

### Integration Test

**Daemon Test** (Phase 6):
```bash
# Run daemon in paper mode for 60 seconds
timeout 60s cargo run --bin hfa-daemon

# Verify output logs show:
# - "📝 [PAPER] Executing arbitrage"
# - "✅ Trade executed successfully"
# - Balance updates
```

---

## Production Deployment Checklist (Phase 8)

### Pre-Launch

- [ ] Private key in environment variable (not config)
- [ ] Hardware wallet connected (Ledger/Trezor)
- [ ] Test capital allocated ($50-100)
- [ ] Polygon RPC endpoint verified (Alchemy/Infura)
- [ ] Redis connection stable
- [ ] Monitoring alerts configured (Telegram/Discord)

### First Trade

- [ ] Paper mode validated (48 hours, no errors)
-[ ] Manual order submission test (1 testnet trade)
- [ ] Nonce generation working correctly
- [ ] Order cancellation tested
- [ ] Balance tracking accurate

### Scaling

- [ ] $50 test successful (1 week)
- [ ] Risk limits enforced (exposure checks passing)
- [ ] P&L tracking implemented
- [ ] Scale to $1,000 after validation

---

## Key Takeaways

✅ **EIP-712 Signing**: Human-readable, secure, prevents phishing  
✅ **Paper Mode**: Zero-risk testing and validation  
✅ **Order Lifecycle**: Create → Sign → Submit → Monitor → Cancel  
✅ **Security**: Private key management, nonce uniqueness, one-sided fill protection  

**Phase 4 Status**: Execution framework implemented and ready for production (after Phase 8 hardening) ✅
