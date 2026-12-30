/**
 * # Common/Configuration/Source/EffectSmol/Function/From.ts: runs an async thunk and turns a throw into `UnhandledError`.
 *
 * @module Common/Configuration/EffectSmol/Function/From
 */

import type Async from "../Type/Async.js";

import Fail from "./Fail.js";

import Succeed from "./Succeed.js";

/** Runs `fn` and wraps its resolved value; a thrown error becomes `UnhandledError`. */
export default async <T>(fn: () => Promise<T>): Async<T> => {

	try {
		return Succeed(await fn());
	} catch (cause) {
		return Fail("UnhandledError", cause);
	}
};
