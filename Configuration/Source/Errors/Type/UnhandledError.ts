/**
 * # Common/Configuration/Source/Errors/Type/UnhandledError.ts: tagged error carrying a message and optional cause.
 *
 * @module Common/Configuration/Errors/Type/UnhandledError
 */

import type Tagged from "./Tagged.js";

/** Tagged error carrying a message and optional cause. */
type TypeUnhandledError = Tagged<"UnhandledError", { message: string }>;

export type { TypeUnhandledError as default };
