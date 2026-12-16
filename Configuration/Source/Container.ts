/**
 * Container - service token, registration, and DI layer.
 *
 * Replaces Effect-TS `Context.Tag`, `Layer`, and `Effect.gen` service lookups
 * with a simple symbol-keyed memoising container.
 *
 * The container is synchronous by contract. A factory that returns a thenable
 * is a registration error, not something to await later: there is no async
 * `build`, and a half-started async factory is worse than a refusal.
 */

import { Async as AsyncNS, type Async } from "./EffectSmol.js";

// ──────────────────────────────────────────────
// Service token (replaces Context.Tag)
// ──────────────────────────────────────────────

/**
 * A nominal service token. `T` is carried as a phantom optional property so the
 * generic actually discriminates: without it, `ServiceToken<number>` and
 * `ServiceToken<string>` are structurally identical and TypeScript accepts
 * assigning one to the other, which silently defeats the point of a typed
 * token. The property is optional and never materialised, so runtime shape is
 * unchanged and existing `as unknown as ServiceToken<T>` casts still compile.
 */
export type ServiceToken<T> = symbol & {

	readonly __kind: "token";

	readonly __type?: T;
};

export const createToken = <T>(name: string): ServiceToken<T> =>
	Symbol.for(`Land.Service.${name}`) as unknown as ServiceToken<T>;

// ──────────────────────────────────────────────
// Service factory type
// ──────────────────────────────────────────────

/**
 * A factory resolves synchronously. An asynchronous service needs an explicit
 * initialisation step that the caller awaits, not a hidden promise inside
 * `get`.
 */
export type ServiceFactory<T> = (container: ServiceContainer) => T;

/** One registered service. */
type Entry = {

	readonly factory: ServiceFactory<unknown>;

	readonly deps: readonly ServiceToken<unknown>[];
};

/** A thenable, without calling it. */
const IsThenable = (value: unknown): boolean =>
	(typeof value === "object" || typeof value === "function") &&
	value !== null &&
	typeof (value as { then?: unknown }).then === "function";

/**
 * Resolve one token through a registry.
 *
 * Shared by both containers so the cycle, dependency and thenable rules cannot
 * drift apart.
 */
const Resolve = <T>(
	token: ServiceToken<T>,

	lookup: (token: ServiceToken<unknown>) => Entry | undefined,

	has: (token: ServiceToken<unknown>) => boolean,

	cache: Map<ServiceToken<unknown>, unknown>,

	resolving: Set<ServiceToken<unknown>>,

	container: ServiceContainer,
): T => {

	if (cache.has(token)) return cache.get(token) as T;

	const entry = lookup(token as ServiceToken<unknown>);

	if (!entry) throw new Error(`Service not registered: ${String(token)}`);

	if (resolving.has(token as ServiceToken<unknown>))

		throw new Error(
			`Service resolution cycle at ${String(token)}: a factory depends on the service it provides`,
		);

	for (const dep of entry.deps) {
		if (!has(dep))

			throw new Error(
				`Service ${String(token)} declares an unregistered dependency: ${String(dep)}`,
			);
	}

	resolving.add(token as ServiceToken<unknown>);

	let value: unknown;

	try {
		value = entry.factory(container);
	} finally {
		resolving.delete(token as ServiceToken<unknown>);
	}

	if (IsThenable(value))

		throw new Error(
			`Service factory for ${String(token)} returned a thenable; the container resolves synchronously, so provide an explicit initialisation step instead`,
		);

	cache.set(token as ServiceToken<unknown>, value);

	return value as T;
};

// ──────────────────────────────────────────────
// Layer (replaces Effect Layer)
// ──────────────────────────────────────────────

export interface Layer<T> {

	readonly token: ServiceToken<T>;

	readonly factory: ServiceFactory<T>;

	readonly deps: readonly ServiceToken<unknown>[];
}

export const createLayer = <T>(
	token: ServiceToken<T>,

	factory: ServiceFactory<T>,

	deps: ServiceToken<unknown>[] = [],
): Layer<T> => ({ token, factory, deps });

export const createMockLayer = <T>(
	token: ServiceToken<T>,

	mock: T,
): Layer<T> => ({
	token,
	factory: () => mock,
	deps: [],
});

// ──────────────────────────────────────────────
// Service container (replaces Layer.mergeAll)
// ──────────────────────────────────────────────

export interface ServiceContainer {

	register<T>(
		token: ServiceToken<T>,

		factory: ServiceFactory<T>,

		opts?: { deps?: ServiceToken<unknown>[] },
	): this;

	registerAll(
		entries: Array<
			[
				ServiceToken<unknown>,

				ServiceFactory<unknown>,

				ServiceToken<unknown>[]?,
			]
		>,
	): this;

	get<T>(token: ServiceToken<T>): T;

	/** Whether a token is registered, without constructing it. */
	has<T>(token: ServiceToken<T>): boolean;

	freeze(): this;
}

export const createContainer = (): ServiceContainer => {

	const registry = new Map<ServiceToken<unknown>, Entry>();

	const cache = new Map<ServiceToken<unknown>, unknown>();

	const resolving = new Set<ServiceToken<unknown>>();

	let frozen = false;

	const container: ServiceContainer = {
		register(token, factory, opts = {}) {
			if (frozen)

				throw new Error(
					`Container is frozen; cannot register ${String(token)}`,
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

			registry.set(token as ServiceToken<unknown>, {
				factory: factory as ServiceFactory<unknown>,
				deps: opts.deps ?? [],
			});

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

/**
 * Mutable variant for tests: wraps a frozen base and allows per-token
 * overrides. An override replaces the base registration on purpose, and is
 * resolved lazily under the same cycle, dependency and thenable rules.
 */
export const createMutableContainer = (
	base: ServiceContainer,
): ServiceContainer => {

	const overrides = new Map<ServiceToken<unknown>, Entry>();

	const cache = new Map<ServiceToken<unknown>, unknown>();

	const resolving = new Set<ServiceToken<unknown>>();

	let frozen = false;

	const container: ServiceContainer = {
		register(token, factory, opts = {}) {
			if (frozen)

				throw new Error(
					`Container is frozen; cannot register ${String(token)}`,
				);

			overrides.set(token as ServiceToken<unknown>, {
				factory: factory as ServiceFactory<unknown>,
				deps: opts.deps ?? [],
			});

			cache.delete(token as ServiceToken<unknown>);

			return this;
		},

		registerAll(entries) {
			for (const [token, factory, deps] of entries)

				this.register(token, factory, { deps: deps ?? [] });

			return this;
		},

		get<T>(token: ServiceToken<T>): T {
			const entry = overrides.get(token as ServiceToken<unknown>);

			if (!entry) return base.get(token);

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
