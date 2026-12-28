/**
 * # Common/Configuration/Source/Container/Type/Entry.ts: one registered service entry.
 *
 * @module Common/Configuration/Container/Type/Entry
 */

import type ServiceFactory from "./ServiceFactory.js";

import type ServiceToken from "./ServiceToken.js";

/** One registered service. */
type Type = {

	readonly factory: ServiceFactory<unknown>;

	readonly deps: readonly ServiceToken<unknown>[];
};

export type { Type as default };
