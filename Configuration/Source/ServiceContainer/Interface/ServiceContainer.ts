/**
 * # Common/Configuration/Source/ServiceContainer/Interface/ServiceContainer.ts: synchronous service registry contract.
 *
 * @module Common/Configuration/ServiceContainer/Interface/ServiceContainer
 */

import type ServiceFactory from "../Type/ServiceFactory.js";
import type ServiceToken from "../Type/ServiceToken.js";

/** Synchronous service registry with memoised resolution and an optional freeze. */
export default interface Interface {
	/** Registers a factory; identical re-registration is idempotent, a different one throws. */
	register<T>(
		token: ServiceToken<T>,

		factory: ServiceFactory<T>,

		opts?: { deps?: ServiceToken<unknown>[] },
	): this;

	/** Registers every `[token, factory, deps?]` tuple in order. */
	registerAll(
		entries: Array<
			[
				ServiceToken<unknown>,

				ServiceFactory<unknown>,

				ServiceToken<unknown>[]?,
			]
		>,
	): this;

	/** Resolves a token synchronously, memoising the factory result. */
	get<T>(token: ServiceToken<T>): T;

	/** Whether a token is registered, without constructing it. */
	has<T>(token: ServiceToken<T>): boolean;

	/** Refuses later registration; resolution keeps working. */
	freeze(): this;
}
