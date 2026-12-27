/**
 * # Common/Configuration/Source/Container.ts: synchronous service-token container and DI layer.
 *
 * @module Common/Configuration/Container
 *
 * ## Contract
 *
 * - `createToken<T>(name: string) -> ServiceToken<T>`: returns the process-global `Symbol.for("Land.Service.<name>")` token.
 * - `createContainer() -> ServiceContainer`: registry with `register`, `registerAll`, `get`, `has`, `freeze`.
 * - `get<T>(token) -> T`: resolves synchronously, memoises the factory result, and passes the container to the factory.
 * - `createMutableContainer(base) -> ServiceContainer`: lazy per-token overrides; unoverridden tokens fall through to `base`.
 * - `createLayer` / `createMockLayer` return `Layer<T>` records; the container does not consume them itself.
 * - Identical re-registration (same factory reference) MUST be idempotent; a different factory MUST throw (mechanism: `register`).
 * - Refuses an unregistered token, a resolution cycle, an unregistered declared dependency, a thenable factory result, and registration after `freeze()` (mechanism: `throw new Error` in `Container/Function/Resolve`/`Container/Function/CreateContainer`).
 * - `has` MUST NOT call the factory; `freeze()` MUST NOT stop resolution.
 *
 * ## Limits
 *
 * - Does not support async factories, scopes, disposal, or dependency-order guarantees beyond declared `deps` checks.
 * - Does not validate declared dependencies at registration time; a missing dependency throws only on `get`.
 * - On the mutable container, `register` always overwrites without conflict detection and clears the whole override cache, so dependents already resolved from the previous override are rebuilt on their next `get`; unoverridden tokens still fall through to the base container's own cache.
 * - Does not make tokens private: `Symbol.for` shares one token per name across the process.
 */

export type { default as ServiceToken } from "./Container/Type/ServiceToken.js";

export type { default as ServiceFactory } from "./Container/Type/ServiceFactory.js";

export { default as createToken } from "./Container/Function/CreateToken.js";

export type { default as Layer } from "./Container/Interface/Layer.js";

export { default as createLayer } from "./Container/Function/CreateLayer.js";

export { default as createMockLayer } from "./Container/Function/CreateMockLayer.js";

export type { default as ServiceContainer } from "./Container/Interface/ServiceContainer.js";

export { default as createContainer } from "./Container/Function/CreateContainer.js";

export { default as createMutableContainer } from "./Container/Function/CreateMutableContainer.js";
