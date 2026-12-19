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
 */

/** Mutable state cell; `set`/`update` notify subscribers synchronously. */
export interface Ref<T> {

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

/** Creates a ref holding `initial` with no subscribers. */
export const createRef = <T>(initial: T): Ref<T> => {

	let current = initial;

	const listeners = new Set<(value: T) => void>();

	const notify = (value: T) => {
		for (const fn of listeners) fn(value);
	};

	const ref: Ref<T> = {
		get: () => current,

		set(value) {
			current = value;

			notify(value);
		},

		update(fn) {
			current = fn(current);

			notify(current);
		},

		subscribe(listener) {
			listeners.add(listener);

			return () => listeners.delete(listener);
		},

		get changes() {
			return {
				[Symbol.asyncIterator](): AsyncIterator<T> {
					let resolve: ((r: IteratorResult<T>) => void) | null = null;

					const queue: T[] = [];

					let done = false;

					const unsub = ref.subscribe((v) => {
						if (resolve) {
							const r = resolve;

							resolve = null;

							r({ done: false, value: v });
						} else {
							queue.push(v);
						}
					});

					return {
						next() {
							if (queue.length > 0) {
								return Promise.resolve({
									done: false,
									value: queue.shift() as T,
								});
							}

							if (done) {
								return Promise.resolve({
									done: true,
									value: undefined as unknown as T,
								});
							}

							return new Promise<IteratorResult<T>>((r) => {
								resolve = r;
							});
						},

						return() {
							done = true;

							unsub();

							return Promise.resolve({
								done: true,
								value: undefined as unknown as T,
							});
						},
					};
				},
			};
		},
	};

	return ref;
};

/** Alias of `createRef`; adds no behavior of its own. */
export const createSubscriptionRef = createRef;
