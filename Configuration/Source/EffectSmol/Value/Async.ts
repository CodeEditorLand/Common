/**
 * # Common/Configuration/Source/EffectSmol/Value/Async.ts: the `Async` namespace object.
 *
 * @module Common/Configuration/EffectSmol/Value/Async
 */

import Abortable from "../Function/Abortable.js";

import Catch from "../Function/Catch.js";

import Fail from "../Function/Fail.js";

import FlatMap from "../Function/FlatMap.js";

import From from "../Function/From.js";

import Map from "../Function/Map.js";

import Sleep from "../Function/Sleep.js";

import Succeed from "../Function/Succeed.js";

import Timeout from "../Function/Timeout.js";

import Try from "../Function/Try.js";

import Void from "./Void.js";

/** Result-shaped async helpers: constructors, transforms, timeout, cancellation, and sleep. */
export default {

	abortable: Abortable,

	catch: Catch,

	fail: Fail,

	flatMap: FlatMap,

	from: From,

	map: Map,

	sleep: Sleep,

	succeed: Succeed,

	timeout: Timeout,

	try: Try,

	void: Void,
} as const;
