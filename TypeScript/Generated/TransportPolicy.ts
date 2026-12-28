/**
 * # TransportPolicy: generated transport envelope, framing, correlation, cancellation, error, backpressure and coalescing policy
 *
 * Projected from `Common::Transport::Policy` and `Common::IPC::Channel` by Common's build script.
 * Consume through `@codeeditorland/common/Generated/TransportPolicy.js`. Do not edit by hand.
 *
 * ## Contract
 *
 * - `CARRIER_POLICIES` holds one row per carrier; `ResolveCarrier` returns its row.
 * - `ENVELOPE_FIELDS` holds one row per carrier field role; `ResolveField` returns it.
 * - `COALESCING_POLICIES` holds the coalescable renderer channels; `ResolveCoalescing` returns a row.
 * - `CHANNEL_POLICIES` holds one row per Common IPC channel wire; `ResolveChannel` returns it.
 * - The limit constants are the single authored frame, queue, budget and timeout numbers.
 *
 * ## Limits
 *
 * - Declares policy only; carrier adapters own their I/O loops.
 */

export const Schema = "Land.TransportPolicy/1";

export const Version = "1.0.0";

export const Carrier = {
	gRPC: "gRPC",

	WebSocket: "WebSocket",

	MessagePort: "MessagePort",

	TauriIPC: "TauriIPC",

	Stdio: "stdio",

	IPC: "IPC",

} as const;

export type Carrier = (typeof Carrier)[keyof typeof Carrier];

export const Framing = {
	GRPCLengthPrefixed: "gRPCLengthPrefixed",

	LengthPrefixed: "lengthPrefixed",

	StructuredMessage: "structuredMessage",

} as const;

export type Framing = (typeof Framing)[keyof typeof Framing];

export const EnvelopeKind = {
	Vine: "vine",

	JSONRPC: "JSONRPC",

	Tauri: "tauri",

	JSONMessage: "JSONMessage",

	OpaqueBytes: "opaqueBytes",

} as const;

export type EnvelopeKind = (typeof EnvelopeKind)[keyof typeof EnvelopeKind];

export const Correlation = {
	RequestIdentifier: "requestIdentifier",

	CorrelationID: "correlationID",

	NumericID: "numericID",

	MessageID: "messageID",

	None: "none",

} as const;

export type Correlation = (typeof Correlation)[keyof typeof Correlation];

export const Cancellation = {
	GRPCCancel: "gRPCCancel",

	TauriCancelEnvelope: "tauriCancelEnvelope",

	None: "none",

} as const;

export type Cancellation = (typeof Cancellation)[keyof typeof Cancellation];

export const ErrorShape = {
	RPCError: "rpcError",

	JSONError: "JSONError",

	StructuredError: "structuredError",

	OpaqueBytes: "opaqueBytes",

} as const;

export type ErrorShape = (typeof ErrorShape)[keyof typeof ErrorShape];

export const Backpressure = {
	Bounded: "bounded",

	DropOldest: "dropOldest",

	None: "none",

} as const;

export type Backpressure = (typeof Backpressure)[keyof typeof Backpressure];

export const Coalescing = {
	MergeByKey: "mergeByKey",

	Bounded: "bounded",

	None: "none",

} as const;

export type Coalescing = (typeof Coalescing)[keyof typeof Coalescing];

export const FieldRole = {
	Correlation: "correlation",

	CancelCorrelation: "cancelCorrelation",

	Method: "method",

	Parameters: "parameters",

	Result: "result",

	Error: "error",

	Origin: "origin",

	Kind: "kind",

	Type: "type",

	Reason: "reason",

	Channel: "channel",

	MessageType: "messageType",

	MessageID: "messageID",

	Timestamp: "timestamp",

	Payload: "payload",

	Metadata: "metadata",

	RequestIdentifier: "requestIdentifier",

	ChannelID: "channelID",

	Request: "request",

	Response: "response",

	Notification: "notification",

	Cancel: "cancel",

	Code: "code",

	Message: "message",

	Data: "data",

	Parameter: "parameter",

	RequestIdentifierToCancel: "requestIdentifierToCancel",

} as const;

export type FieldRole = (typeof FieldRole)[keyof typeof FieldRole];

export interface CarrierPolicy {
	readonly Carrier: Carrier;

	readonly Framing: Framing;

	readonly Envelope: EnvelopeKind;

	readonly Correlation: Correlation;

	readonly Cancellation: Cancellation;

	readonly ErrorShape: ErrorShape;

	readonly Backpressure: Backpressure;

	readonly Capacity: number;

	readonly Coalescing: Coalescing;
}

export const CARRIER_POLICIES: readonly CarrierPolicy[] = [
	{ Carrier: Carrier.gRPC, Framing: Framing.GRPCLengthPrefixed, Envelope: EnvelopeKind.Vine, Correlation: Correlation.RequestIdentifier, Cancellation: Cancellation.GRPCCancel, ErrorShape: ErrorShape.RPCError, Backpressure: Backpressure.Bounded, Capacity: 1024, Coalescing: Coalescing.Bounded },
	{ Carrier: Carrier.WebSocket, Framing: Framing.StructuredMessage, Envelope: EnvelopeKind.JSONRPC, Correlation: Correlation.NumericID, Cancellation: Cancellation.None, ErrorShape: ErrorShape.JSONError, Backpressure: Backpressure.None, Capacity: 0, Coalescing: Coalescing.None },
	{ Carrier: Carrier.MessagePort, Framing: Framing.StructuredMessage, Envelope: EnvelopeKind.OpaqueBytes, Correlation: Correlation.None, Cancellation: Cancellation.None, ErrorShape: ErrorShape.OpaqueBytes, Backpressure: Backpressure.None, Capacity: 0, Coalescing: Coalescing.None },
	{ Carrier: Carrier.TauriIPC, Framing: Framing.StructuredMessage, Envelope: EnvelopeKind.Tauri, Correlation: Correlation.CorrelationID, Cancellation: Cancellation.TauriCancelEnvelope, ErrorShape: ErrorShape.StructuredError, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Carrier: Carrier.Stdio, Framing: Framing.LengthPrefixed, Envelope: EnvelopeKind.OpaqueBytes, Correlation: Correlation.None, Cancellation: Cancellation.None, ErrorShape: ErrorShape.OpaqueBytes, Backpressure: Backpressure.None, Capacity: 0, Coalescing: Coalescing.None },
	{ Carrier: Carrier.IPC, Framing: Framing.LengthPrefixed, Envelope: EnvelopeKind.JSONMessage, Correlation: Correlation.MessageID, Cancellation: Cancellation.None, ErrorShape: ErrorShape.StructuredError, Backpressure: Backpressure.None, Capacity: 0, Coalescing: Coalescing.None },
];

export const ResolveCarrier = (Value: Carrier): CarrierPolicy => CARRIER_POLICIES.find((Row) => Row.Carrier === Value) ?? CARRIER_POLICIES[0]!;

export interface EnvelopeField {
	readonly Carrier: Carrier;

	readonly Role: FieldRole;

	readonly Field: string;

	readonly Type: string;

	readonly Optional: boolean;
}

export const ENVELOPE_FIELDS: readonly EnvelopeField[] = [
	{ Carrier: Carrier.gRPC, Role: FieldRole.Request, Field: "request", Type: "bytes", Optional: true },
	{ Carrier: Carrier.gRPC, Role: FieldRole.Response, Field: "response", Type: "bytes", Optional: true },
	{ Carrier: Carrier.gRPC, Role: FieldRole.Notification, Field: "notification", Type: "bytes", Optional: true },
	{ Carrier: Carrier.gRPC, Role: FieldRole.Cancel, Field: "cancel", Type: "bytes", Optional: true },
	{ Carrier: Carrier.gRPC, Role: FieldRole.ChannelID, Field: "channel_id", Type: "number", Optional: true },
	{ Carrier: Carrier.gRPC, Role: FieldRole.RequestIdentifier, Field: "request_identifier", Type: "number", Optional: false },
	{ Carrier: Carrier.gRPC, Role: FieldRole.Method, Field: "method", Type: "string", Optional: false },
	{ Carrier: Carrier.gRPC, Role: FieldRole.Parameter, Field: "parameter", Type: "bytes", Optional: false },
	{ Carrier: Carrier.gRPC, Role: FieldRole.Result, Field: "result", Type: "bytes", Optional: false },
	{ Carrier: Carrier.gRPC, Role: FieldRole.Error, Field: "error", Type: "message", Optional: true },
	{ Carrier: Carrier.gRPC, Role: FieldRole.Code, Field: "code", Type: "number", Optional: false },
	{ Carrier: Carrier.gRPC, Role: FieldRole.Message, Field: "message", Type: "string", Optional: false },
	{ Carrier: Carrier.gRPC, Role: FieldRole.Data, Field: "data", Type: "bytes", Optional: false },
	{ Carrier: Carrier.gRPC, Role: FieldRole.RequestIdentifierToCancel, Field: "request_identifier_to_cancel", Type: "number", Optional: false },
	{ Carrier: Carrier.WebSocket, Role: FieldRole.Correlation, Field: "id", Type: "number", Optional: false },
	{ Carrier: Carrier.WebSocket, Role: FieldRole.Method, Field: "method", Type: "string", Optional: false },
	{ Carrier: Carrier.WebSocket, Role: FieldRole.Parameters, Field: "params", Type: "array", Optional: false },
	{ Carrier: Carrier.WebSocket, Role: FieldRole.Result, Field: "result", Type: "any", Optional: true },
	{ Carrier: Carrier.WebSocket, Role: FieldRole.Error, Field: "error", Type: "string", Optional: true },
	{ Carrier: Carrier.TauriIPC, Role: FieldRole.Correlation, Field: "correlationID", Type: "string", Optional: false },
	{ Carrier: Carrier.TauriIPC, Role: FieldRole.Method, Field: "method", Type: "string", Optional: false },
	{ Carrier: Carrier.TauriIPC, Role: FieldRole.Parameters, Field: "params", Type: "array", Optional: false },
	{ Carrier: Carrier.TauriIPC, Role: FieldRole.Origin, Field: "Origin", Type: "string", Optional: true },
	{ Carrier: Carrier.TauriIPC, Role: FieldRole.Channel, Field: "channel", Type: "string", Optional: false },
	{ Carrier: Carrier.TauriIPC, Role: FieldRole.Kind, Field: "Kind", Type: "string", Optional: false },
	{ Carrier: Carrier.TauriIPC, Role: FieldRole.Type, Field: "Type", Type: "string", Optional: false },
	{ Carrier: Carrier.TauriIPC, Role: FieldRole.CancelCorrelation, Field: "CorrelationID", Type: "string", Optional: false },
	{ Carrier: Carrier.TauriIPC, Role: FieldRole.Reason, Field: "Reason", Type: "string", Optional: false },
	{ Carrier: Carrier.IPC, Role: FieldRole.MessageType, Field: "message_type", Type: "string", Optional: false },
	{ Carrier: Carrier.IPC, Role: FieldRole.MessageID, Field: "message_id", Type: "string", Optional: false },
	{ Carrier: Carrier.IPC, Role: FieldRole.Timestamp, Field: "timestamp", Type: "number", Optional: false },
	{ Carrier: Carrier.IPC, Role: FieldRole.Payload, Field: "payload", Type: "bytes", Optional: false },
	{ Carrier: Carrier.IPC, Role: FieldRole.Metadata, Field: "metadata", Type: "object", Optional: true },
];

export const ResolveField = (CarrierValue: Carrier, RoleValue: FieldRole): EnvelopeField | undefined => ENVELOPE_FIELDS.find((Row) => Row.Carrier === CarrierValue && Row.Role === RoleValue);

export interface CoalescingPolicy {
	readonly Channel: string;

	readonly Mode: Coalescing;

	readonly Capacity: number;

	readonly WindowMilliseconds: number;

	readonly MaxItems: number;

	readonly MaxBytes: number;
}

export const COALESCING_POLICIES: readonly CoalescingPolicy[] = [
	{ Channel: "sky://decorations/changed", Mode: Coalescing.MergeByKey, Capacity: 4096, WindowMilliseconds: 8, MaxItems: 4096, MaxBytes: 8388608 },
	{ Channel: "sky://diagnostics/changed", Mode: Coalescing.MergeByKey, Capacity: 4096, WindowMilliseconds: 8, MaxItems: 4096, MaxBytes: 8388608 },
];

export const ResolveCoalescing = (Channel: string): CoalescingPolicy | undefined => COALESCING_POLICIES.find((Row) => Row.Channel === Channel);

export interface ChannelPolicy {
	readonly Wire: string;

	readonly Carrier: Carrier;

	readonly Backpressure: Backpressure;

	readonly Capacity: number;

	readonly Coalescing: Coalescing;
}

export const CHANNEL_POLICIES: readonly ChannelPolicy[] = [
	{ Wire: "cocoon:extensionActivated", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "cocoon:extensionHostMessage", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "cocoon:extensionHostReply", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "cocoon:notify", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "cocoon:request", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "commands:execute", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "commands:getAll", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "configuration:get", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "configuration:inspect", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "configuration:lookup", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "configuration:update", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "decorations:clear", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "decorations:get", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "decorations:getMany", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "decorations:set", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "diagnostic:log", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "encryption:decrypt", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "encryption:encrypt", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "environment:get", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensionhostdebugservice:attachSession", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensionhostdebugservice:close", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensionhostdebugservice:reload", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensionhostdebugservice:terminateSession", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensionLock:acquire", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensionLock:release", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "download:download", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:activate", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:download", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:get", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:getAll", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:getExtensions", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:getExtensionsControlManifest", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:getInstalled", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:getCoreTranslation", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:getRecommendations", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:getUninstalled", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:getManifest", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:install", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:search", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:isActive", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:query", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:reinstall", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:resetPinnedStateForAllUserExtensions", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:scanSystemExtensions", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:scanUserExtensions", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:uninstall", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:updateMetadata", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:zip", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extension:zIP", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:cloneFile", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:close", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:copy", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:delete", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:exists", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:mkdir", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:move", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:open", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:read", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:readBinary", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:readdir", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:readFile", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:realpath", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:rename", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:stat", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:unwatch", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:watch", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:write", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:writeBinary", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:writeFile", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "fileManagedSettings:getManagedSettings", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "fileManagedSettings:getRawManagedSettings", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "git:cancel", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "git:checkout", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "git:clone", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "git:exec", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "git:fetch", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "git:isAvailable", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "git:pull", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "git:push", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "git:revListCount", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "git:revParse", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "history:canGoBack", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "history:canGoForward", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "history:clear", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "history:getStack", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "history:goBack", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "history:goForward", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "history:push", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "keybinding:add", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "keybinding:evaluateWhen", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "keybinding:getAll", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "keybinding:lookup", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "keybinding:remove", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "keybinding:resolve", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "label:getBase", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "label:getUri", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "label:getWorkspace", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "lifecycle:advancePhase", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "lifecycle:getPhase", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "lifecycle:requestShutdown", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "lifecycle:setPhase", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "lifecycle:whenPhase", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "log:createLogger", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "log:registerLogger", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "logger:createLogger", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "logger:critical", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "logger:debug", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "logger:deregisterLogger", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "logger:error", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "logger:flush", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "logger:getLevel", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "logger:getRegisteredLoggers", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "logger:info", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "logger:log", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "logger:registerLogger", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "logger:setLevel", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "logger:setVisibility", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "logger:trace", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "logger:warn", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "menubar:updateMenubar", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "model:close", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "model:get", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "model:getAll", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "model:open", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "model:revert", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "model:setEncoding", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "model:setReadonly", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "model:updateContent", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "native:openExternal", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "native:showItemInFolder", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:closeWindow", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:getEnvironmentPaths", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:getWebSocketConfig", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeManagedSettings:getManagedSettings", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeManagedSettings:updatePolicyDefinitions", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "notification:endProgress", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "notification:show", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "notification:showProgress", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "notification:updateProgress", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "output:append", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "output:appendLine", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "output:clear", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "output:create", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "output:dispose", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "output:replace", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "output:show", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "process:getMemoryInfo", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "process:destroyTunnel", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "process:setAddress", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "process:setTunnelInUse", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "progress:begin", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "progress:end", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "progress:report", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "search:findFiles", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "search:findInFiles", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "search:cancel", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "search:clearCache", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "storage:close", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "storage:delete", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "storage:get", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "storage:getItems", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "storage:isUsed", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "storage:keys", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "storage:optimize", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "storage:set", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "storage:getValue", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "storage:updateItems", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "storage:onDidChangeItems", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "storage:logStorage", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "quickInput:showInputBox", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "quickInput:showQuickPick", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "textFile:read", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "textFile:write", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "textFile:save", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workingCopy:getAllDirty", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workingCopy:getDirtyCount", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workingCopy:isDirty", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workingCopy:setDirty", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "terminal:create", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "terminal:dispose", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "terminal:hide", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "terminal:sendText", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "terminal:show", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:setActive", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:setCwd", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:setInteracted", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:setShellIntegrationActive", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:shellExecutionEnd", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:shellExecutionStart", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "themes:getActive", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "themes:getColorTheme", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "themes:list", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "themes:set", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "update:applyUpdate", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "update:checkForUpdates", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "update:downloadUpdate", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "update:_getInitialState", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "update:isLatestVersion", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "update:quitAndInstall", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "url:registerExternalUriOpener", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workbench:getConfiguration", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:addFolder", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:addRecentlyOpened", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:clearRecentlyOpened", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:createUntitledWorkspace", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:deleteUntitledWorkspace", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:enterWorkspace", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:getDirtyWorkspaces", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:getFolders", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:getName", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:getRecentlyOpened", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:getWorkspaceIdentifier", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:removeFolder", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:removeRecentlyOpened", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:onDidChangeWorkspaceFolders", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:onDidChangeWorkspaceName", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:getWorkspace", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:getWorkspaceFolders", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:addWorkSpaceFolders", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:removeWorkSpaceFolders", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspace:find", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspace:findFiles", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "languages:getAll", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "languages:getLanguages", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "languages:getEncodedLanguageId", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideInlineCompletions", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "tree:getChildren", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "tree:reveal", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "tree:selectionChanged", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "tree:collapseElement", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "tree:expandElement", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "tree:visibilityChanged", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "tree:checkboxChanged", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "tree:hasResolve", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "scm:createSourceControl", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "scm:getSourceControls", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "scm:setActiveProvider", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "debug:startDebugging", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "debug:stopDebugging", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "debug:getSessions", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "debug:getBreakpoints", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "debug:addBreakpoints", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "debug:asDebugSourceUri", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "debug:removeBreakpoints", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "tasks:executeTask", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "tasks:getTasks", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "tasks:getTaskExecution", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "auth:getSessions", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "auth:createSession", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "auth:removeSession", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "auth:validateToken", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "mountain_get_status", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "UserInterface.ShowOpenDialog", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "UserInterface.ShowSaveDialog", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "dialog:showOpenDialog", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "dialog:showSaveDialog", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeDialog:parseDialogFilters", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeDialog:showOpenDialog", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "browserView:closeDevTools", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "browserView:getBrowserViews", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "browserView:openDevTools", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "browserView:updateConfiguration", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "browserView:updateWindowConfiguration", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "browserView:updateKeybindings", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "browserView:updateTheme", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "meteredConnection:SetIsBrowserConnectionMetered", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "commands:executeCommand", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "commands:getCommands", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "commands:onDidExecuteCommand", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "commands:onDidRegisterCommand", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "commands:registerCommand", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "commands:unregisterCommand", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "configuration:getValue", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "configuration:onDidChange", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "configuration:updateValue", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "diagnostic:bootMarksResponse", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "diagnostic:getBootMarks", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "editor:revealRange", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "env:asExternalUri", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "env:resolveExternalUri", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "file:renameFileAtomic", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:cancelRequest", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:getLanguages", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:prepareCallHierarchy", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:prepareDocumentPaste", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:prepareRename", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:prepareTypeHierarchy", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideCallHierarchyIncomingCalls", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideCallHierarchyOutgoingCalls", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideCodeActions", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideCodeLenses", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideColorPresentations", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideCompletions", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideDeclaration", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideDefinition", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideDocumentColors", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideDocumentFormattingEdits", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideDocumentHighlights", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideDocumentLinks", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideDocumentOnDropEdits", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideDocumentRangeFormattingEdits", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideDocumentRangeSemanticTokens", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideDocumentRangesFormattingEdits", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideDocumentSymbols", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideEvaluatableExpression", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideFoldingRanges", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideHover", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideImplementation", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideInlayHints", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideInlineValues", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideLinkedEditingRanges", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideMultiDocumentHighlights", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideNewSymbolNames", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideOnTypeFormattingEdits", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:providePasteEdits", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideReferences", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideRenameEdits", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideSelectionRanges", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideSemanticTokens", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideSignatureHelp", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideStructuralDiff", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideTypeDefinition", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideTypeHierarchySubtypes", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideTypeHierarchySupertypes", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:provideWorkspaceSymbols", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:freeInlineCompletionsList", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:handleInlineCompletionDidShow", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:handleInlineCompletionEndOfLifetime", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:handleInlineCompletionPartialAccept", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:handleInlineCompletionRejection", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:handleInlineCompletionSetCurrentModelId", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:handleInlineCompletionSetProviderOption", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:releaseCallHierarchy", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:releaseCodeActions", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:releaseCodeLenses", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:releaseCompletionItems", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:releaseDocumentLinks", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:releaseDocumentOnDropEdits", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:releaseDocumentSemanticTokens", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:releaseHover", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:releaseInlayHints", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:releasePasteEdits", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:releaseSignatureHelp", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:releaseTypeHierarchy", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:releaseWorkspaceSymbols", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:resolveCodeAction", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:resolveCodeLens", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:resolveCompletionItem", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:resolveDocumentLink", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:resolveDropEdit", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:resolveInlayHint", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:resolvePasteEdit", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "language:resolveWorkspaceSymbol", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "logger:setLogLevel", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "process:getArch", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "process:getCpuInfo", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "process:getExecPath", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "process:getPid", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "process:getPlatform", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "update:_applySpecificUpdate", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "update:setEarlyStagingDefault", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "update:setInternalOrg", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "window:getActiveWindowCount", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "window:getZoom", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "window:revealRange", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "window:setTitle", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "window:setZoom", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspace:openTextDocument", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "keyboardLayout:getKeyboardLayoutData", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "externalTerminal:getDefaultTerminalForPlatforms", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "sign:sign", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "sign:createNewMessage", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "sign:validate", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "userDataProfiles:getProfiles", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "watcher:setVerboseLogging", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "urlHandler:registerHandler", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "urlHandler:open", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "urlHandler:create", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "mcpManagement:getInstalled", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "mcpManagement:install", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "mcpManagement:uninstall", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "mcpManagement:getGalleryServers", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "mcpManagement:getLatest", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "mcpWorkbenchManagement:getInstalled", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "mcpWorkbenchManagement:getLocalServers", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "mcpWorkbenchManagement:install", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "mcpWorkbenchManagement:uninstall", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "mcpGalleryManifest:getMcpGalleryManifest", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "mcpGalleryManifest:setMcpGalleryManifest", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "NativeMcpDiscoveryHelper:load", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "webview:setIgnoreMenuShortcuts", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "webview:setContextMenuVisible", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "webview:hideReference", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "webview:showReference", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "profileStorageListener:onDidChange", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "checksum:checksum", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "telemetryAppender:log", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "telemetryAppender:flush", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "customEndpointTelemetry:publicLog", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "customEndpointTelemetry:publicLogError", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "test:getResults", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "test:addResult", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "test:clearResults", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "browserViewGroup:getBrowserViews", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensionGalleryManifest:setExtensionGalleryManifest", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "v8InspectProfiling:startProfiling", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "v8InspectProfiling:stopProfiling", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "diagnostics:getSystemInfo", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "diagnostics:getPerformanceInfo", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "diagnostics:getDiagnostics", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "diagnostics:getWorkspaceFileExtensions", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "diagnostics:reportWorkspaceStats", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "languagePacks:getAvailableLanguages", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "languagePacks:getInstalledLanguages", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "languagePacks:getBuiltInExtensionTranslationsUri", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensionTipsService:getImportantExecutableBasedTips", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensionTipsService:getOtherExecutableBasedTips", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensionTipsService:getAllWorkSpacesTips", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensionTipsService:getConfigBasedTips", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensionTipsService:getImportantExecutableBasedTipsForExecutable", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "languageDetection:detectLanguage", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "languageDetection:provideLanguageDetectionHints", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "userDataSyncUtil:resolveDefaultIgnoredSettings", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "userDataSyncUtil:resolveUserKeybindings", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "userDataSyncUtil:resolveFormattingOptions", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "sharedWebContentExtractor:readImage", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "userDataSync:_getInitialData", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "userDataSyncAccount:getAccount", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "userDataSyncStoreManagement:_getInitialData", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "userDataAutoSync:triggerSync", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "userDataSyncMachines:getMachines", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "IUserDataSyncResourceProviderService:getRemoteSyncedProfiles", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "utilityProcessWorker:createWorker", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "utilityProcessWorker:disposeWorker", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "process:createTunnel", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "process:startTunnel", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "remoteTunnel:getTunnelStatus", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "remoteTunnel:getMode", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "playwright:__initialize", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "playwright:screenshot", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "policy:serialize", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "policy:registerPolicyChange", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "MountainIPCInvoke", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:setDisabled", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensions:setEnabled", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "search:fileSearch", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "search:onDidChangeResult", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "search:searchFile", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "search:searchText", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "search:textSearch", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "workspaces:getWorkSpaceName", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensionHostStarter:createExtensionHost", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensionHostStarter:getExitInfo", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensionHostStarter:kill", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensionHostStarter:start", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "extensionHostStarter:waitForExit", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:acceptDetachInstanceReply", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:acknowledgeDataEvent", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:attachToProcess", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:clearBuffer", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:createProcess", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:detachFromProcess", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:dispose", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:freePortKillProcess", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:getBackendOS", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:getCwd", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:getDefaultSystemShell", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:getEnvironment", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:getInitialCwd", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:getLatency", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:getPerformanceMarks", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:getProfiles", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:getRevivedPtyNewId", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:getTerminalLayoutInfo", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:getWslPath", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:input", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:installAutoReply", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:listProcesses", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:orphanQuestionReply", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:processBinary", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:reduceConnectionGraceTime", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:refreshProperty", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:requestDetachInstance", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:resize", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:reviveTerminalProcesses", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:sendSignal", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:serializeTerminalState", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:setNextCommandId", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:setParentWindow", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:setTerminalLayoutInfo", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:setUnicodeVersion", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:shutdown", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:shutdownAll", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:spawn", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:start", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:uninstallAllAutoReplies", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:updateIcon", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:updateProperty", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:updateTitle", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "localPty:write", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:exit", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:findFreePort", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:focusWindow", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:getActiveWindowId", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:getCurrentThermalState", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:getCursorScreenPoint", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:getOSColorScheme", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:getOSProperties", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:getOSStatistics", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:getOSVirtualMachineHint", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:getProcessId", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:getSystemIdleState", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:getSystemIdleTime", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:getWindowCount", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:getWindows", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:hasClipboard", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:hasWSLFeatureInstalled", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:installShellCommand", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:isAdmin", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:isFullScreen", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:isMaximized", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:isOnBatteryPower", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:isPortFree", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:isPowerSaveBlockerStarted", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:isRunningUnderARM64Translation", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:isWindowAlwaysOnTop", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:killProcess", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:loadCertificates", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:lookupAuthorization", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:lookupKerberosAuthorization", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:maximizeWindow", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:mergeAllWindowTabs", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:minimizeWindow", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:moveItemToTrash", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:moveWindowTabToNewWindow", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:moveWindowTop", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:newWindowTab", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:notifyReady", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:onDidChangeMaximizeState", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:openAgentsWindow", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:openAuxiliaryWindow", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:openDevTools", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:openDevToolsWindow", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:openExternal", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:pickFileAndOpen", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:pickFileFolderAndOpen", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:pickFolderAndOpen", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:pickWorkspaceAndOpen", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:positionWindow", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:quit", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:readClipboardBuffer", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:readClipboardFindText", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:readClipboardText", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:readImage", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:relaunch", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:reload", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:resolveProxy", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:saveWindowSplash", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:setBackgroundThrottling", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:setDocumentEdited", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:setMinimumSize", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:setRepresentedFilename", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:setTitle", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:setWindowAlwaysOnTop", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:showItemInFolder", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:showMessageBox", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:showNextWindowTab", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:showOpenDialog", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:showPreviousWindowTab", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:showSaveDialog", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:startPowerSaveBlocker", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:stopPowerSaveBlocker", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:toggleDevTools", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:toggleFullScreen", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:toggleWindowAlwaysOnTop", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:toggleWindowTabsBar", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:triggerPaste", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:uninstallShellCommand", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:unmaximizeWindow", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:updateTouchBar", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:updateWindowAccentColor", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:updateWindowControls", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:writeClipboardBuffer", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:writeClipboardFindText", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "nativeHost:writeClipboardText", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "terminal:layoutInfo", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "text:open", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
	{ Wire: "url:openExternal", Carrier: Carrier.TauriIPC, Backpressure: Backpressure.DropOldest, Capacity: 1024, Coalescing: Coalescing.None },
];

export const ResolveChannel = (Wire: string): ChannelPolicy | undefined => CHANNEL_POLICIES.find((Row) => Row.Wire === Wire);

export const GRPC_FRAME_HEADER_BYTES = 5;

export const GRPC_FRAME_LENGTH_OFFSET = 1;

export const GRPC_FRAME_LENGTH_BYTES = 4;

export const GRPC_FRAME_FLAG_MESSAGE = 0;

export const GRPC_FRAME_FLAG_TRAILERS = 0x80;

export const GRPC_FRAME_FLAG_END_STREAM = 2;

export const LENGTH_PREFIX_HEADER_BYTES = 4;

export const GRPC_SINK_CAPACITY = 1024;

export const GRPC_MAX_CONNECTIONS = 100;

export const GRPC_MAX_PENDING_REQUESTS = 4096;

export const GRPC_MAX_REVERSE_TASKS = 64;

export const GRPC_MAX_MESSAGE_BYTES = 4 * 1024 * 1024;

export const GRPC_DEFAULT_REQUEST_TIMEOUT_MILLISECONDS = 5_000;

export const GRPC_CONNECT_BUDGET_MILLISECONDS = 30_000;

export const GRPC_CONNECTION_TIMEOUT_MILLISECONDS = 30_000;

export const GRPC_CANCEL_BUDGET_MILLISECONDS = 1_000;

export const GRPC_NOTIFY_BUDGET_MILLISECONDS = 5_000;

export const GRPC_NOTIFICATION_QUEUE_CAPACITY = 1024;

export const TAURI_OUTBOUND_QUEUE_CAPACITY = 1024;

export const TAURI_COALESCE_CAPACITY = 4096;

export const TAURI_COALESCE_WINDOW_MILLISECONDS = 8;

export const TAURI_COALESCE_MAX_ITEMS = 4096;

export const TAURI_COALESCE_MAX_BYTES = 8 * 1024 * 1024;

export const TAURI_REQUEST_COMMAND = "MountainIPCInvoke";

export const TAURI_RECEIVE_COMMAND = "MountainIPCReceiveMessage";

export const TAURI_CHANNEL_FRAME_COMMAND = "MountainChannelFrame";

export const TAURI_CANCEL_CHANNEL = "wind";

export const TAURI_CANCEL_KIND = "Cancel";

export const TAURI_CANCEL_TYPE = "cancel";

export const TAURI_CORRELATION_FIELD = "correlationID";

export const TAURI_METHOD_FIELD = "method";

export const TAURI_PARAMETERS_FIELD = "params";

export const TAURI_ORIGIN_FIELD = "Origin";

export const TAURI_CANCEL_CHANNEL_FIELD = "channel";

export const TAURI_CANCEL_KIND_FIELD = "Kind";

export const TAURI_CANCEL_TYPE_FIELD = "Type";

export const TAURI_CANCEL_CORRELATION_FIELD = "CorrelationID";

export const TAURI_CANCEL_REASON_FIELD = "Reason";

export const WEB_SOCKET_ID_FIELD = "id";

export const WEB_SOCKET_METHOD_FIELD = "method";

export const WEB_SOCKET_PARAMETERS_FIELD = "params";

export const WEB_SOCKET_RESULT_FIELD = "result";

export const WEB_SOCKET_ERROR_FIELD = "error";
