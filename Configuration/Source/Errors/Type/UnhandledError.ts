/**
 * # Common/Configuration/Source/Errors/Type/UnhandledError.ts: tagged error carrying a message and optional cause.
 *
 * @module Common/Configuration/Errors/Type/UnhandledError
 */

import type Tagged from "./Tagged.js";

/** Tagged error carrying a message and optional cause. */
type Type = Tagged<"UnhandledError", { message: string }>;

export type { Type as default };
