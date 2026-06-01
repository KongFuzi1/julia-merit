use rust_decimal::Decimal;

use super::types::TaxEntry;

/// Resolve a VAT percentage to a Merit TaxId GUID.
/// Returns None if no matching rate is found.
/// Prefers standard rates (simple percentage codes like "20%", "22%")
/// over special scheme rates (erikord, auto, PV KM, etc.).
pub fn resolve_tax_id(cache: &[TaxEntry], percentage: Decimal) -> Option<String> {
    let matches: Vec<_> = cache.iter().filter(|e| e.tax_pct == percentage).collect();
    // Prefer standard rates: code is just "XX%" without parentheses or special prefixes
    let standard = matches.iter().find(|e| {
        !e.code.contains("erikord")
            && !e.code.contains("auto")
            && !e.code.starts_with("PV")
            && !e.code.starts_with('(')
            && !e.name.starts_with('x')
            && !e.code.contains("Proportsionaalne")
    });
    standard
        .or(matches.first())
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
