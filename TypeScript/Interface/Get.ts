/**
 * # Common/TypeScript/Interface/Get.ts: call-signature contract for object-to-Map conversion.
 *
 * @module Get
 *
 * ## Contract
 *
 * - `Get(Instance: { [key: string]: any }) -> Promise<Map<any, any>>`: default-exported call-signature interface.
 * - `MUST` be implemented by `TypeScript/Function/Get.ts` (mechanism: `satisfies Interface`).
 *
 * ## Limits
 *
 * - Declaration only: no runtime code; `TypeScript/Function/Get` owns the conversion.
 * - Does not state refusal rules or value types (`any` keys and values); arrays and primitives are not excluded by the type.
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
