/**
 * # Common/Configuration/Source/Container/Interface/Layer.ts: token, factory, and declared dependencies record.
 *
 * @module Common/Configuration/Container/Interface/Layer
 */

import type ServiceFactory from "../Type/ServiceFactory.js";

import type ServiceToken from "../Type/ServiceToken.js";

/** One token, factory, and declared dependencies; the container does not consume it itself. */
export default interface Interface<T> {

	readonly token: ServiceToken<T>;

	readonly factory: ServiceFactory<T>;

	readonly deps: readonly ServiceToken<unknown>[];
}
