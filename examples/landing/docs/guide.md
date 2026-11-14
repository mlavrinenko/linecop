# The checkout guide

This page explains the checkout flow. The docs restriction caps it so the
guide stays a quick read, not an appendix.

## Create an order

Send the order id, total and currency to the checkout endpoint. Keep the
idempotency key for the retry.

## Confirm the payment

The provider posts the result to the webhook. Verify the signature before
you trust the body.

## Refund an order

A refund needs the original order id and a reason. The API answers with the
refund status.

## Retry a failure

Retry only the statuses in the retry list. A network error is safe to
repeat with the same idempotency key.

## Read the report

Run linecop after a change. Split the files that are over, then run it
again.

## Ship

Run the same command in CI. The gate fails the branch before review when a
file is over its limit.
