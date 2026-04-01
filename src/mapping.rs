use rust_decimal::Decimal;
use std::collections::HashMap;
use tracing::debug;

use crate::errors::MappingError;
use crate::extraction::ExtractedInvoice;
use crate::merit::types::*;

/// Convert a date string (YYYY-MM-DD) to Merit format (yyyyMMddHHmmss).
fn to_merit_date(date_str: &str) -> Result<String, MappingError> {
    let date = chrono::NaiveDate::parse_from_str(date_str, "%Y-%m-%d")
        .map_err(|_| MappingError::Transform(format!("invalid date format: {date_str}")))?;
    Ok(date.format("%Y%m%d000000").to_string())
}

/// Determine if a party is a "not TD customer" or "VAT accountable" based on available data.
/// If they have a VAT reg number, they are VAT-registered (not a physical person / not TD).
fn has_vat_registration(party: &crate::extraction::types::ExtractedParty) -> bool {
    party
        .vat_reg_no
        .as_ref()
        .map(|v| !v.is_empty())
        .unwrap_or(false)
}

/// Build a sales invoice Merit payload from extracted data.
pub fn to_sales_invoice(
    data: &ExtractedInvoice,
    tax_resolver: &dyn Fn(Decimal) -> Option<String>,
) -> Result<SalesInvoice, MappingError> {
    let party = data
        .vendor_or_customer
        .as_ref()
        .ok_or_else(|| MappingError::Validation("customer information is required".into()))?;

    let invoice_no = data
        .invoice_number
        .as_ref()
        .ok_or_else(|| MappingError::Validation("invoice number is required".into()))?;

    let doc_date_str = data
        .doc_date
        .as_ref()
        .ok_or_else(|| MappingError::Validation("document date is required".into()))?;

    let doc_date = to_merit_date(doc_date_str)?;
    let due_date = data.due_date.as_ref().and_then(|d| to_merit_date(d).ok());

    if data.line_items.is_empty() {
        return Err(MappingError::Validation(
            "at least one line item is required".into(),
        ));
    }

    let customer_name = party
        .name
        .as_ref()
        .ok_or_else(|| MappingError::Validation("customer name is required".into()))?;

    let country_code = party
        .country_code
        .as_ref()
        .ok_or_else(|| MappingError::Validation("customer country code is required".into()))?;

    // NotTDCustomer: true for physical persons and foreign companies
    // If they have a VAT number, they're likely a proper business
    let not_td_customer = !has_vat_registration(party);

    // Build rows and accumulate tax amounts
    let mut tax_totals: HashMap<String, Decimal> = HashMap::new();
    let mut total_excl_vat = Decimal::ZERO;
    let mut rows = Vec::new();

    for (i, item) in data.line_items.iter().enumerate() {
        let description = item
            .description
            .as_ref()
            .ok_or_else(|| {
                MappingError::Validation(format!("line item {} description is required", i + 1))
            })?
            .clone();

        let quantity = item.quantity.unwrap_or(Decimal::ONE);
        let price = item.price.unwrap_or(Decimal::ZERO);
        let vat_pct = item.vat_percentage.unwrap_or(Decimal::ZERO);

        let tax_id = tax_resolver(vat_pct).ok_or_else(|| {
            MappingError::TaxNotFound(vat_pct.to_string())
        })?;

        let row_total = (quantity * price).round_dp(2);
        let vat_amount = (row_total * vat_pct / Decimal::ONE_HUNDRED).round_dp(2);

        total_excl_vat += row_total;
        *tax_totals.entry(tax_id.clone()).or_insert(Decimal::ZERO) += vat_amount;

        let code = format!("ITEM{}", i + 1);

        rows.push(SalesInvoiceRow {
            item: ItemObject {
                code: truncate(&code, 20),
                description: truncate(&description, 150),
                item_type: 3, // 3 = item (auto-create)
            },
            quantity,
            price,
            tax_id,
        });
    }

    let tax_amount: Vec<TaxObject> = tax_totals
        .into_iter()
        .map(|(tax_id, amount)| TaxObject { tax_id, amount })
        .collect();

    // Use extracted total if available, otherwise calculated
    let final_total = data.total_amount.unwrap_or(total_excl_vat);

    debug!(
        invoice_no,
        total = %final_total,
        rows = rows.len(),
        "mapped sales invoice"
    );

    Ok(SalesInvoice {
        customer: CustomerObject {
            name: truncate(customer_name, 150),
            reg_no: party.reg_no.clone(),
            not_td_customer,
            vat_reg_no: party.vat_reg_no.clone(),
            country_code: country_code.clone(),
            address: party.address.clone(),
        },
        doc_date,
        due_date,
        invoice_no: truncate(invoice_no, 35),
        currency_code: data.currency.clone(),
        invoice_row: rows,
        tax_amount,
        total_amount: final_total,
        hcomment: None,
        fcomment: None,
    })
}

/// Build a purchase invoice Merit payload from extracted data.
pub fn to_purchase_invoice(
    data: &ExtractedInvoice,
    tax_resolver: &dyn Fn(Decimal) -> Option<String>,
) -> Result<PurchaseInvoice, MappingError> {
    let party = data
        .vendor_or_customer
        .as_ref()
        .ok_or_else(|| MappingError::Validation("vendor information is required".into()))?;

    let doc_date_str = data
        .doc_date
        .as_ref()
        .ok_or_else(|| MappingError::Validation("document date is required".into()))?;

    let doc_date = to_merit_date(doc_date_str)?;
    let due_date = data.due_date.as_ref().and_then(|d| to_merit_date(d).ok());

    if data.line_items.is_empty() {
        return Err(MappingError::Validation(
            "at least one line item is required".into(),
        ));
    }

    let vendor_name = party
        .name
        .as_ref()
        .ok_or_else(|| MappingError::Validation("vendor name is required".into()))?;

    let country_code = party
        .country_code
        .as_ref()
        .ok_or_else(|| MappingError::Validation("vendor country code is required".into()))?;

    let vat_accountable = has_vat_registration(party);

    let mut tax_totals: HashMap<String, Decimal> = HashMap::new();
    let mut total_excl_vat = Decimal::ZERO;
    let mut rows = Vec::new();

    for (i, item) in data.line_items.iter().enumerate() {
        let description = item
            .description
            .as_ref()
            .ok_or_else(|| {
                MappingError::Validation(format!("line item {} description is required", i + 1))
            })?
            .clone();

        let quantity = item.quantity.unwrap_or(Decimal::ONE);
        let price = item.price.unwrap_or(Decimal::ZERO);
        let vat_pct = item.vat_percentage.unwrap_or(Decimal::ZERO);

        let tax_id = tax_resolver(vat_pct).ok_or_else(|| {
            MappingError::TaxNotFound(vat_pct.to_string())
        })?;

        let row_total = (quantity * price).round_dp(2);
        let vat_amount = (row_total * vat_pct / Decimal::ONE_HUNDRED).round_dp(2);

        total_excl_vat += row_total;
        *tax_totals.entry(tax_id.clone()).or_insert(Decimal::ZERO) += vat_amount;

        let code = format!("ITEM{}", i + 1);

        rows.push(PurchaseInvoiceRow {
            item: ItemObject {
                code: truncate(&code, 20),
                description: truncate(&description, 100),
                item_type: 3,
            },
            quantity,
            price,
            tax_id,
        });
    }

    let tax_amount: Vec<TaxObject> = tax_totals
        .into_iter()
        .map(|(tax_id, amount)| TaxObject { tax_id, amount })
        .collect();

    let final_total = data.total_amount.unwrap_or(total_excl_vat);

    debug!(
        bill_no = data.invoice_number.as_deref().unwrap_or("unknown"),
        total = %final_total,
        rows = rows.len(),
        "mapped purchase invoice"
    );

    Ok(PurchaseInvoice {
        vendor: VendorObject {
            name: truncate(vendor_name, 150),
            reg_no: party.reg_no.clone(),
            vat_accountable,
            vat_reg_no: party.vat_reg_no.clone(),
            country_code: country_code.clone(),
            address: party.address.clone(),
        },
        expense_claim: false,
        doc_date,
        due_date,
        bill_no: data.invoice_number.clone(),
        ref_no: data.reference_number.clone(),
        bank_account: data.bank_account.clone(),
        currency_code: data.currency.clone(),
        invoice_row: rows,
        tax_amount,
        total_amount: final_total,
        hcomment: None,
        fcomment: None,
    })
}

fn truncate(s: &str, max_len: usize) -> String {
    if s.len() <= max_len {
        s.to_string()
    } else {
        s.chars().take(max_len).collect()
    }
}
