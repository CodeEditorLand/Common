//! # WindBridge::Tiles: the Wind bridge tile schema and its instances
//!
//! ## Contract
//!
//! - `Row`: typed row of one Wind bridge tile: `Surface`
//!   (`WindBridge/<Module>`), `Method`, product-intent `Kind` (`Native`,
//!   `Relay`, `Discard`, `Upstream`), `Path` (the Wind `Source/**` file that
//!   owns the surface) and `Evidence` (non-empty witness).
//! - `WindBridgeTileSchema`: the canonical `Common::Notice::Kind` subject
//!   carrying the typed tile row (`Body = Row`), name `WindBridgeTile` and
//!   declared columns.
//! - `WindBridgeTile` = `Common::Notice::Row<WindBridgeTileSchema>` (one
//!   canonical Container/Notice row); `Rows()` returns the 19 authored
//!   instances and `Validate()` refuses duplicate ids, empty fields or an id
//!   that is not `Surface/Method`.
//! - `MUST` stay the single owner of the Wind bridge tile rows: the generated
//!   `Element/Wind/Source/Registry/Tiles/Generated/WindTiles.ts` projection is
//!   rendered by Maintain Codegen WindBridge; no hand table lives in Wind.
//!
//! ## Limits
//!
//! - In-memory typed Container/Notice rows only; Maintain Codegen WindBridge
//!   owns the TypeScript rendering and Wind's registry API owns the runtime
//!   lookups.

// Product-intent classification of one Wind bridge tile.
Carrier::Define_Closed_Module!(
	TileKind,
	Default = Native,
	Native,
	Relay,
	Discard,
	Upstream
);

/// Typed row of the Wind bridge tile schema.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
	/// Bridge surface identity (`WindBridge/<Module>`).
	pub Surface: &'static str,

	/// Bridge method or symbol exported by the surface.
	pub Method: &'static str,

	/// Product-intent classification.
	pub Kind: TileKind::Enum,

	/// Wind `Source/**` file that owns the surface.
	pub Path: &'static str,

	/// Non-empty witness (export symbol or documented contract).
	pub Evidence: &'static str,
}

crate::Define_Notice_Kind!(
	WindBridgeTileSchema,
	"WindBridgeTile",
	Row,
	Columns = ["ID", "Surface", "Method", "Kind", "Path", "Evidence"]
);

/// The single canonical Container/Notice row of the Wind bridge tile schema.
pub type WindBridgeTile = Notice::Row<WindBridgeTileSchema>;

/// Builds one bridge tile instance with its canonical `Surface/Method`
/// identity.
fn Build_Tile(
	Surface: &'static str,

	Method: &'static str,

	Kind: TileKind::Enum,

	Path: &'static str,

	Evidence: &'static str,
) -> WindBridgeTile {
	WindBridgeTile::From_Body(
		format!("{Surface}/{Method}"),
		Row { Surface, Method, Kind, Path, Evidence },
	)
}

/// The 19 canonical Wind bridge tile instances.
pub fn Rows() -> Vec<WindBridgeTile> {
	vec![
		Build_Tile(
			"WindBridge/Preload",
			"window.vscode",
			TileKind::Enum::Native,
			"Source/Preload.ts",
			"Preload.ts: IsTauri guard and window.vscode install",
		),
		Build_Tile(
			"WindBridge/Preload",
			"ipcMessagePort.acquire",
			TileKind::Enum::Native,
			"Source/Preload.ts",
			"Preload.ts: ipcMessagePort.acquire handshake",
		),
		Build_Tile(
			"WindBridge/Preload",
			"land-preload-ready",
			TileKind::Enum::Native,
			"Source/Preload.ts",
			"Preload.ts: land-preload-ready dispatch event",
		),
		Build_Tile(
			"WindBridge/MainProcessService",
			"getChannel",
			TileKind::Enum::Native,
			"Source/Service/TauriMainProcessService.ts",
			"TauriMainProcessService.ts: getChannel returns one cached IChannel per name",
		),
		Build_Tile(
			"WindBridge/MainProcessService",
			"registerChannel",
			TileKind::Enum::Discard,
			"Source/Service/TauriMainProcessService.ts",
			"TauriMainProcessService.ts: registerChannel is an intentional no-op",
		),
		Build_Tile(
			"WindBridge/MainProcessService",
			"dispose",
			TileKind::Enum::Native,
			"Source/Service/TauriMainProcessService.ts",
			"TauriMainProcessService.ts: dispose clears the channel cache",
		),
		Build_Tile(
			"WindBridge/Channel",
			"call",
			TileKind::Enum::Relay,
			"Source/Service/TauriMainProcessService.ts",
			"TauriMainProcessService.ts: TauriChannel.call dispatches stub-first, then by tier (MountainIPCInvoke / cocoon:request / Mist)",
		),
		Build_Tile(
			"WindBridge/Channel",
			"listen",
			TileKind::Enum::Relay,
			"Source/Service/TauriMainProcessService.ts",
			"TauriMainProcessService.ts: TauriChannel.listen maps subscriptions onto ChannelEventBridge sky:// events",
		),
		Build_Tile(
			"WindBridge/Channel",
			"event",
			TileKind::Enum::Relay,
			"Source/IPC/ChannelEvent.ts",
			"ChannelEvent.ts: ChannelEventBridge maps channel + event name to sky:// event",
		),
		Build_Tile(
			"WindBridge/Route",
			"ResolveRoute",
			TileKind::Enum::Native,
			"Source/IPC/ChannelRoute.ts",
			"ChannelRoute.ts: ResolveRoute maps channel id to wire prefix, null on miss",
		),
		Build_Tile(
			"WindBridge/Tier",
			"TierIPC",
			TileKind::Enum::Native,
			"Source/Service/TauriMainProcessService.ts",
			"TauriMainProcessService.ts: TierIPC and Tier* read import.meta.env then globalThis.__LandTiers",
		),
		Build_Tile(
			"WindBridge/Correlation",
			"RequestWithCorrelation",
			TileKind::Enum::Native,
			"Source/Service/Correlation.ts",
			"Correlation.ts: RequestWithCorrelation mints correlationID and emits Cancel envelope on abort",
		),
		Build_Tile(
			"WindBridge/Mist",
			"WebSocket",
			TileKind::Enum::Relay,
			"Source/Service/MistWebSocketTransport.ts",
			"MistWebSocketTransport.ts: Initialize/IsAvailable direct Sky-Cocoon WebSocket transport",
		),
		Build_Tile(
			"WindBridge/Shim",
			"SwallowMap",
			TileKind::Enum::Native,
			"Source/Shim/SwallowMap.ts",
			"SwallowMap.ts: SwallowMap evaluates generated SurfaceDescriptor SwallowPolicy rows, default None",
		),
		Build_Tile(
			"WindBridge/Shim",
			"RedirectBus",
			TileKind::Enum::Native,
			"Source/Shim/RedirectBus.ts",
			"RedirectBus.ts: RedirectBus routes swallowed events to the owning service",
		),
		Build_Tile(
			"WindBridge/FileSystem",
			"FileSystemProvider",
			TileKind::Enum::Native,
			"Source/FileSystem/Implementation/FileSystemProviderImplementation.ts",
			"FileSystemProviderImplementation.ts: buildFileSystemService provider instance",
		),
		Build_Tile(
			"WindBridge/Install",
			"Install",
			TileKind::Enum::Native,
			"Source/Function/Install/Function/Install.ts",
			"Install.ts: Install resolves configuration, installs globals, falls back on error",
		),
		Build_Tile(
			"WindBridge/Workbench",
			"WorkbenchIntegrationService",
			TileKind::Enum::Native,
			"Source/Workbench/Implementation/WorkbenchIntegrationImplementation.ts",
			"WorkbenchIntegrationImplementation.ts: WorkbenchIntegration service instance",
		),
		Build_Tile(
			"WindBridge/Diagnostics",
			"DisposableLeakTracker",
			TileKind::Enum::Native,
			"Source/Service/DisposableLeakTracker.ts",
			"DisposableLeakTracker.ts: dev-only tracker behind __TRACK_DISPOSABLES__",
		),
	]
}

/// Validates every Wind bridge tile instance.
pub fn Validate() -> Result<(), String> {
	let mut Seen: Vec<String> = Vec::new();

	for Tile in Rows() {
		if Tile.Body.Surface.trim().is_empty()
			|| !Tile.Body.Surface.starts_with("WindBridge/")
		{
			return Err(format!(
				"wind bridge tile {}: surface must be WindBridge/<Module>",
				Tile.NoticeID
			));
		}

		if Tile.Body.Method.trim().is_empty() {
			return Err(format!(
				"wind bridge tile {}: method is empty",
				Tile.NoticeID
			));
		}

		if Tile.Body.Path.trim().is_empty() {
			return Err(format!(
				"wind bridge tile {}: path is empty",
				Tile.NoticeID
			));
		}

		if Tile.Body.Evidence.trim().is_empty() {
			return Err(format!(
				"wind bridge tile {}: evidence is empty",
				Tile.NoticeID
			));
		}

		let Expected = format!("{}/{}", Tile.Body.Surface, Tile.Body.Method);

		if Tile.NoticeID != Expected {
			return Err(format!(
				"wind bridge tile {}: id must be {Expected}",
				Tile.NoticeID
			));
		}

		if Seen.contains(&Tile.NoticeID) {
			return Err(format!(
				"wind bridge tile {}: duplicate id",
				Tile.NoticeID
			));
		}

		Seen.push(Tile.NoticeID.clone());
	}

	Ok(())
}

use crate::Notice;
