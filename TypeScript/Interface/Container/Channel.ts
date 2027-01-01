/**
 * # Common/TypeScript/Interface/Container/Channel: core transport model carried by Container.
 *
 * @module Interface/Container/Channel
 *
 * ## Contract
 *
 * - ChannelKind is the closed channel-kind family; Channel is the typed
 *   route/transport/delivery row carried in the Channel slot of Container.
 * - ChannelNotice = Container<ChannelSubject>;
 *   NoticeChannelRoute and NoticeChannelDelivery are the typed service-transport
 *   projections of one Channel (RouteOf/DeliveryOf).
 *
 * ## Limits
 *
 * - Type declarations and closed labels only; no second transport registry.
 */

import type { Container } from "./Container.js";
import type { Kind, NoFacets } from "./Kind.js";

/** Closed channel-kind family. */
export type ChannelKind =
	| "Channel"
	| "RequestResponse"
	| "Notification"
	| "Event"
	| "Stream"
	| "Command"
	| "WebviewMessage"
	| "ExternalProtocol"
	| "Local"
	| "WindIpc"
	| "MainThreadProtocol"
	| "ExtHostRpc"
	| "SkyEvent"
	| "Topic"
	| "Endpoint"
	| "Route"
	| "InProcess"
	| "Callback"
	| "Signal";

/** Closed ChannelKind labels in stable order. */
export const ChannelKind: {
	readonly Channel: "Channel";

	readonly RequestResponse: "RequestResponse";

	readonly Notification: "Notification";

	readonly Event: "Event";

	readonly Stream: "Stream";

	readonly Command: "Command";

	readonly WebviewMessage: "WebviewMessage";

	readonly ExternalProtocol: "ExternalProtocol";

	readonly Local: "Local";

	readonly WindIpc: "WindIpc";

	readonly MainThreadProtocol: "MainThreadProtocol";

	readonly ExtHostRpc: "ExtHostRpc";

	readonly SkyEvent: "SkyEvent";

	readonly Topic: "Topic";

	readonly Endpoint: "Endpoint";

	readonly Route: "Route";

	readonly InProcess: "InProcess";

	readonly Callback: "Callback";

	readonly Signal: "Signal";

	readonly All: readonly ChannelKind[];
} = {
	All: [
		"Channel",

		"RequestResponse",

		"Notification",

		"Event",

		"Stream",

		"Command",

		"WebviewMessage",

		"ExternalProtocol",

		"Local",

		"WindIpc",

		"MainThreadProtocol",

		"ExtHostRpc",

		"SkyEvent",

		"Topic",

		"Endpoint",

		"Route",

		"InProcess",

		"Callback",

		"Signal",
	],

	Callback: "Callback",

	Channel: "Channel",

	Command: "Command",

	Endpoint: "Endpoint",

	Event: "Event",

	ExtHostRpc: "ExtHostRpc",

	ExternalProtocol: "ExternalProtocol",

	InProcess: "InProcess",

	Local: "Local",

	MainThreadProtocol: "MainThreadProtocol",

	Notification: "Notification",

	RequestResponse: "RequestResponse",

	Route: "Route",

	Signal: "Signal",

	SkyEvent: "SkyEvent",

	Stream: "Stream",

	Topic: "Topic",

	WebviewMessage: "WebviewMessage",

	WindIpc: "WindIpc",
};

/** Typed channel row carried in Container.Channel. */
export interface Channel {
	readonly ChannelKind: ChannelKind;

	readonly ChannelID: string;

	readonly Route: string;

	readonly Table: string;

	readonly Dispatch: string;

	readonly Policy: string;

	readonly Filter: string;

	readonly Subscriber: string;

	readonly Direction: string;

	readonly Scope: string;

	readonly Correlation: string;

	readonly Sequence: number;

	readonly Retention: string;

	readonly Backpressure: string;

	readonly Ack: string;

	readonly Reply: string;

	readonly Wire: string;

	readonly Codec: string;

	readonly Event: string;

	readonly Message: string;

	readonly Priority: string;

	readonly Ordering: string;

	readonly Compression: string;

	readonly TransportHint: string;
}

/** Typed route service-transport projection of one Channel. */
export interface NoticeChannelRoute {
	readonly Route: string;

	readonly Table: string;

	readonly Dispatch: string;

	readonly Direction: string;

	readonly Scope: string;

	readonly Filter: string;

	readonly Subscriber: string;
}

/** Typed delivery service-transport projection of one Channel. */
export interface NoticeChannelDelivery {
	readonly Policy: string;

	readonly Retention: string;

	readonly Backpressure: string;

	readonly Ack: string;

	readonly Reply: string;

	readonly Correlation: string;

	readonly Sequence: number;

	readonly Wire: string;

	readonly Codec: string;

	readonly Event: string;

	readonly Message: string;
}

/** Kind of one Channel Container row. */
export interface ChannelSubject extends Kind {
	readonly Body: Channel;

	readonly Name: "Channel";

	readonly Facets: NoFacets;
}

/** Channel Notice alias: Notice<ChannelSubject> / Container<ChannelSubject>. */
export type ChannelNotice = Container<ChannelSubject>;
