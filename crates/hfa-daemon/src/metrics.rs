use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;
use chrono::{DateTime, Utc};

/// Execution metrics for monitoring system performance
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionMetrics {
    // Detection metrics
    pub total_opportunities_detected: u64,
    pub opportunities_after_vwap_filter: u64,
    
    // Execution metrics
    pub total_executions_attempted: u64,
    pub successful_executions: u64,
    pub failed_executions: u64,
    
    // Profitability metrics
    pub total_profit_usdc: f64,
    pub total_slippage_percent: f64,
    pub avg_slippage_percent: f64,
    
    // Pre-flight metrics
    pub preflight_rejections: u64,
    pub preflight_rejection_slippage: u64,
    pub preflight_rejection_profit: u64,
    
    // Timing metrics
    pub avg_execution_time_ms: f64,
    pub min_execution_time_ms: f64,
    pub max_execution_time_ms: f64,
    
    pub last_updated: DateTime<Utc>,
}

impl Default for ExecutionMetrics {
    fn default() -> Self {
        Self {
            total_opportunities_detected: 0,
            opportunities_after_vwap_filter: 0,
            total_executions_attempted: 0,
            successful_executions: 0,
            failed_executions: 0,
            total_profit_usdc: 0.0,
            total_slippage_percent: 0.0,
            avg_slippage_percent: 0.0,
            preflight_rejections: 0,
            preflight_rejection_slippage: 0,
            preflight_rejection_profit: 0,
            avg_execution_time_ms: 0.0,
            min_execution_time_ms: f64::MAX,
            max_execution_time_ms: 0.0,
            last_updated: Utc::now(),
        }
    }
}

/// Metrics tracker for execution monitoring
pub struct MetricsTracker {
    metrics: Arc<Mutex<ExecutionMetrics>>,
}

impl MetricsTracker {
    pub fn new() -> Self {
        Self {
            metrics: Arc::new(Mutex::new(ExecutionMetrics::default())),
        }
    }

    pub async fn record_opportunity_detected(&self) {
        let mut m = self.metrics.lock().await;
        m.total_opportunities_detected += 1;
        m.last_updated = Utc::now();
    }

    pub async fn record_vwap_filtered_opportunity(&self) {
        let mut m = self.metrics.lock().await;
        m.opportunities_after_vwap_filter += 1;
        m.last_updated = Utc::now();
    }

    pub async fn record_preflight_rejection(&self, reason: &str, slippage: f64) {
        let mut m = self.metrics.lock().await;
        m.preflight_rejections += 1;
        
        if reason.contains("slippage") {
            m.preflight_rejection_slippage += 1;
        } else if reason.contains("profit") {
            m.preflight_rejection_profit += 1;
        }
        
        m.last_updated = Utc::now();
    }

    pub async fn record_execution_attempt(&self) {
        let mut m = self.metrics.lock().await;
        m.total_executions_attempted += 1;
        m.last_updated = Utc::now();
    }

    pub async fn record_successful_execution(&self, profit_usdc: f64, slippage: f64, execution_time_ms: f64) {
        let mut m = self.metrics.lock().await;
        m.successful_executions += 1;
        m.total_profit_usdc += profit_usdc;
        m.total_slippage_percent += slippage;
        
        // Update average slippage
        m.avg_slippage_percent = m.total_slippage_percent / m.successful_executions as f64;
        
        // Update timing metrics
        let total_time = m.avg_execution_time_ms * (m.successful_executions - 1) as f64 + execution_time_ms;
        m.avg_execution_time_ms = total_time / m.successful_executions as f64;
        m.min_execution_time_ms = m.min_execution_time_ms.min(execution_time_ms);
        m.max_execution_time_ms = m.max_execution_time_ms.max(execution_time_ms);
        
        m.last_updated = Utc::now();
    }

    pub async fn record_failed_execution(&self) {
        let mut m = self.metrics.lock().await;
        m.failed_executions += 1;
        m.last_updated = Utc::now();
    }

    pub async fn get_metrics(&self) -> ExecutionMetrics {
        self.metrics.lock().await.clone()
    }

    pub async fn print_summary(&self) {
        let m = self.metrics.lock().await;
        
        let fill_rate = if m.total_executions_attempted > 0 {
            (m.successful_executions as f64 / m.total_executions_attempted as f64) * 100.0
        } else {
            0.0
        };

        let detection_precision = if m.total_opportunities_detected > 0 {
            (m.opportunities_after_vwap_filter as f64 / m.total_opportunities_detected as f64) * 100.0
        } else {
            0.0
        };

        println!("\n╔══════════════════════════════════════════╗");
        println!("║      EXECUTION METRICS SUMMARY           ║");
        println!("╠══════════════════════════════════════════╣");
        println!("║ Detection:                               ║");
        println!("║   Total opportunities: {:>18} ║", m.total_opportunities_detected);
        println!("║   After VWAP filter:   {:>18} ║", m.opportunities_after_vwap_filter);
        println!("║   Detection precision: {:>15.1}% ║", detection_precision);
        println!("║                                          ║");
        println!("║ Pre-flight:                              ║");
        println!("║   Rejections:          {:>18} ║", m.preflight_rejections);
        println!("║     Due to slippage:   {:>18} ║", m.preflight_rejection_slippage);
        println!("║     Due to profit:     {:>18} ║", m.preflight_rejection_profit);
        println!("║                                          ║");
        println!("║ Execution:                               ║");
        println!("║   Attempted:           {:>18} ║", m.total_executions_attempted);
        println!("║   Successful:          {:>18} ║", m.successful_executions);
        println!("║   Failed:              {:>18} ║", m.failed_executions);
        println!("║   Fill rate:           {:>15.1}% ║", fill_rate);
        println!("║                                          ║");
        println!("║ Performance:                             ║");
        println!("║   Total profit:        ${:>17.2} ║", m.total_profit_usdc);
        println!("║   Avg slippage:        {:>15.2}% ║", m.avg_slippage_percent);
        println!("║   Avg exec time:       {:>14.1}ms ║", m.avg_execution_time_ms);
        println!("╚══════════════════════════════════════════╝\n");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_metrics_tracking() {
        let tracker = MetricsTracker::new();
        
        tracker.record_opportunity_detected().await;
        tracker.record_vwap_filtered_opportunity().await;
        tracker.record_execution_attempt().await;
        tracker.record_successful_execution(10.0, 0.5, 25.0).await;
        
        let metrics = tracker.get_metrics().await;
        
        assert_eq!(metrics.total_opportunities_detected, 1);
        assert_eq!(metrics.successful_executions, 1);
        assert_eq!(metrics.total_profit_usdc, 10.0);
        assert_eq!(metrics.avg_slippage_percent, 0.5);
        assert_eq!(metrics.avg_execution_time_ms, 25.0);
    }
}
