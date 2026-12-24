use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::money::{Currency, Money};

/// Input for computing a single employee's payroll line item using exact minor units.
/// NOTE: Tax rates are configurable template parameters, NOT legal tax filing calculations.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PayrollCalcInput {
    pub annual_salary_minor: i64,
    pub pay_periods_per_year: i64,
    pub overtime_minor: i64,
    pub bonus_minor: i64,
    pub deduction_minor: i64,
    /// Flat template tax rate in basis points (e.g. `1500` = 15.00%).
    pub tax_rate_bps: i64,
    pub currency: Currency,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PayrollCalcOutput {
    pub base_minor: i64,
    pub overtime_minor: i64,
    pub bonus_minor: i64,
    pub gross_minor: i64,
    pub tax_minor: i64,
    pub deduction_minor: i64,
    pub net_minor: i64,
    pub currency: Currency,
    pub tax_rate_bps: i64,
}

/// Pure payroll item calculation using integer minor units and half-up rounding.
pub fn compute_payroll_item(input: &PayrollCalcInput) -> Result<PayrollCalcOutput> {
    let periods = input.pay_periods_per_year.max(1);
    let base_num = input.annual_salary_minor as i128;
    let base_minor = crate::money::div_round_half_up(base_num, periods as i128) as i64;

    let base = Money::new(base_minor.max(0), input.currency);
    let overtime = Money::new(input.overtime_minor.max(0), input.currency);
    let bonus = Money::new(input.bonus_minor.max(0), input.currency);
    let gross = base.checked_add(overtime)?.checked_add(bonus)?;

    let bps = input.tax_rate_bps.clamp(0, 10_000);
    let tax = gross.mul_bps_half_up(bps)?;
    let deduction = Money::new(input.deduction_minor.max(0), input.currency);

    let after_tax = gross.checked_sub(tax)?;
    let net_minor = after_tax.minor.saturating_sub(deduction.minor).max(0);

    Ok(PayrollCalcOutput {
        base_minor: base.minor,
        overtime_minor: overtime.minor,
        bonus_minor: bonus.minor,
        gross_minor: gross.minor,
        tax_minor: tax.minor,
        deduction_minor: deduction.minor,
        net_minor,
        currency: input.currency,
        tax_rate_bps: bps,
    })
}

/// Map a stored pay frequency label to the number of pay periods per year.
pub fn periods_per_year(freq: &str) -> i64 {
    match freq.trim().to_ascii_lowercase().as_str() {
        "weekly" => 52,
        "biweekly" => 26,
        "semi_monthly" | "semimonthly" => 24,
        "annual" => 1,
        _ => 12,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn monthly_payroll_rounding_exact() {
        let out = compute_payroll_item(&PayrollCalcInput {
            annual_salary_minor: 10_000_000, // $100,000.00
            pay_periods_per_year: 12,
            overtime_minor: 25_000,  // $250.00
            bonus_minor: 50_000,     // $500.00
            deduction_minor: 30_000, // $300.00
            tax_rate_bps: 1800,      // 18.00%
            currency: Currency::USD,
        })
        .unwrap();

        // 10_000_000 / 12 = 833_333.33 -> 833_333
        assert_eq!(out.base_minor, 833_333);
        // gross = 833_333 + 25_000 + 50_000 = 908_333
        assert_eq!(out.gross_minor, 908_333);
        // tax = 908_333 * 1800 / 10_000 = 163_499.94 -> 163_500
        assert_eq!(out.tax_minor, 163_500);
        // net = 908_333 - 163_500 - 30_000 = 714_833
        assert_eq!(out.net_minor, 714_833);
    }
}
