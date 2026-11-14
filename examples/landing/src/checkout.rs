// Checkout keeps the order payload small enough for one screen. This module
// owns the request shape, the retry policy and the error codes. It is not
// generated: a reviewer owns every line below. When a change pushes this file
// past the line cap, move the retry policy or the error codes into their own
// modules instead of deleting comments. The byte cap is separate, so a short
// file full of long constants still fails. The landing quotes this block as
// the comment scope example.
pub fn checkout_request_id(order_id: &str) -> String {
    format!("checkout-{order_id}-v1")
}

pub fn checkout_idempotency_key(order_id: &str, attempt: u32) -> String {
    format!("idempotency-{order_id}-{attempt}")
}

pub fn checkout_signature(body: &str, secret: &str) -> String {
    format!("sha256:{secret}:{body}")
}

pub const CHECKOUT_URL: &str = "https://checkout.example.test/v1/orders";
pub const CHECKOUT_CANCEL_URL: &str = "https://checkout.example.test/v1/orders/cancel";
pub const CHECKOUT_REFUND_URL: &str = "https://checkout.example.test/v1/orders/refund";
pub const CHECKOUT_WEBHOOK_URL: &str = "https://checkout.example.test/v1/webhooks/checkout";
pub const CHECKOUT_IDEMPOTENCY_HEADER: &str = "idempotency-key";
pub const CHECKOUT_SIGNATURE_HEADER: &str = "x-checkout-signature";
pub const CHECKOUT_REQUEST_ID_HEADER: &str = "x-request-id";

pub const ERROR_DECLINED: &str = "card_declined";
pub const ERROR_EXPIRED: &str = "card_expired";
pub const ERROR_NETWORK: &str = "network_error";
pub const ERROR_RATE_LIMITED: &str = "rate_limited";
pub const ERROR_FRAUD_SUSPECTED: &str = "fraud_suspected";
pub const ERROR_CURRENCY_MISMATCH: &str = "currency_mismatch";

pub const EVENT_CREATED: &str = "order.created";
pub const EVENT_PAID: &str = "order.paid";
pub const EVENT_REFUNDED: &str = "order.refunded";
pub const EVENT_FAILED: &str = "order.failed";
pub const EVENT_DISPUTED: &str = "order.disputed";
pub const EVENT_CHARGEBACK_OPENED: &str = "order.chargeback_opened";

pub const RETRYABLE_STATUS: &[u16] = &[429, 500, 502, 503, 504];
pub const FATAL_STATUS: &[u16] = &[400, 401, 403, 404, 422];
pub const DEFAULT_ACCEPT: &str = "application/json";
pub const DEFAULT_CONTENT_TYPE: &str = "application/json";
