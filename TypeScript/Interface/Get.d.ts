/**
 * # Common/TypeScript/Interface/Get.d.ts: emitted declaration for the Get call-signature interface.
 *
 * @module Get
 *
 * ## Contract
 *
 * - `Get(Instance: { [key: string]: any }) -> Promise<Map<any, any>>`: default-exported call-signature interface.
 *
 * ## Limits
 *
 * - Nothing at this level: declaration file; `Interface/Get.ts` owns the contract and `TypeScript/Function/Get` the implementation.
 * - Emitted output carrying `sourceMappingURL=Get.d.ts.map`; regenerating from `Get.ts` overwrites this header.
 */
export default interface Interface {

	/**
	 * The Get function recursively converts an object into a Map data structure.
	 *
	 * @param Instance - The `Instance` parameter is an object that contains key-value pairs. The keys can
	 * be any string, and the values can be of any type.
	 *
	 */
	(Instance: { [key: string]: any }): Promise<Map<any, any>>;
}

//# sourceMappingURL=Get.d.ts.map
