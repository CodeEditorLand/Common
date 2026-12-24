/**
 * # Common/Configuration/Source/Result/Function/Ok.ts: builds an `AsyncOk<T>` with `ok: true`.
 *
 * @module Common/Configuration/Result/Function/Ok
 */

import Succeed from "../../EffectSmol/Function/Succeed.js";

import type AsyncOk from "../../EffectSmol/Type/AsyncOk.js";

/** Returns an `AsyncOk<T>` with `ok: true`. */
export default <T>(value: T): AsyncOk<T> => Succeed(value);
