/**
 * # Common/Configuration/Source/Errors/Function/Unhandled.ts: builds an `UnhandledError` tagged error.
 *
 * @module Common/Configuration/Errors/Function/Unhandled
 */

import MakeError from "./MakeError.js";

import type UnhandledError from "../Type/UnhandledError.js";

/** Returns an `UnhandledError` tagged error carrying `message` and an optional `cause`. */
export default (message: string, cause?: unknown): UnhandledError =>
	MakeError("UnhandledError", { cause, message });
