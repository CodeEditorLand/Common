/**
 * # Common/Configuration/Source/PubSub/Interface/PubSub.ts: synchronous fan-out bus contract.
 *
 * @module Common/Configuration/PubSub/Interface/PubSub
 */

/** Synchronous fan-out bus; `publish` calls every listener in insertion order. */
export default interface Interface<T> {

	publish(value: T): void;

	subscribe(listener: (value: T) => void): () => void;

	readonly subscriberCount: number;
}
