/**
 * # Common/Configuration/Source/Result/Function/IsOk.ts: narrows a result to `AsyncOk<T>`.
 *
 * @module Common/Configuration/Result/Function/IsOk
 */

import type AsyncErr from "../../EffectSmol/Type/AsyncErr.js";

import type AsyncOk from "../../EffectSmol/Type/AsyncOk.js";

/** Narrows a result to `AsyncOk<T>` when `ok` is true. */
export default <T>(
	result: AsyncOk<T> | AsyncErr<string>,
): result is AsyncOk<T> => result.ok === true;
