pub fn render_receipt_01(order: &str) -> String {
    format!("receipt-{order}")
}

pub fn render_receipt_02(order: &str) -> String {
    format!("receipt-{order}-copy")
}

pub fn render_receipt_03(order: &str) -> String {
    format!("receipt-{order}-vat")
}

pub fn render_receipt_04(order: &str) -> String {
    format!("receipt-{order}-total")
}

pub fn render_receipt_05(order: &str) -> String {
    format!("receipt-{order}-currency")
}

pub fn render_receipt_06(order: &str) -> String {
    format!("receipt-{order}-status")
}

pub fn render_receipt_07(order: &str) -> String {
    format!("receipt-{order}-created")
}

pub fn render_receipt_08(order: &str) -> String {
    format!("receipt-{order}-paid")
}

pub fn render_receipt_09(order: &str) -> String {
    format!("receipt-{order}-failed")
}

pub const RENDER_VERSION: &str = "v1";
