/**
 * # Common/Configuration/Source/EffectSmol/Function/Map.ts: transforms the ok value of an `Async` result.
 *
 * @module Common/Configuration/EffectSmol/Function/Map
 */

import type Async from "../Type/Async.js";

import type AsyncErr from "../Type/AsyncErr.js";

import type AsyncOk from "../Type/AsyncOk.js";

import Succeed from "./Succeed.js";

/** Transforms an ok value with `fn`; an error passes through unchanged. */
export default async <T, U, E extends string>(
	a: Async<T, E>,

	fn: (value: T) => U,
): Async<U, E> => {

	const r = await a;

	if (r.ok) return Succeed(fn(r.value)) as AsyncOk<U>;

	return r as unknown as AsyncErr<E>;
};
