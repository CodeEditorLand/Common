/**
 * # Common/Configuration/Source/Errors/Type/NotFoundError.ts: tagged error carrying the missing identifier.
 *
 * @module Common/Configuration/Errors/Type/NotFoundError
 */

import type Tagged from "./Tagged.js";

/** Tagged error carrying the missing identifier, when known. */
type Type = Tagged<"NotFound", { id?: string }>;

export type { Type as default };
