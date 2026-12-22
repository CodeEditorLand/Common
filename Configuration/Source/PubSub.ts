/**
 * # Common/Configuration/Source/PubSub.ts: synchronous fan-out event bus.
 *
 * @module Common/Configuration/PubSub
 *
 * ## Contract
 *
 * - `createPubSub<T>() -> PubSub<T>`: exposes `publish(value)`, `subscribe(listener) -> unsubscribe`, and `subscriberCount`.
 * - `publish` MUST invoke every listener synchronously in insertion order (mechanism: `Set` iteration).
 * - `subscribe` MUST return an idempotent unsubscribe that removes only that listener.
 *
 * ## Limits
 *
 * - Does not buffer, replay, or deliver to late subscribers; no back-pressure and no async delivery.
 * - Does not isolate listener failures: a throwing listener stops delivery to the remaining listeners.
 * - Does not guard against listeners subscribing or unsubscribing during `publish`.
 */

/** Synchronous fan-out bus; `publish` calls every listener in insertion order. */
export interface PubSub<T> {

	publish(value: T): void;

	subscribe(listener: (value: T) => void): () => void;

	readonly subscriberCount: number;
}

/** Creates a bus with no subscribers. */
export const createPubSub = <T>(): PubSub<T> => {

	const listeners = new Set<(value: T) => void>();

	return {
		publish(value) {
			for (const fn of listeners) fn(value);
		},

		subscribe(listener) {
			listeners.add(listener);

			return () => listeners.delete(listener);
		},

		get subscriberCount() {
			return listeners.size;
		},
	};
};
