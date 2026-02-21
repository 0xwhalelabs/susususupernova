#[derive(Debug, Clone)]
pub struct RiskLimits {
    pub max_notional_per_trade: f64,
    pub max_position_per_token: f64,
    pub max_daily_loss: f64,
    pub max_slippage_bps: f64,
    pub max_orders_per_minute: u32,
}

impl Default for RiskLimits {
    fn default() -> Self {
        Self {
            max_notional_per_trade: 5_000.0,
            max_position_per_token: 20_000.0,
            max_daily_loss: 1_000.0,
            max_slippage_bps: 30.0,
            max_orders_per_minute: 30,
        }
    }
}

pub fn validate_slippage(expected_bps: f64, limits: &RiskLimits) -> bool {
    expected_bps <= limits.max_slippage_bps
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn denies_high_slippage() {
        let limits = RiskLimits::default();
        assert!(!validate_slippage(31.0, &limits));
        assert!(validate_slippage(12.0, &limits));
    }
}
