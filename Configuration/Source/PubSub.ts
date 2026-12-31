/**
 * # Common/Configuration/Source/PubSub.ts: synchronous fan-out event bus.
 *
 * @module Common/Configuration/PubSub
 *
 * ## Contract
 *
 * - `createPubSub<T>() -> PubSub<T>`: exposes `publish(value)`, `subscribe(listener) -> unsubscribe`, and `subscriberCount`.
 * - `publish` MUST invoke every listener synchronously in insertion order (mechanism: `Set` iteration).
 * - `subscribe` MUST return an idempotent unsubscribe that removes only that listener.
 *
 * ## Limits
 *
 * - Does not buffer, replay, or deliver to late subscribers; no back-pressure and no async delivery.
 * - Does not isolate listener failures: a throwing listener stops delivery to the remaining listeners.
 * - Does not guard against listeners subscribing or unsubscribing during `publish`.
 *
 * ## Classification (Container/Carrier/Ontology)
 *
 * - Mechanism: synchronous fan-out bus (EventBus/Publisher/Subscriber operational primitive around Containers); state is one closure-owned listener `Set`, never persisted, so it allocates no Container row.
 * - `createPubSub` in `PubSub/Function/CreatePubSub.ts` is the one owner; `PubSub/Interface/PubSub.ts` is its structural interface.
 */

export type { default as PubSub } from "./PubSub/Interface/PubSub.js";

export { default as createPubSub } from "./PubSub/Function/CreatePubSub.js";
