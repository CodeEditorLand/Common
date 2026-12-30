/**
 * # Common/Configuration/Source/EffectSmol/Function/FlatMap.ts: chains async results.
 *
 * @module Common/Configuration/EffectSmol/Function/FlatMap
 */

import type Async from "../Type/Async.js";

import type AsyncErr from "../Type/AsyncErr.js";

/** Chains `fn` on the ok value; an error passes through unchanged. */
export default async <T, U, E extends string, F extends string>(
	a: Async<T, E>,

	fn: (value: T) => Async<U, F>,
): Async<U, E | F> => {

	const r = await a;

	if (r.ok) return fn(r.value) as Async<U, E | F>;

	return r as unknown as AsyncErr<E>;
};
