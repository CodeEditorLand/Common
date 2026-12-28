/**
 * # Common/Configuration/Source/Errors/Value/Errors.ts: factories for the common tagged error variants.
 *
 * @module Common/Configuration/Errors/Value/Errors
 */

import NotFound from "../Function/NotFound.js";

import StateLockPoisoned from "../Function/StateLockPoisoned.js";

import Timeout from "../Function/Timeout.js";

import Unhandled from "../Function/Unhandled.js";

/** Factories for the common tagged error variants. */
export default {

	notFound: NotFound,

	stateLockPoisoned: StateLockPoisoned,

	timeout: Timeout,

	unhandled: Unhandled,
} as const;
