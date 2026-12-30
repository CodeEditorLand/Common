/**
 * # Common/Configuration/Source/PubSub/Function/CreatePubSub.ts: creates a bus with no subscribers.
 *
 * @module Common/Configuration/PubSub/Function/CreatePubSub
 */

import type PubSub from "../Interface/PubSub.js";

/** Creates a bus with no subscribers. */
export default <T>(): PubSub<T> => {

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
