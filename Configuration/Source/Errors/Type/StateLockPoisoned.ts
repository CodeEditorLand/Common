/**
 * # Common/Configuration/Source/Errors/Type/StateLockPoisoned.ts: tagged error carrying the lock context.
 *
 * @module Common/Configuration/Errors/Type/StateLockPoisoned
 */

import type Tagged from "./Tagged.js";

/** Tagged error carrying the lock context string. */
type TypeStateLockPoisoned = Tagged<"StateLockPoisoned", { context: string }>;

export type { TypeStateLockPoisoned as default };
