/**
 * # Common/Configuration/Source/EffectSmol/Function/Try.ts: runs a synchronous thunk and turns a throw into `UnhandledError`.
 *
 * @module Common/Configuration/EffectSmol/Function/Try
 */

import type Async from "../Type/Async.js";

import Fail from "./Fail.js";

import Succeed from "./Succeed.js";

/** Runs `fn` synchronously and wraps its value; a thrown error becomes `UnhandledError`. */
export default async <T>(fn: () => T): Async<T> => {

	try {
		return Succeed(fn());
	} catch (cause) {
		return Fail("UnhandledError", cause);
	}
};
