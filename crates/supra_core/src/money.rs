use serde::{Deserialize, Serialize};
use std::fmt;

use crate::error::{Result, SupraError};

/// Supported ISO-4217 currency codes. All amounts are stored as integer minor units
/// (e.g., cents for USD/EUR/GBP). No floating-point types are ever used for money.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Currency {
    #[default]
    USD,
    EUR,
    GBP,
    CAD,
    AED,
    SAR,
    IQD,
}

impl Currency {
    pub fn as_code(self) -> &'static str {
        match self {
            Currency::USD => "USD",
            Currency::EUR => "EUR",
            Currency::GBP => "GBP",
            Currency::CAD => "CAD",
            Currency::AED => "AED",
            Currency::SAR => "SAR",
            Currency::IQD => "IQD",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            Currency::USD | Currency::CAD => "$",
            Currency::EUR => "€",
            Currency::GBP => "£",
            Currency::AED => "AED ",
            Currency::SAR => "SAR ",
            Currency::IQD => "IQD ",
        }
    }

    pub fn from_code(code: &str) -> Self {
        match code.trim().to_ascii_uppercase().as_str() {
            "EUR" => Currency::EUR,
            "GBP" => Currency::GBP,
            "CAD" => Currency::CAD,
            "AED" => Currency::AED,
            "SAR" => Currency::SAR,
            "IQD" => Currency::IQD,
            _ => Currency::USD,
        }
    }
}

impl fmt::Display for Currency {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_code())
    }
}

/// Exact monetary value represented as signed integer minor units (e.g. cents).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Money {
    pub minor: i64,
    pub currency: Currency,
}

impl Money {
    pub const fn new(minor: i64, currency: Currency) -> Self {
        Self { minor, currency }
    }

    pub const fn usd_cents(cents: i64) -> Self {
        Self {
            minor: cents,
            currency: Currency::USD,
        }
    }

    pub const fn zero(currency: Currency) -> Self {
        Self { minor: 0, currency }
    }

    /// Checked addition ensuring matching currencies.
    pub fn checked_add(self, other: Self) -> Result<Self> {
        if self.currency != other.currency {
            return Err(SupraError::Conflict(format!(
                "currency mismatch: {} vs {}",
                self.currency, other.currency
            )));
        }
        self.minor
            .checked_add(other.minor)
            .map(|minor| Self {
                minor,
                currency: self.currency,
            })
            .ok_or(SupraError::Overflow("money addition"))
    }

    /// Checked subtraction ensuring matching currencies.
    pub fn checked_sub(self, other: Self) -> Result<Self> {
        if self.currency != other.currency {
            return Err(SupraError::Conflict(format!(
                "currency mismatch: {} vs {}",
                self.currency, other.currency
            )));
        }
        self.minor
            .checked_sub(other.minor)
            .map(|minor| Self {
                minor,
                currency: self.currency,
            })
            .ok_or(SupraError::Overflow("money subtraction"))
    }

    /// Multiply by basis points (10_000 bps = 100.00%) using integer half-up rounding.
    pub fn mul_bps_half_up(self, bps: i64) -> Result<Self> {
        let num = (self.minor as i128)
            .checked_mul(bps as i128)
            .ok_or(SupraError::Overflow("basis-point multiplication"))?;
        let rounded = div_round_half_up(num, 10_000);
        let minor = i64::try_from(rounded).map_err(|_| SupraError::Overflow("i64 narrowing"))?;
        Ok(Self {
            minor,
            currency: self.currency,
        })
    }

    /// Format with thousands separators and two decimal places, or mask if redacted.
    pub fn format_display(self, redacted: bool) -> String {
        if redacted {
            return "••••••".to_string();
        }
        let sign = if self.minor < 0 { "-" } else { "" };
        let abs = self.minor.unsigned_abs();
        let major = abs / 100;
        let cents = abs % 100;
        format!(
            "{}{}{}.{:02}",
            sign,
            self.currency.symbol(),
            format_with_commas(major),
            cents
        )
    }

    /// Plain numeric string for CSV/XLSX (no currency symbol or commas).
    pub fn format_plain(self) -> String {
        let sign = if self.minor < 0 { "-" } else { "" };
        let abs = self.minor.unsigned_abs();
        format!("{}{}.{:02}", sign, abs / 100, abs % 100)
    }
}

/// Parse a decimal money string like "125000.50" or "$12,500" into integer minor units.
/// Rejects more than 2 fractional digits to avoid silent truncation.
pub fn parse_minor_units(input: &str) -> Result<i64> {
    let cleaned = input
        .trim()
        .replace([',', '$', '€', '£', ' '], "");
    if cleaned.is_empty() {
        return Err(SupraError::Validation {
            field: "amount".into(),
            message: "empty monetary amount".into(),
        });
    }
    let (neg, rest) = if let Some(s) = cleaned.strip_prefix('-') {
        (true, s)
    } else if let Some(s) = cleaned.strip_prefix('+') {
        (false, s)
    } else {
        (false, cleaned.as_str())
    };

    let mut parts = rest.split('.');
    let major_str = parts.next().unwrap_or("0");
    let frac_str = parts.next();
    if parts.next().is_some() {
        return Err(SupraError::Validation {
            field: "amount".into(),
            message: format!("invalid monetary format: '{input}'"),
        });
    }

    let major: i64 = if major_str.is_empty() {
        0
    } else {
        major_str.parse().map_err(|_| SupraError::Validation {
            field: "amount".into(),
            message: format!("invalid integer part in '{input}'"),
        })?
    };

    let frac: i64 = match frac_str {
        None => 0,
        Some(f) if f.is_empty() => 0,
        Some(f) if f.len() == 1 => {
            let d: i64 = f.parse().map_err(|_| SupraError::Validation {
                field: "amount".into(),
                message: format!("invalid fractional digit in '{input}'"),
            })?;
            d * 10
        }
        Some(f) if f.len() == 2 => f.parse().map_err(|_| SupraError::Validation {
            field: "amount".into(),
            message: format!("invalid fractional digits in '{input}'"),
        })?,
        Some(_) => {
            return Err(SupraError::Validation {
                field: "amount".into(),
                message: format!("more than 2 decimal places in '{input}'"),
            });
        }
    };

    let total = major
        .checked_mul(100)
        .and_then(|m| m.checked_add(frac))
        .ok_or(SupraError::Overflow("parse_minor_units"))?;
    Ok(if neg { -total } else { total })
}

/// Integer division with half-away-from-zero rounding (exact, deterministic).
pub fn div_round_half_up(numerator: i128, denominator: i128) -> i128 {
    assert!(denominator > 0, "denominator must be positive");
    let half = denominator / 2;
    if numerator >= 0 {
        (numerator + half) / denominator
    } else {
        (numerator - half) / denominator
    }
}

fn format_with_commas(n: u64) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(b as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_basis_points_half_up() {
        let m = Money::usd_cents(100_05); // $100.05
        let tax = m.mul_bps_half_up(1500).unwrap(); // 15.00% = $15.0075 -> $15.01
        assert_eq!(tax.minor, 1501);
    }

    #[test]
    fn parse_and_format() {
        assert_eq!(parse_minor_units("$12,500.5").unwrap(), 1_250_050);
        assert_eq!(parse_minor_units("95000").unwrap(), 9_500_000);
        assert!(parse_minor_units("10.123").is_err());
        assert_eq!(
            Money::usd_cents(1_250_050).format_display(false),
            "$12,500.50"
        );
        assert_eq!(Money::usd_cents(1_250_050).format_display(true), "••••••");
    }
}
