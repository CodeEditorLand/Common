/**
 * # Common/Configuration/Source/Ref/Function/CreateRef.ts: creates a ref holding `initial` with no subscribers.
 *
 * @module Common/Configuration/Ref/Function/CreateRef
 */

import type Ref from "../Interface/Ref.js";

/** Creates a ref holding `initial` with no subscribers. */
export default <T>(initial: T): Ref<T> => {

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
