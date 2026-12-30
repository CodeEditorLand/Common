/**
 * # Common/TypeScript/Interface/Put.ts: call-signature contract for Map-to-object conversion.
 *
 * @module Put
 *
 * ## Contract
 *
 * - `Put(Instance: unknown) -> Promise<unknown>`: default-exported call-signature interface.
 * - `MUST` be implemented by `TypeScript/Function/Put.ts` (mechanism: `satisfies Interface`).
 *
 * ## Limits
 *
 * - Declaration only: no runtime code; `TypeScript/Function/Put` owns the conversion.
 * - `unknown` erases the shape: the type neither requires a `Map` input nor promises a plain-object output.
 */
export default interface Interface {

	/**
	 * The function converts a nested Map object into a nested plain JavaScript object.
	 *
	 * @param Instance - The `Instance` parameter is of type `unknown`, which means it can be any
	 * type. It is used to represent an instance of a class or an object.
	 *
	 */
	(Instance: unknown): Promise<unknown>;
}
