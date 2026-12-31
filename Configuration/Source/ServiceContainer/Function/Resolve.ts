/**
 * # Common/Configuration/Source/ServiceContainer/Function/Resolve.ts: resolves one token through a registry.
 *
 * @module Common/Configuration/ServiceContainer/Function/Resolve
 */

import type ServiceContainer from "../Interface/ServiceContainer.js";

import type Entry from "../Type/Entry.js";

import type ServiceToken from "../Type/ServiceToken.js";

import IsThenable from "./IsThenable.js";

/**
 * Resolve one token through a registry.
 *
 * Shared by both containers so the cycle, dependency and thenable rules cannot
 * drift apart.
 */
export default <T>(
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

	for (const dep of entry.Body.deps) {
		if (!has(dep))
			throw new Error(
				`Service ${String(token)} declares an unregistered dependency: ${String(dep)}`,
			);
	}

	resolving.add(token as ServiceToken<unknown>);

	let value: unknown;

	try {
		value = entry.Body.factory(container);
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