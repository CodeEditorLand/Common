/**
 * # Common/Configuration/Source/Errors/Function/Timeout.ts: builds a `Timeout` tagged error.
 *
 * @module Common/Configuration/Errors/Function/Timeout
 */

import MakeError from "./MakeError.js";

import type TimeoutError from "../Type/TimeoutError.js";

/** Returns a `Timeout` tagged error carrying the duration in milliseconds. */
export default (ms: number): TimeoutError => MakeError("Timeout", { ms });
