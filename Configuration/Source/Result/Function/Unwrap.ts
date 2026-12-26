/**
 * # Common/Configuration/Source/Result/Function/Unwrap.ts: returns an ok value or throws.
 *
 * @module Common/Configuration/Result/Function/Unwrap
 */

import type AsyncErr from "../../EffectSmol/Type/AsyncErr.js";

import type AsyncOk from "../../EffectSmol/Type/AsyncOk.js";

/** Returns `value`; throws an `Error` when the result is an `Err`. */
export default <T>(result: AsyncOk<T> | AsyncErr<string>): T => {

	if (!result.ok)

		throw new Error(`unwrap() called on Err: ${result.error.type}`);

	return result.value;
};
