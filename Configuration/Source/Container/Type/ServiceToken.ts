/**
 * # Common/Configuration/Source/Container/Type/ServiceToken.ts: nominal service token type.
 *
 * @module Common/Configuration/Container/Type/ServiceToken
 */

/**
 * A nominal service token. `T` is carried as a phantom optional property so the
 * generic actually discriminates: without it, `ServiceToken<number>` and
 * `ServiceToken<string>` are structurally identical and TypeScript accepts
 * assigning one to the other, which silently defeats the point of a typed
 * token. The property is optional and never materialised, so runtime shape is
 * unchanged and existing `as unknown as ServiceToken<T>` casts still compile.
 */
type Type<T> = symbol & {

	readonly __kind: "token";

	readonly __type?: T;
};

export type { Type as default };
