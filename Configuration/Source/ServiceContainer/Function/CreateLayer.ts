/**
 * # Common/Configuration/Source/ServiceContainer/Function/CreateLayer.ts: creates a `Layer<T>` Container row.
 *
 * @module Common/Configuration/ServiceContainer/Function/CreateLayer
 */

import { CreateServiceLayerRow } from "../Interface/Layer.js";

import type Layer from "../Interface/Layer.js";

import type ServiceFactory from "../Type/ServiceFactory.js";

import type ServiceToken from "../Type/ServiceToken.js";

/** Creates a `Layer<T>` Container row binding a token to a factory and dependencies. */
export default <T>(
	token: ServiceToken<T>,

	factory: ServiceFactory<T>,

	deps: ServiceToken<unknown>[] = [],
): Layer<T> => CreateServiceLayerRow({ deps, factory, token });
