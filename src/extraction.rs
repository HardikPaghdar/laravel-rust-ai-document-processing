use serde_json::{Value,json};

pub fn extract(text: &str) -> Value {
    let field = |key: &str| text.lines().filter_map(|line| line.split_once(':'))
        .find(|(k,_)| k.trim().eq_ignore_ascii_case(key))
        .map(|(_,v)| v.trim().to_owned()).filter(|v| !v.is_empty());
    let invoice = field("Invoice");
    let vendor = field("Vendor");
    let total = field("Total").and_then(|v| v.parse::<u64>().ok());
    let mut missing = Vec::new();
    if invoice.is_none() { missing.push("invoice"); }
    if vendor.is_none() { missing.push("vendor"); }
    if total.is_none() { missing.push("total"); }
    json!({"invoice":invoice,"vendor":vendor,"total_cents":total,
        "missing":missing,"status":"human_review_required","mode":"deterministic_fixture"})
}

pub fn sample() -> Value {
    json!([extract(include_str!("../examples/invoice.txt")),
           extract("Invoice: INV-002\nVendor: Example Supply")])
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn complete_invoice() {
        let result = extract("Invoice: INV-1\nVendor: Demo\nTotal: 12500");
        assert_eq!(result["total_cents"],12500);
        assert_eq!(result["missing"],json!([]));
    }
    #[test]
    fn missing_total() {
        assert_eq!(extract("Invoice: INV-2\nVendor: Demo")["missing"],json!(["total"]));
    }
}
