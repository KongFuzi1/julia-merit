use rust_decimal::Decimal;

use super::types::TaxEntry;

/// Resolve a VAT percentage to a Merit TaxId GUID.
/// Returns None if no matching rate is found.
/// If multiple rates share the same percentage, returns the first match.
pub fn resolve_tax_id(cache: &[TaxEntry], percentage: Decimal) -> Option<String> {
    cache
        .iter()
        .find(|entry| entry.tax_pct == percentage)
        .map(|entry| entry.id.clone())
}

/// Find all tax entries matching a given percentage (for cases where
/// multiple rates share the same percentage — FR48).
pub fn find_matching_rates(cache: &[TaxEntry], percentage: Decimal) -> Vec<&TaxEntry> {
    cache
        .iter()
        .filter(|entry| entry.tax_pct == percentage)
        .collect()
}
