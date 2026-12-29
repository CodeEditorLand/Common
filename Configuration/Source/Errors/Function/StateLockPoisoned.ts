/**
 * # Common/Configuration/Source/Errors/Function/StateLockPoisoned.ts: builds a `StateLockPoisoned` tagged error.
 *
 * @module Common/Configuration/Errors/Function/StateLockPoisoned
 */

import type StateLockPoisoned from "../Type/StateLockPoisoned.js";

import MakeError from "./MakeError.js";

/** Returns a `StateLockPoisoned` tagged error carrying the lock context. */
export default (context: string): StateLockPoisoned =>
	MakeError("StateLockPoisoned", { context });
