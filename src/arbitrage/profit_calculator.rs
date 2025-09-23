
pub struct ProfitCalculator {
    gas_cost_usd: f64,
    min_profit_threshold: f64,
}

impl ProfitCalculator {
    pub fn new(gas_cost_usd: f64, min_profit_threshold: f64) -> Self {
        Self {
            gas_cost_usd,
            min_profit_threshold,
        }
    }

    pub fn calculate_net_profit(&self, gross_profit: f64) -> f64 {
        gross_profit - self.gas_cost_usd
    }

    pub fn is_profitable(&self, net_profit: f64) -> bool {
        net_profit >= self.min_profit_threshold
    }

    pub fn calculate_roi(&self, net_profit: f64, investment: f64) -> f64 {
        if investment == 0.0 {
            0.0
        } else {
            (net_profit / investment) * 100.0
        }
    }
}
