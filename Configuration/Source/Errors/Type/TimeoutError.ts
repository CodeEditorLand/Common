/**
 * # Common/Configuration/Source/Errors/Type/TimeoutError.ts: tagged error carrying the timeout duration.
 *
 * @module Common/Configuration/Errors/Type/TimeoutError
 */

import type Tagged from "./Tagged.js";

/** Tagged error carrying the timeout duration in milliseconds. */
type TypeTimeoutError = Tagged<"Timeout", { ms: number }>;

export type { TypeTimeoutError as default };
