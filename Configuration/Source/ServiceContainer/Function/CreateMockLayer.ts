/**
 * # Common/Configuration/Source/ServiceContainer/Function/CreateMockLayer.ts: creates a `Layer<T>` Container row returning a fixed mock.
 *
 * @module Common/Configuration/ServiceContainer/Function/CreateMockLayer
 */

import { CreateServiceLayerRow } from "../Interface/Layer.js";

import type Layer from "../Interface/Layer.js";

import type ServiceToken from "../Type/ServiceToken.js";

/** Creates a `Layer<T>` Container row whose factory always returns `mock` with no dependencies. */
export default <T>(
	token: ServiceToken<T>,

	mock: T,
): Layer<T> => CreateServiceLayerRow({ deps: [], factory: () => mock, token });
