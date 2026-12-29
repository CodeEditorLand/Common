/**
 * # Common/Configuration/Source/Result/Function/Err.ts: builds an `AsyncErr<E>` with `ok: false`.
 *
 * @module Common/Configuration/Result/Function/Err
 */

import Fail from "../../EffectSmol/Function/Fail.js";

import type AsyncErr from "../../EffectSmol/Type/AsyncErr.js";

/** Returns an `AsyncErr<E>` with `ok: false` and `error: { type, cause? }`. */
export default <E extends string>(type: E, cause?: unknown): AsyncErr<E> =>
	Fail(type, cause);
