/**
 * # Common/Configuration/Source/ServiceContainer.ts: synchronous service-token registry and dependency-injection layer.
 *
 * @module Common/Configuration/ServiceContainer
 *
 * ## Contract
 *
 * - `CreateServiceToken<T>(name: string) -> ServiceToken<T>`: returns the process-global `Symbol.for("Land.Service.<name>")` token.
 * - `CreateServiceContainer() -> ServiceContainer`: registry with `register`, `registerAll`, `get`, `has`, `freeze`.
 * - `get<T>(token) -> T`: resolves synchronously, memoises the factory result, and passes the registry to the factory.
 * - `CreateMutableServiceContainer(base) -> ServiceContainer`: lazy per-token overrides; unoverridden tokens fall through to `base`.
 * - `CreateServiceLayer` / `CreateMockServiceLayer` return `ServiceLayer<T>` records; the registry does not consume them itself.
 * - Identical re-registration (same factory reference) MUST be idempotent; a different factory MUST throw (mechanism: `register`).
 * - Refuses an unregistered token, a resolution cycle, an unregistered declared dependency, a thenable factory result, and registration after `freeze()` (mechanism: `throw new Error` in `ServiceContainer/Function/Resolve`/`ServiceContainer/Function/CreateContainer`).
 * - `has` MUST NOT call the factory; `freeze()` MUST NOT stop resolution.
 *
 * ## Limits
 *
 * - This is the service-registry mechanism, not the Container/Carrier algebra row
 *   (Interface/Container.ts + Function/Container.ts); the name ServiceContainer
 *   keeps the dependency-injection mechanism distinct from the algebra Container.
 * - Does not support async factories, scopes, disposal, or dependency-order guarantees beyond declared `deps` checks.
 * - Does not validate declared dependencies at registration time; a missing dependency throws only on `get`.
 * - On the mutable registry, `register` always overwrites without conflict detection and clears the whole override cache, so dependents already resolved from the previous override are rebuilt on their next `get`; unoverridden tokens still fall through to the base registry's own cache.
 * - Does not make tokens private: `Symbol.for` shares one token per name across the process.
 */

export type { default as ServiceToken } from "./ServiceContainer/Type/ServiceToken.js";

export type { default as ServiceFactory } from "./ServiceContainer/Type/ServiceFactory.js";

export { default as CreateServiceToken } from "./ServiceContainer/Function/CreateToken.js";

export type { default as ServiceLayer } from "./ServiceContainer/Interface/Layer.js";

export { default as CreateServiceLayer } from "./ServiceContainer/Function/CreateLayer.js";

export { default as CreateMockServiceLayer } from "./ServiceContainer/Function/CreateMockLayer.js";

export type { default as ServiceContainer } from "./ServiceContainer/Interface/ServiceContainer.js";

export { default as CreateServiceContainer } from "./ServiceContainer/Function/CreateContainer.js";

export { default as CreateMutableServiceContainer } from "./ServiceContainer/Function/CreateMutableContainer.js";
