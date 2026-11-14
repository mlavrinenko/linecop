// Generated from the checkout schema. Do not edit.
// The generated group in .linecop.yaml exempts this file from the line cap:
// a generator owns its shape, and a reviewer should not split it by hand.

pub const CHECKOUT_URL: &str = "https://checkout.example.test/v1/orders";
pub const CHECKOUT_TIMEOUT_MS: u64 = 2_500;
pub const CHECKOUT_RETRIES: u32 = 3;
pub const CHECKOUT_BACKOFF_MS: u64 = 250;

pub const ORDER_ID: &str = "order_id";
pub const ORDER_TOTAL: &str = "total";
pub const ORDER_CURRENCY: &str = "currency";
pub const ORDER_STATUS: &str = "status";

pub const STATUS_PENDING: &str = "pending";
pub const STATUS_PAID: &str = "paid";
pub const STATUS_REFUNDED: &str = "refunded";
pub const STATUS_FAILED: &str = "failed";

pub const EVENT_CREATED: &str = "order.created";
pub const EVENT_PAID: &str = "order.paid";
pub const EVENT_REFUNDED: &str = "order.refunded";
pub const EVENT_FAILED: &str = "order.failed";

pub const HEADER_REQUEST_ID: &str = "x-request-id";
pub const HEADER_IDEMPOTENCY: &str = "idempotency-key";
pub const HEADER_SIGNATURE: &str = "x-checkout-signature";

pub const ERROR_DECLINED: &str = "card_declined";
pub const ERROR_EXPIRED: &str = "card_expired";
pub const ERROR_NETWORK: &str = "network_error";
pub const ERROR_RATE_LIMITED: &str = "rate_limited";

pub const WEBHOOK_TOLERANCE_SECONDS: u64 = 300;
pub const WEBHOOK_PATH: &str = "/webhooks/checkout";
pub const WEBHOOK_EVENT_HEADER: &str = "x-checkout-event";

pub const LOG_TARGET: &str = "checkout::client";
pub const METRIC_REQUESTS: &str = "checkout_requests_total";
pub const METRIC_LATENCY: &str = "checkout_latency_seconds";
pub const METRIC_FAILURES: &str = "checkout_failures_total";

pub const RETRYABLE_STATUS: &[u16] = &[429, 500, 502, 503, 504];
pub const FATAL_STATUS: &[u16] = &[400, 401, 403, 404, 422];
pub const DEFAULT_ACCEPT: &str = "application/json";
pub const DEFAULT_CONTENT_TYPE: &str = "application/json";
