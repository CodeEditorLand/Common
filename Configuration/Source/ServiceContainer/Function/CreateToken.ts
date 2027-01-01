/**
 * # Common/Configuration/Source/ServiceContainer/Function/CreateToken.ts: creates a process-global service token.
 *
 * @module Common/Configuration/ServiceContainer/Function/CreateToken
 */

import type ServiceToken from "../Type/ServiceToken.js";

/** Returns the process-global `Symbol.for("Land.Service.<name>")` token. */
export default <T>(name: string): ServiceToken<T> =>
	Symbol.for(`Land.Service.${name}`) as unknown as ServiceToken<T>;
