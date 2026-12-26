/**
 * # Common/Configuration/Source/Result/Function/UnwrapErr.ts: returns an error or throws.
 *
 * @module Common/Configuration/Result/Function/UnwrapErr
 */

import type AsyncErr from "../../EffectSmol/Type/AsyncErr.js";

import type AsyncOk from "../../EffectSmol/Type/AsyncOk.js";

/** Returns the error `{ type, cause? }`; throws an `Error` when the result is `Ok`. */
export default <E extends string>(
	result: AsyncOk<unknown> | AsyncErr<E>,
): { type: E; cause?: unknown } => {

	if (result.ok) throw new Error("unwrapErr() called on Ok");

	return result.error;
};
