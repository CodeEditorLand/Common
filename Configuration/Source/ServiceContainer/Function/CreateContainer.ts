/**
 * # Common/Configuration/Source/ServiceContainer/Function/CreateContainer.ts: creates an empty service container.
 *
 * @module Common/Configuration/ServiceContainer/Function/CreateContainer
 */

import type ServiceContainer from "../Interface/ServiceContainer.js";

import { CreateServiceEntry } from "../Type/Entry.js";

import type Entry from "../Type/Entry.js";

import type ServiceFactory from "../Type/ServiceFactory.js";

import type ServiceToken from "../Type/ServiceToken.js";

import Resolve from "./Resolve.js";

/** Creates an empty container; each container owns its own registry and cache. */
export default (): ServiceContainer => {
	const registry = new Map<ServiceToken<unknown>, Entry>();

	const cache = new Map<ServiceToken<unknown>, unknown>();

	const resolving = new Set<ServiceToken<unknown>>();

	let frozen = false;

	const container: ServiceContainer = {
		register(token, factory, opts = {}) {
			if (frozen)
				throw new Error(
					`ServiceContainer is frozen; cannot register ${String(token)}`,
				);

			const existing = registry.get(token as ServiceToken<unknown>);

			if (existing) {
				// Registering the identical factory again is idempotent: a
				// repeated module-level registration must not fail. A different
				// factory is a conflict, not a silent first-wins.
				if (existing.factory === factory) return this;

				throw new Error(
					`Service already registered with a different factory: ${String(token)}`,
				);
			}

			registry.set(
				token as ServiceToken<unknown>,
				CreateServiceEntry({
					deps: opts.deps ?? [],
					factory: factory as ServiceFactory<unknown>,
				}),
			);

			return this;
		},

		registerAll(entries) {
			for (const [token, factory, deps] of entries)
				this.register(token, factory, { deps: deps ?? [] });

			return this;
		},

		get<T>(token: ServiceToken<T>): T {
			return Resolve(
				token,

				(Key) => registry.get(Key),

				(Key) => registry.has(Key),

				cache,

				resolving,

				container,
			);
		},

		has<T>(token: ServiceToken<T>): boolean {
			return registry.has(token as ServiceToken<unknown>);
		},

		freeze() {
			// Freeze stops registration. Resolution still works: an already
			// registered service is not a registration.
			frozen = true;

			return this;
		},
	};

	return container;
};