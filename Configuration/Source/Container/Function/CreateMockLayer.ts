/**
 * # Common/Configuration/Source/Container/Function/CreateMockLayer.ts: creates a `Layer<T>` returning a fixed mock.
 *
 * @module Common/Configuration/Container/Function/CreateMockLayer
 */

import type Layer from "../Interface/Layer.js";

import type ServiceToken from "../Type/ServiceToken.js";

/** Creates a `Layer<T>` whose factory always returns `mock` with no dependencies. */
export default <T>(
	token: ServiceToken<T>,

	mock: T,
): Layer<T> => ({
	deps: [],
	factory: () => mock,
	token,
});
