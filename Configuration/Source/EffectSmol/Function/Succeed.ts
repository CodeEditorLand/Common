/**
 * # Common/Configuration/Source/EffectSmol/Function/Succeed.ts: builds an `AsyncOk<T>` value.
 *
 * @module Common/Configuration/EffectSmol/Function/Succeed
 */

import type AsyncOk from "../Type/AsyncOk.js";

/** Returns `{ ok: true, value }`. */
export default <T>(value: T): AsyncOk<T> => ({ ok: true, value }) as const;
