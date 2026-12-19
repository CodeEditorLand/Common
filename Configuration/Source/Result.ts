/**
 * # Common/Configuration/Source/Result.ts: `Ok`/`Err` constructors and narrowing helpers for `Async` results.
 *
 * @module Common/Configuration/Result
 *
 * ## Contract
 *
 * - `Ok<T>(value) -> AsyncOk<T>` and `Err<E>(type, cause?) -> AsyncErr<E>`: non-promise constructors matching `EffectSmol`'s shapes.
 * - `isOk(result)` and `isErr(result)`: type guards on `result.ok`.
 * - `unwrap(result) -> T`: returns `value`, or throws when `ok` is false.
 * - `unwrapErr(result) -> { type, cause? }`: returns the error, or throws when `ok` is true.
 * - Refuses an `Err` passed to `unwrap` and an `Ok` passed to `unwrapErr` (mechanism: `throw new Error`).
 *
 * ## Limits
 *
 * - Does not preserve a narrow error type in `unwrap` (`AsyncErr<string>` only); `isOk` widens `E` to `string`.
 * - Does not wrap the thrown `unwrap`/`unwrapErr` errors as `AsyncErr`.
 * - Duplicates the shapes from `Async.succeed`/`Async.fail`; it adds only guards and throws.
 */

import type { AsyncErr, AsyncOk } from "./EffectSmol.js";

/** Returns an `AsyncOk<T>` with `ok: true`. */
export const Ok = <T>(value: T): AsyncOk<T> => ({ ok: true, value }) as const;

/** Returns an `AsyncErr<E>` with `ok: false` and `error: { type, cause? }`. */
export const Err = <E extends string>(type: E, cause?: unknown): AsyncErr<E> =>
	({ error: { cause, type }, ok: false }) as const;

/** Narrows a result to `AsyncOk<T>` when `ok` is true. */
export const isOk = <T>(
	result: AsyncOk<T> | AsyncErr<string>,
): result is AsyncOk<T> => result.ok === true;

/** Narrows a result to `AsyncErr<E>` when `ok` is false. */
export const isErr = <E extends string>(
	result: AsyncOk<unknown> | AsyncErr<E>,
): result is AsyncErr<E> => result.ok === false;

/** Returns `value`; throws an `Error` when the result is an `Err`. */
export const unwrap = <T>(result: AsyncOk<T> | AsyncErr<string>): T => {

	if (!result.ok)

		throw new Error(`unwrap() called on Err: ${result.error.type}`);

	return result.value;
};

/** Returns the error `{ type, cause? }`; throws an `Error` when the result is `Ok`. */
export const unwrapErr = <E extends string>(
	result: AsyncOk<unknown> | AsyncErr<E>,
): { type: E; cause?: unknown } => {

	if (result.ok) throw new Error("unwrapErr() called on Ok");

	return result.error;
};
