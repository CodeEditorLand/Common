/**
 * # Common/Configuration/Source/Result.ts: `Ok`/`Err` constructors and narrowing helpers for `Async` results.
 *
 * @module Common/Configuration/Result
 *
 * ## Contract
 *
 * - `Ok<T>(value) -> AsyncOk<T>` and `Err<E>(type, cause?) -> AsyncErr<E>`: non-promise constructors delegating to `EffectSmol/Function/Succeed` and `EffectSmol/Function/Fail`.
 * - `isOk(result)` and `isErr(result)`: type guards on `result.ok`.
 * - `unwrap(result) -> T`: returns `value`, or throws when `ok` is false.
 * - `unwrapErr(result) -> { type, cause? }`: returns the error, or throws when `ok` is true.
 * - Refuses an `Err` passed to `unwrap` and an `Ok` passed to `unwrapErr` (mechanism: `throw new Error`).
 *
 * ## Limits
 *
 * - Does not preserve a narrow error type in `unwrap` (`AsyncErr<string>` only); `isOk` widens `E` to `string`.
 * - Does not wrap the thrown `unwrap`/`unwrapErr` errors as `AsyncErr`.
 * - Delegates the shapes to `Async.succeed`/`Async.fail`; it adds only guards and throws.
 *
 * ## Classification (Container/Carrier/Ontology)
 *
 * - `Ok<T>`/`Err<E>` construct the Result atom payloads `AsyncOk<T>`/`AsyncErr<E>`; `isOk`/`isErr`/`unwrap`/`unwrapErr` are pure narrowing/mechanism functions.
 * - No Container row is defined here: Result/Either are atom payload types per the Carrier theory; error rows live in `ErrorTaxonomy` (`ErrorDescriptor`/`ErrorWire`).
 */

export { default as Ok } from "./Result/Function/Ok.js";

export { default as Err } from "./Result/Function/Err.js";

export { default as isOk } from "./Result/Function/IsOk.js";

export { default as isErr } from "./Result/Function/IsErr.js";

export { default as unwrap } from "./Result/Function/Unwrap.js";

export { default as unwrapErr } from "./Result/Function/UnwrapErr.js";
