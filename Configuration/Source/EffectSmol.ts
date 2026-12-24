/**
 * # Common/Configuration/Source/EffectSmol.ts: dependency-free `Async` result primitives.
 *
 * @module Common/Configuration/EffectSmol
 *
 * ## Contract
 *
 * - `Async<T, E>` = `Promise<AsyncOk<T> | AsyncErr<E>>`; `AsyncErr` carries `ok: false` and `error: { type, cause? }`.
 * - `Async.succeed(value) -> AsyncOk<T>`, `Async.fail(type, cause?) -> AsyncErr<E>`, `Async.void -> AsyncOk<void>`.
 * - `Async.from(() => Promise<T>) -> Async<T>` and `Async.try(() => T) -> Async<T>`: catch throws as `AsyncErr<"UnhandledError">`.
 * - `Async.map`, `Async.flatMap`, `Async.catch`: transform the ok value, chain async results, or recover from an error.
 * - `Async.timeout(a, ms) -> Async<T, E | "Timeout">`: races `a` against a timer and clears the timer on both paths.
 * - `Async.abortable(a, signal) -> Async<T, E | "Aborted">`: settles `Aborted` immediately when already aborted, else races an `abort` listener and removes it in `finally`.
 * - `Async.sleep(ms) -> Promise<void>`.
 * - `MUST NOT` depend on any package; failures are values, not exceptions.
 *
 * ## Limits
 *
 * - `timeout` and `abortable` settle only the returned value; they do not cancel work in flight or pass the signal into the operation.
 * - `catch` callback must return `Async<T>` with the default error type, so it cannot preserve a narrower `E`.
 * - `map`, `flatMap`, and `catch` do not convert exceptions thrown synchronously by their callback into `AsyncErr`; the returned promise rejects.
 * - Does not provide fibers, scopes, schedules, retries, or structured concurrency.
 */

import type AsyncResult from "./EffectSmol/Type/Async.js";

export type { default as AsyncOk } from "./EffectSmol/Type/AsyncOk.js";

export type { default as AsyncErr } from "./EffectSmol/Type/AsyncErr.js";

export type Async<T, E extends string = string> = AsyncResult<T, E>;

export { default as Async } from "./EffectSmol/Value/Async.js";
