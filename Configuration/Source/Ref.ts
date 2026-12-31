/**
 * # Common/Configuration/Source/Ref.ts: synchronous mutable state cell with change notifications.
 *
 * @module Common/Configuration/Ref
 *
 * ## Contract
 *
 * - `createRef<T>(initial: T) -> Ref<T>`: exposes `get()`, `set(value)`, `update(fn)`, `subscribe(listener) -> unsubscribe`, and `changes: AsyncIterable<T>`.
 * - `set` and `update` MUST notify every subscriber synchronously after updating the stored value.
 * - `changes` MUST yield values notified after the iterator is created, queueing them while `next()` is not pending.
 * - `createSubscriptionRef` MUST be the same function as `createRef` (mechanism: direct alias).
 *
 * ## Limits
 *
 * - Does not emit the current value on subscribe or on iterator creation; `changes` never completes on its own.
 * - Does not batch, deduplicate, or compare values: `set(x)` notifies even when `x` equals the stored value.
 * - Does not resolve a pending `next()` promise when the iterator's `return()` is called, and a throwing listener interrupts remaining notifications.
 * - `createSubscriptionRef` adds no behavior of its own.
 *
 * ## Classification (Container/Carrier/Ontology)
 *
 * - Mechanism: synchronous mutable state cell with change notifications (operational primitive around Containers); the stored value and listener set are closure-owned runtime state, so it allocates no Container row.
 * - `createRef` in `Ref/Function/CreateRef.ts` is the one owner; `createSubscriptionRef` is a direct alias of the same function.
 */

export type { default as Ref } from "./Ref/Interface/Ref.js";

export { default as createRef } from "./Ref/Function/CreateRef.js";

/** Alias of `createRef`; adds no behavior of its own. */
export { default as createSubscriptionRef } from "./Ref/Function/CreateRef.js";
