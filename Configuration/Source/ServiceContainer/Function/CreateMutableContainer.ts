/**
 * # Common/Configuration/Source/ServiceContainer/Function/CreateMutableContainer.ts: creates a lazy override container over a frozen base.
 *
 * @module Common/Configuration/ServiceContainer/Function/CreateMutableContainer
 */

import type ServiceContainer from "../Interface/ServiceContainer.js";

import { CreateServiceEntry } from "../Type/Entry.js";

import type Entry from "../Type/Entry.js";

import type ServiceFactory from "../Type/ServiceFactory.js";

import type ServiceToken from "../Type/ServiceToken.js";

import Resolve from "./Resolve.js";

/**
 * Mutable variant for tests: wraps a frozen base and allows per-token
 * overrides. An override replaces the base registration on purpose, and is
 * resolved lazily under the same cycle, dependency and thenable rules. Any
 * registration clears the override cache, so a dependent already resolved from
 * an earlier override cannot keep serving the stale instance.
 */
export default (base: ServiceContainer): ServiceContainer => {
	const overrides = new Map<ServiceToken<unknown>, Entry>();

	const cache = new Map<ServiceToken<unknown>, unknown>();

	const resolving = new Set<ServiceToken<unknown>>();

	let frozen = false;

	const container: ServiceContainer = {
		register(token, factory, opts = {}) {
			if (frozen)
				throw new Error(
					`ServiceContainer is frozen; cannot register ${String(token)}`,
				);

			overrides.set(
				token as ServiceToken<unknown>,
				CreateServiceEntry({
					deps: opts.deps ?? [],
					factory: factory as ServiceFactory<unknown>,
				}),
			);

			// An override can change what every already-resolved dependent
			// returned, not only the re-registered token. Drop the whole
			// override cache so those dependents resolve again against the
			// new registration.
			cache.clear();

			return this;
		},

		registerAll(entries) {
			for (const [token, factory, deps] of entries)
				this.register(token, factory, { deps: deps ?? [] });

			return this;
		},

		get<T>(token: ServiceToken<T>): T {
			if (!overrides.get(token as ServiceToken<unknown>))
				return base.get(token);

			return Resolve(
				token,

				(Key) => overrides.get(Key),

				(Key) =>
					overrides.has(Key) || base.has(Key as ServiceToken<never>),

				cache,

				resolving,

				container,
			);
		},

		has<T>(token: ServiceToken<T>): boolean {
			return (
				overrides.has(token as ServiceToken<unknown>) ||
				base.has(token as ServiceToken<never>)
			);
		},

		freeze() {
			frozen = true;

			return this;
		},
	};

	return container;
};