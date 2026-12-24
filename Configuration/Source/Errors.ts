/**
 * # Common/Configuration/Source/Errors.ts: tagged discriminated-union error factories.
 *
 * @module Common/Configuration/Errors
 *
 * ## Contract
 *
 * - `makeError<E, R>(type, extra?) -> Tagged<E, R>`: returns `{ type, ...extra }`; errors are plain objects, not classes.
 * - `Errors.notFound(id?)`, `Errors.timeout(ms)`, `Errors.stateLockPoisoned(context)`, `Errors.unhandled(message, cause?)` return the matching `Tagged` shapes.
 * - Callers MUST discriminate on `error.type` (mechanism: literal `type` in each `Tagged` variant).
 *
 * ## Limits
 *
 * - Does not validate `extra` at runtime; the cast in `makeError` trusts `R`.
 * - Does not capture stacks, subclass `Error`, or pass `instanceof Error`.
 * - `Tagged` is structural: any object with the matching `type` literal is assignable.
 */

export type { default as Tagged } from "./Errors/Type/Tagged.js";

export { default as makeError } from "./Errors/Function/MakeError.js";

export type { default as UnhandledError } from "./Errors/Type/UnhandledError.js";

export type { default as TimeoutError } from "./Errors/Type/TimeoutError.js";

export type { default as NotFoundError } from "./Errors/Type/NotFoundError.js";

export type { default as StateLockPoisoned } from "./Errors/Type/StateLockPoisoned.js";

export { default as Errors } from "./Errors/Value/Errors.js";
