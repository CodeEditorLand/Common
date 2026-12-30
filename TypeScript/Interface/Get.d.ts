/**
 * # Common/TypeScript/Interface/Get.d.ts: emitted declaration for the Get call-signature interface.
 *
 * @module Get
 *
 * ## Contract
 *
 * - `Get(Instance: { [key: string]: any }) -> Promise<Map<any, any> | string>`: default-exported call-signature interface; a `string` input resolves to that string unchanged.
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
	(Instance: { [key: string]: any }): Promise<Map<any, any> | string>;
}

//# sourceMappingURL=Get.d.ts.map
