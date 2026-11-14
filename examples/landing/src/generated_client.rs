// Generated from the checkout schema. Do not edit.

pub const CHECKOUT_URL: &str = "https://checkout.example.test/v1/orders";
pub const CHECKOUT_CANCEL_URL: &str = "https://checkout.example.test/v1/orders/cancel";
pub const CHECKOUT_REFUND_URL: &str = "https://checkout.example.test/v1/orders/refund";
pub const CHECKOUT_WEBHOOK_URL: &str = "https://checkout.example.test/v1/webhooks/checkout";
pub const CHECKOUT_IDEMPOTENCY_HEADER: &str = "idempotency-key";
pub const CHECKOUT_SIGNATURE_HEADER: &str = "x-checkout-signature";
pub const CHECKOUT_REQUEST_ID_HEADER: &str = "x-request-id";

pub const ORDER_ID: &str = "order_id";
pub const ORDER_TOTAL: &str = "total";
pub const ORDER_CURRENCY: &str = "currency";
pub const ORDER_STATUS: &str = "status";
pub const ORDER_CREATED: &str = "created";
pub const ORDER_UPDATED: &str = "updated";

pub const STATUS_PENDING: &str = "pending";
pub const STATUS_PAID: &str = "paid";
pub const STATUS_REFUNDED: &str = "refunded";
pub const STATUS_FAILED: &str = "failed";
pub const STATUS_DISPUTED: &str = "disputed";
pub const STATUS_CHARGEBACK: &str = "chargeback";

pub const EVENT_CREATED: &str = "order.created";
pub const EVENT_PAID: &str = "order.paid";
pub const EVENT_REFUNDED: &str = "order.refunded";
pub const EVENT_FAILED: &str = "order.failed";
pub const EVENT_DISPUTED: &str = "order.disputed";
pub const EVENT_CHARGEBACK_OPENED: &str = "order.chargeback_opened";

pub const ERROR_DECLINED: &str = "card_declined";
pub const ERROR_EXPIRED: &str = "card_expired";
pub const ERROR_NETWORK: &str = "network_error";
pub const ERROR_RATE_LIMITED: &str = "rate_limited";
pub const ERROR_FRAUD_SUSPECTED: &str = "fraud_suspected";
pub const ERROR_CURRENCY_MISMATCH: &str = "currency_mismatch";

pub const RETRYABLE_STATUS: &[u16] = &[429, 500, 502, 503, 504];
pub const FATAL_STATUS: &[u16] = &[400, 401, 403, 404, 422];
pub const DEFAULT_ACCEPT: &str = "application/json";
pub const DEFAULT_CONTENT_TYPE: &str = "application/json";
pub const DEFAULT_TIMEOUT_MS: u64 = 2_500;
pub const DEFAULT_RETRIES: u32 = 3;
pub const DEFAULT_BACKOFF_MS: u64 = 250;

pub const METRIC_REQUESTS: &str = "checkout_requests_total";
pub const METRIC_LATENCY: &str = "checkout_latency_seconds";
pub const METRIC_FAILURES: &str = "checkout_failures_total";
pub const METRIC_RETRIES: &str = "checkout_retries_total";
pub const METRIC_DECLINES: &str = "checkout_declines_total";

pub const LOG_TARGET: &str = "checkout::client";
pub const TRACE_TARGET: &str = "checkout::trace";
