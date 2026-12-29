/**
 * # Common/Configuration/Source/Result/Function/IsErr.ts: narrows a result to `AsyncErr<E>`.
 *
 * @module Common/Configuration/Result/Function/IsErr
 */

import type AsyncErr from "../../EffectSmol/Type/AsyncErr.js";

import type AsyncOk from "../../EffectSmol/Type/AsyncOk.js";

/** Narrows a result to `AsyncErr<E>` when `ok` is false. */
export default <E extends string>(
	result: AsyncOk<unknown> | AsyncErr<E>,
): result is AsyncErr<E> => result.ok === false;
