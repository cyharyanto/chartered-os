# Use latest matching receipts for limited prior-receipt queries

## Summary

Prior-receipt queries are the state channel for sequence-dependent Frame evaluation. The current receipt-store implementations apply limits while iterating insertion order, so `limit = 1` returns the oldest matching receipt rather than the latest matching receipt.

## Evidence

Related Introspection issue: /issues/3

Both the in-memory receipt store and the file-backed store's in-memory mirror filter from the start of the append-order vector and apply `.take(limit)` before cloning results.

## Recommended implementation

1. Define query ordering in the `ReceiptStore` contract: newest matching receipts first unless a caller explicitly requests another order.
2. Update both receipt-store implementations to use the same ordering.
3. Add tests with multiple matching receipts and `limit = 1` to prove the latest receipt is returned.
4. Confirm any evaluator prompt that consumes prior receipts still receives deterministic ordering and enough context to explain the state it used.

## Acceptance criteria

- [ ] A limited prior-receipt query returns the most recent relevant receipt by default.
- [ ] In-memory and file-backed receipt stores have identical query semantics.
- [ ] Existing filters for context, steward, and frame continue to apply.
