/**
 * # Common/Configuration/Source/Errors/Function/NotFound.ts: builds a `NotFound` tagged error.
 *
 * @module Common/Configuration/Errors/Function/NotFound
 */

import MakeError from "./MakeError.js";

import type NotFoundError from "../Type/NotFoundError.js";

/** Returns a `NotFound` tagged error carrying `id` when known. */
export default (id?: string): NotFoundError => MakeError("NotFound", { id });
