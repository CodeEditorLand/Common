/**
 * # Common/Configuration/Source/Container/Function/CreateLayer.ts: creates a `Layer<T>` record.
 *
 * @module Common/Configuration/Container/Function/CreateLayer
 */

import type Layer from "../Interface/Layer.js";

import type ServiceFactory from "../Type/ServiceFactory.js";

import type ServiceToken from "../Type/ServiceToken.js";

/** Creates a `Layer<T>` record binding a token to a factory and dependencies. */
export default <T>(
	token: ServiceToken<T>,

	factory: ServiceFactory<T>,

	deps: ServiceToken<unknown>[] = [],
): Layer<T> => ({ deps, factory, token });
