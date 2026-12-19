/**
 * # Common/Configuration/Source/Container.ts: synchronous service-token container and DI layer.
 *
 * @module Common/Configuration/Container
 *
 * ## Contract
 *
 * - `createToken<T>(name: string) -> ServiceToken<T>`: returns the process-global `Symbol.for("Land.Service.<name>")` token.
 * - `createContainer() -> ServiceContainer`: registry with `register`, `registerAll`, `get`, `has`, `freeze`.
 * - `get<T>(token) -> T`: resolves synchronously, memoises the factory result, and passes the container to the factory.
 * - `createMutableContainer(base) -> ServiceContainer`: lazy per-token overrides; unoverridden tokens fall through to `base`.
 * - `createLayer` / `createMockLayer` return `Layer<T>` records; the container does not consume them itself.
 * - Identical re-registration (same factory reference) MUST be idempotent; a different factory MUST throw (mechanism: `register`).
 * - Refuses an unregistered token, a resolution cycle, an unregistered declared dependency, a thenable factory result, and registration after `freeze()` (mechanism: `throw new Error` in `Resolve`/`register`).
 * - `has` MUST NOT call the factory; `freeze()` MUST NOT stop resolution.
 *
 * ## Limits
 *
 * - Does not support async factories, scopes, disposal, or dependency-order guarantees beyond declared `deps` checks.
 * - Does not validate declared dependencies at registration time; a missing dependency throws only on `get`.
 * - On the mutable container, `register` always overwrites without conflict detection and clears only that token's cached instance, not dependents already resolved from it.
 * - Does not make tokens private: `Symbol.for` shares one token per name across the process.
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

/** Returns the process-global `Symbol.for("Land.Service.<name>")` token. */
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

/** One token, factory, and declared dependencies; the container does not consume it itself. */
export interface Layer<T> {

	readonly token: ServiceToken<T>;

	readonly factory: ServiceFactory<T>;

	readonly deps: readonly ServiceToken<unknown>[];
}

/** Creates a `Layer<T>` record binding a token to a factory and dependencies. */
export const createLayer = <T>(
	token: ServiceToken<T>,

	factory: ServiceFactory<T>,

	deps: ServiceToken<unknown>[] = [],
): Layer<T> => ({ deps, factory, token });

/** Creates a `Layer<T>` whose factory always returns `mock` with no dependencies. */
export const createMockLayer = <T>(
	token: ServiceToken<T>,

	mock: T,
): Layer<T> => ({
	deps: [],
	factory: () => mock,
	token,
});

// ──────────────────────────────────────────────
// Service container (replaces Layer.mergeAll)
// ──────────────────────────────────────────────

/** Synchronous service registry with memoised resolution and an optional freeze. */
export interface ServiceContainer {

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

/** Creates an empty container; each container owns its own registry and cache. */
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
				deps: opts.deps ?? [],
				factory: factory as ServiceFactory<unknown>,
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
				deps: opts.deps ?? [],
				factory: factory as ServiceFactory<unknown>,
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
