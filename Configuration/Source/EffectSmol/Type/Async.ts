/**
 * # Common/Configuration/Source/EffectSmol/Type/Async.ts: promise of an `AsyncOk<T>` or `AsyncErr<E>`; failures are values.
 *
 * @module Common/Configuration/EffectSmol/Type/Async
 */

import type AsyncErr from "./AsyncErr.js";
import type AsyncOk from "./AsyncOk.js";

/** Promise of an `AsyncOk<T>` or `AsyncErr<E>`; failures are values. */
type TypeAsyncType<T, E extends string = string> = Promise<
	AsyncOk<T> | AsyncErr<E>
>;

export type { TypeAsyncType as default };
