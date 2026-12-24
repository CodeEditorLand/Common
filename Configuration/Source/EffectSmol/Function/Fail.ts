/**
 * # Common/Configuration/Source/EffectSmol/Function/Fail.ts: builds an `AsyncErr<E>` value.
 *
 * @module Common/Configuration/EffectSmol/Function/Fail
 */

import type AsyncErr from "../Type/AsyncErr.js";

/** Returns `{ ok: false, error: { type, cause? } }`. */
export default <E extends string>(type: E, cause?: unknown): AsyncErr<E> =>
	({ error: { cause, type }, ok: false }) as const;
