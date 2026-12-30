/**
 * # Common/Configuration/Source/Ref/Interface/Ref.ts: mutable state cell contract.
 *
 * @module Common/Configuration/Ref/Interface/Ref
 */

/** Mutable state cell; `set`/`update` notify subscribers synchronously. */
export default interface Interface<T> {

	/** Returns the current value. */
	get(): T;

	/** Stores `value` and notifies subscribers. */
	set(value: T): void;

	/** Replaces the value with `fn(current)` and notifies subscribers. */
	update(fn: (current: T) => T): void;

	/** Registers a listener; returns an idempotent unsubscribe. */
	subscribe(listener: (value: T) => void): () => void;

	/** Yields values notified after the iterator is created. */
	readonly changes: AsyncIterable<T>;
}
