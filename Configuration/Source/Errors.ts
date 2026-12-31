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
 * - `SerializeError`/`ParseWireError` and the `ErrorTaxonomy` lookup helpers are
 *   re-exported from the generated `TypeScript/Function/ErrorTaxonomy.ts`
 *   (which re-exports the compact `ErrorCode`/`UnknownErrorCode`/
 *   `RenderMessageTemplate` constants from `ErrorTaxonomy/Constants.ts`); the
 *   generated serializer maps tagged errors, thrown strings, `Error` instances
 *   and wire payloads onto the one stable error-code taxonomy.
 *
 * ## Limits
 *
 * - Does not validate `extra` at runtime; the cast in `makeError` trusts `R`.
 * - Does not capture stacks, subclass `Error`, or pass `instanceof Error`.
 * - `Tagged` is structural: any object with the matching `type` literal is assignable.
 *
 * ## Classification (Container/Carrier/Ontology)
 *
 * - Atom payloads: `Tagged<E, R>`, `NotFoundError`, `TimeoutError`, `StateLockPoisoned` and `UnhandledError` are discriminated error atoms (`type` literal + payload); `makeError` and `Errors` are atom constructors.
 * - The canonical first-party error rows are `ErrorDescriptor`/`ErrorWire` (Container rows) in `TypeScript/Function/ErrorTaxonomy.ts`; `SerializeError` maps these error atoms (and thrown strings/Error instances/wire payloads) onto one `ErrorWire` row. No parallel Container row family is defined here.
 */

export type { default as Tagged } from "./Errors/Type/Tagged.js";

export { default as makeError } from "./Errors/Function/MakeError.js";

export type { default as UnhandledError } from "./Errors/Type/UnhandledError.js";

export type { default as TimeoutError } from "./Errors/Type/TimeoutError.js";

export type { default as NotFoundError } from "./Errors/Type/NotFoundError.js";

export type { default as StateLockPoisoned } from "./Errors/Type/StateLockPoisoned.js";

export { default as Errors } from "./Errors/Value/Errors.js";

export {
	ErrorCodes,
	ErrorTaxonomy,
	FindError,
	FromgRPCStatus,
	FromHTTPStatus,
	FromLegacyErrorType,
	FromRPCCode,
	FromTauriCode,
	ParseWireError,
	RenderErrorMessage,
	ResolveErrorCode,
	SerializeError,
	UnknownErrorCode,
} from "../../TypeScript/Function/ErrorTaxonomy.js";

export type {
	ErrorCategory,
	ErrorCode,
	ErrorDescriptor,
	ErrorSeverity,
	ErrorWire,
} from "../../TypeScript/Function/ErrorTaxonomy.js";
