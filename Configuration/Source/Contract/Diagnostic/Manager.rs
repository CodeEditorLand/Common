//! # Diagnostic::Manager: the diagnostic-collection contract
//!
//! ## Contract
//!
//! - `Trait: Environment::RuntimeEnvironment + Send + Sync` declares
//!   `SetDiagnostics(&self, Owner: String, EntriesDTOValue: Value) ->
//!   Result<(), Common::Enum>`, `ClearDiagnostics(&self, Owner: String) ->
//!   Result<(), Common::Enum>` and `GetAllDiagnostics(&self,
//!   ResourceURIFilterOption: Option<Value>) -> Result<Value, Common::Enum>`.
//! - `MUST` key diagnostics by the owner string the reporter chose:
//!   `SetDiagnostics` and `ClearDiagnostics` take only `Owner` (mechanism:
//!   signature).
//! - `MUST NOT` expose a per-marker edit: `SetDiagnostics` takes an entry list
//!   and `ClearDiagnostics` takes only `Owner` (mechanism: signature).
//! - `CreateDiagnosticCollection`, `DisposeDiagnosticCollection`,
//!   `GetDiagnosticCollection`, `GetDiagnosticCollections` and
//!   `OnDidChangeDiagnostics` cover the collection surface with honest
//!   defaults: absent reads return `Ok(None)`/`Ok(Vec::new())` and unwired
//!   operations return `Common::Enum::NotImplemented`.
//! - `QueryDiagnostics`, `GetDiagnosticHistory`, `ExportDiagnostics` and
//!   `GetDiagnosticsSuppressed` are additive default methods over the
//!   structured `GetAllDiagnostics` filter keys (`uri`, `severity`/
//!   `minSeverity`, `owner`, `source`, `code`, `tag`/`tags`, `scheme`,
//!   `authority`/`remoteAuthority`, `workspaceFolder`/`under`,
//!   `suppress`/`applySuppression`, `history`, `export`). Their defaults
//!   forward to `GetAllDiagnostics(Some(Query))`, so a provider that already
//!   parses those keys (Mountain's `DiagnosticProvider`) serves structured
//!   queries, history, export and query-time suppression without overriding
//!   them, and an implementation that ignores a key keeps its historic payload
//!   (mechanism: default bodies call `QueryDiagnostics` / `GetAllDiagnostics`).
//! - Refuses a failed operation with `Common::Enum` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not validate the JSON entry shape at the type level:
//!   `EntriesDTOValue` and the result are `serde_json::Value`; the
//!   implementation owns decoding.
//! - Does not prescribe storage or ordering for the returned entries.
//! - Does not deliver event payloads itself: `OnDidChangeDiagnostics` records a
//!   listener handle (Mountain records it in the reserved
//!   `SubscriptionProvider` registry, which is bookkeeping only) and delivery
//!   is out-of-band through the Sky event channel.
//! - Does not reshape provider results: `GetDiagnosticHistory` and
//!   `ExportDiagnostics` return the provider's envelope as-is (Mountain returns
//!   `{ count, history: [...] }` and the JSON/summary/SARIF export object), and
//!   the defaults cannot guarantee that a provider which does not understand a
//!   query key produces an envelope.
//! - Suppression is a query-time view only: `GetDiagnosticsSuppressed` /
//!   `QueryDiagnostics` with `suppress` filters the returned markers; stored
//!   diagnostics and change events are not rewritten, and no persistent
//!   suppression-registry or undo/redo method is declared here.

/// An abstract service contract for an environment component that can manage
/// diagnostic collections.
///
/// Diagnostics are problems detected in the workspace, such as compiler errors
/// or linter warnings. They are typically owned by a source (e.g., a
/// "typescript-linter") and associated with specific resource URIs.
#[async_trait]
pub trait DiagnosticManager:
	Environment::RuntimeEnvironment + Send + Sync {
	/// Sets or updates diagnostics for multiple resources from a specific
	/// owner.
	///
	/// # Parameters
	/// * `Owner`: A string identifying the source of the diagnostics (e.g.,
	///   "cocoon-diag-0-typescript").
	/// * `EntriesDTOValue`: A `serde_json::Value` that deserializes into an
	///   array of tuples. Each tuple has the shape `[URIComponentsDTO,
	///   Option<Vec<MarkerDataDTO>>]`. To clear diagnostics for a resource,
	///   provide `None` or an empty vector for its entry.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the entries cannot be stored.
	async fn SetDiagnostics(
		&self,

		Owner: String,

		EntriesDTOValue: Value,
	) -> Result<(), Common::ErrorCommon>;

	/// Clears all diagnostics that were previously reported by a specific
	/// owner.
	///
	/// # Parameters
	/// * `Owner`: The identifier of the diagnostic source to clear.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the owner's diagnostics cannot be cleared.
	async fn ClearDiagnostics(
		&self,

		Owner: String,
	) -> Result<(), Common::ErrorCommon>;

	/// Retrieves all diagnostics currently in the system, with an option to
	/// filter by a specific resource URI.
	///
	/// # Parameters
	/// * `ResourceURIFilterOption`: An optional `serde_json::Value`
	///   representing a `URIComponents` DTO. If `Some`, only diagnostics for
	///   that specific URI are returned. If `None`, all diagnostics are
	///   returned.
	///
	/// # Returns
	/// A `serde_json::Value` representing an array of tuples:
	/// `Vec<[URIComponentsDTO, Vec<MarkerDataDTO>]>`.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the diagnostics cannot be read.
	async fn GetAllDiagnostics(
		&self,

		ResourceURIFilterOption: Option<Value>,
	) -> Result<Value, Common::ErrorCommon>;

	/// Runs a structured diagnostic query.
	///
	/// `Query` is an object carrying any of the documented query keys: `uri`,
	/// `severity`/`minSeverity`, `owner`, `source`, `code`, `tag`/`tags`,
	/// `scheme`, `authority`/`remoteAuthority`, `workspaceFolder`/`under`,
	/// `suppress`/`applySuppression`, `history` and `export`. A provider that
	/// parses the keys (Mountain's `DiagnosticProvider`) answers with the
	/// filtered pair array, the history envelope or the export envelope;
	/// unknown keys are ignored for forward compatibility.
	///
	/// Defaults to forwarding `Query` to `GetAllDiagnostics(Some(Query))`, so
	/// existing implementations keep their current behavior and need no
	/// override to expose the keys they already parse.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the provider refuses the query (for
	/// example a malformed `history` or `export` value).
	async fn QueryDiagnostics(
		&self,

		Query: Value,
	) -> Result<Value, Common::ErrorCommon> {
		self.GetAllDiagnostics(Some(Query)).await
	}

	/// Reads the bounded diagnostic history.
	///
	/// `OptionsOption` is `None` or `Some(Value::Null)` for the provider's
	/// default newest-first page, `Some(true)` for the same page, or
	/// `Some({ "limit"?, "sinceSequence"? })` to bound the page. `Some(false)`
	/// is forwarded as-is and falls back to the provider's plain query.
	///
	/// Defaults to `QueryDiagnostics` with the `history` key set. Mountain's
	/// `DiagnosticProvider` answers `{ count, history: [Entry...] }`, scoped
	/// by any `owner`/`uri` keys the caller adds through `QueryDiagnostics`.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the provider refuses the history query.
	async fn GetDiagnosticHistory(
		&self,

		OptionsOption: Option<Value>,
	) -> Result<Value, Common::ErrorCommon> {
		let History = match OptionsOption {
			None | Some(Value::Null) => Value::Bool(true),

			Some(Other) => Other,
		};

		let mut Query = serde_json::Map::new();

		Query.insert("history".to_string(), History);

		self.QueryDiagnostics(Value::Object(Query)).await
	}

	/// Exports the current diagnostics in a deterministic envelope.
	///
	/// `FormatOption` is `None` or `Some(Value::Null)` for `"json"`, or a
	/// value the provider's `export` key accepts: `true`, `"json"`/`"full"`,
	/// `"summary"`, `"sarif"` or `{ "format": ... }`. `Some(false)` is
	/// forwarded as-is and falls back to the provider's plain query.
	///
	/// Defaults to `QueryDiagnostics` with the `export` key set. Mountain's
	/// `DiagnosticProvider` answers with the JSON/summary/SARIF envelope and
	/// never writes a file or adds a timestamp.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the provider refuses the format.
	async fn ExportDiagnostics(
		&self,

		FormatOption: Option<Value>,
	) -> Result<Value, Common::ErrorCommon> {
		let Format = match FormatOption {
			None | Some(Value::Null) => Value::String("json".to_string()),

			Some(Other) => Other,
		};

		let mut Query = serde_json::Map::new();

		Query.insert("export".to_string(), Format);

		self.QueryDiagnostics(Value::Object(Query)).await
	}

	/// Queries current diagnostics with query-time suppression rules applied.
	///
	/// `FilterOption` is `None`, a legacy resource-URI filter value, or a
	/// structured filter object (the same keys as `QueryDiagnostics` without
	/// `suppress`). `SuppressValue` is the `suppress` value: `true` for the
	/// provider's registered rules, an inline rule object, an array of rules,
	/// or `false`/`null` for no suppression.
	///
	/// Defaults to `QueryDiagnostics` with the `suppress` key added. Stored
	/// diagnostics and the change-event fan-out still carry every marker;
	/// only the returned view is filtered.
	///
	/// # Errors
	///
	/// Returns `Common::Enum` when the provider refuses the filter or rules.
	async fn GetDiagnosticsSuppressed(
		&self,

		FilterOption: Option<Value>,

		SuppressValue: Value,
	) -> Result<Value, Common::ErrorCommon> {
		let mut Query = match FilterOption {
			None | Some(Value::Null) => serde_json::Map::new(),

			Some(Value::Object(Map)) => Map,

			Some(Other) => {
				let mut Map = serde_json::Map::new();

				Map.insert("uri".to_string(), Other);

				Map
			},
		};

		Query.insert("suppress".to_string(), SuppressValue);

		self.QueryDiagnostics(Value::Object(Query)).await
	}

	/// Creates a named diagnostic collection and returns its handle.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire named collections.
	async fn CreateDiagnosticCollection(
		&self,

		Name: String,
	) -> Result<u32, Common::ErrorCommon> {
		let _ = Name;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Diagnostic::CreateDiagnosticCollection".to_string(),
		})
	}

	/// Disposes the diagnostic collection identified by `Handle`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire named collections.
	async fn DisposeDiagnosticCollection(
		&self,

		Handle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = Handle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Diagnostic::DisposeDiagnosticCollection".to_string(),
		})
	}

	/// Returns the diagnostic collection identified by `Handle`, or `None`.
	async fn GetDiagnosticCollection(
		&self,

		Handle: u32,
	) -> Result<
		Option<DTO::DiagnosticCollection::DTODiagnosticCollection>,
		Common::ErrorCommon,
	> {
		let _ = Handle;

		Ok(None)
	}

	/// Returns every diagnostic collection.
	async fn GetDiagnosticCollections(
		&self,
	) -> Result<
		Vec<DTO::DiagnosticCollection::DTODiagnosticCollection>,
		Common::ErrorCommon,
	> {
		Ok(Vec::new())
	}

	/// Subscribes to `languages.onDidChangeDiagnostics` for `ListenerHandle`.
	///
	/// Defaults to an honest `NotImplemented` refusal when the implementation
	/// does not wire diagnostic-change events.
	async fn OnDidChangeDiagnostics(
		&self,

		ListenerHandle: u32,
	) -> Result<(), Common::ErrorCommon> {
		let _ = ListenerHandle;

		Err(Common::ErrorCommon::NotImplemented {
			FeatureName: "Diagnostic::OnDidChangeDiagnostics".to_string(),
		})
	}
}

/// Default-method tests for the additive query helpers.
#[cfg(test)]
mod Test {
	/// A provider that records the last `GetAllDiagnostics` filter and echoes
	/// an envelope keyed by the query mode.
	struct RecordingProvider {
		LastFilter: std::sync::Mutex<Option<Value>>,
	}

	impl RecordingProvider {
		fn New() -> Self { Self { LastFilter: std::sync::Mutex::new(None) } }

		fn Last(&self) -> Option<Value> {
			self.LastFilter.lock().expect("lock").clone()
		}
	}

	impl Environment::RuntimeEnvironment for RecordingProvider {}

	#[async_trait]
	impl DiagnosticManager for RecordingProvider {
		async fn SetDiagnostics(
			&self,

			_Owner: String,

			_EntriesDTOValue: Value,
		) -> Result<(), Common::ErrorCommon> {
			Ok(())
		}

		async fn ClearDiagnostics(
			&self,

			_Owner: String,
		) -> Result<(), Common::ErrorCommon> {
			Ok(())
		}

		async fn GetAllDiagnostics(
			&self,

			ResourceURIFilterOption: Option<Value>,
		) -> Result<Value, Common::ErrorCommon> {
			*self.LastFilter.lock().expect("lock") =
				ResourceURIFilterOption.clone();

			Ok(match ResourceURIFilterOption {
				Some(Value::Object(Map)) if Map.contains_key("history") => {
					serde_json::json!({ "count": 0, "history": [] })
				},

				Some(Value::Object(Map)) if Map.contains_key("export") => {
					serde_json::json!({ "format": "json", "version": 1 })
				},

				Some(Value::Object(Map)) if Map.contains_key("suppress") => {
					serde_json::json!([])
				},

				_ => serde_json::json!([["file:///w/a.rs", []]]),
			})
		}
	}

	/// `QueryDiagnostics` forwards the structured query unchanged to
	/// `GetAllDiagnostics`.
	#[tokio::test]
	async fn QueryDiagnosticsForwardsTheQuery() {
		let Provider = RecordingProvider::New();

		let Query = serde_json::json!({ "owner": "rustc", "severity": 8 });

		let Answer =
			Provider.QueryDiagnostics(Query.clone()).await.expect("query");

		assert_eq!(Provider.Last(), Some(Query));

		assert!(Answer.is_array());
	}

	/// `GetDiagnosticHistory` sets `history: true` by default and passes an
	/// explicit options object through unchanged.
	#[tokio::test]
	async fn GetDiagnosticHistoryDefaultsToTheHistoryKey() {
		let Provider = RecordingProvider::New();

		let Answer =
			Provider.GetDiagnosticHistory(None).await.expect("history");

		assert_eq!(
			Provider.Last(),
			Some(serde_json::json!({ "history": true }))
		);

		assert_eq!(Answer["count"], 0);

		assert!(Answer["history"].is_array());

		let Provider = RecordingProvider::New();

		let Options = serde_json::json!({ "limit": 5, "sinceSequence": 2 });

		Provider
			.GetDiagnosticHistory(Some(Options.clone()))
			.await
			.expect("history options");

		assert_eq!(
			Provider.Last(),
			Some(serde_json::json!({ "history": Options }))
		);
	}

	/// `ExportDiagnostics` sets `export: "json"` by default and forwards an
	/// explicit format name.
	#[tokio::test]
	async fn ExportDiagnosticsDefaultsToJSON() {
		let Provider = RecordingProvider::New();

		let Answer = Provider.ExportDiagnostics(None).await.expect("export");

		assert_eq!(
			Provider.Last(),
			Some(serde_json::json!({ "export": "json" }))
		);

		assert_eq!(Answer["format"], "json");

		let Provider = RecordingProvider::New();

		Provider
			.ExportDiagnostics(Some(serde_json::json!("sarif")))
			.await
			.expect("export sarif");

		assert_eq!(
			Provider.Last(),
			Some(serde_json::json!({ "export": "sarif" }))
		);
	}

	/// `GetDiagnosticsSuppressed` adds `suppress` to an empty, structured or
	/// legacy-URI filter (the legacy value is wrapped under `uri`).
	#[tokio::test]
	async fn GetDiagnosticsSuppressedAddsTheSuppressKey() {
		let Provider = RecordingProvider::New();

		let Rules = serde_json::json!([{ "source": "eslint" }]);

		Provider
			.GetDiagnosticsSuppressed(None, Rules.clone())
			.await
			.expect("suppressed");

		assert_eq!(
			Provider.Last(),
			Some(serde_json::json!({ "suppress": Rules }))
		);

		let Provider = RecordingProvider::New();

		Provider
			.GetDiagnosticsSuppressed(
				Some(serde_json::json!({ "owner": "eslint" })),
				serde_json::json!(true),
			)
			.await
			.expect("suppressed filter");

		assert_eq!(
			Provider.Last(),
			Some(serde_json::json!({ "owner": "eslint", "suppress": true }))
		);

		let Provider = RecordingProvider::New();

		Provider
			.GetDiagnosticsSuppressed(
				Some(serde_json::json!("file:///w/a.rs")),
				serde_json::json!(true),
			)
			.await
			.expect("legacy uri filter");

		assert_eq!(
			Provider.Last(),
			Some(
				serde_json::json!({ "uri": "file:///w/a.rs", "suppress": true })
			)
		);
	}

	use async_trait::async_trait;
	use serde_json::Value;

	use super::DiagnosticManager;
	use crate::{Environment, Error::Common};
}

use async_trait::async_trait;
use serde_json::Value;

use super::DTO;
use crate::{Environment, Error::Common};
