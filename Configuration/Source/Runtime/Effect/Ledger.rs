//! # Common::Runtime::Effect::Ledger: runtime user-visible effect ledger and double-effect detector
//!
//! ## Contract
//!
//! - `Kind`: the closed set of user-visible effect kinds - `EditApplied`,
//!   `WorkspaceEdit`, `Dialog`, `Toast`, `CommandExecuted`, `FileStaged` and
//!   `ProviderRegistered`. `Kind::ALL`, `Kind::Text` and `Kind::Parse` are the
//!   one wire table.
//! - `Record(Kind, RequestID, ID)`: records one applied effect for the
//!   correlation/request `RequestID` on target `ID`. An identical
//!   `(Kind, RequestID, ID)` triple increments the retained entry's `Count`
//!   (the duplicate detector's evidence) instead of appending a second entry.
//! - `Count(Kind, RequestID) -> u64`: retained total for one kind and
//!   correlation (sum of merged entry counts).
//! - `Clear()`: drops every entry and the eviction counter.
//! - `Snapshot() -> serde_json::Value`: external wire snapshot
//!   `land.effect-ledger/1` with `entries`, aggregated `counters`, `duplicates`
//!   (entries with `count > 1`), `capacity` and `evicted`.
//! - `Violations() -> Vec<serde_json::Value>`: every counter whose total is not
//!   exactly one (`count-not-one`) plus every duplicate target
//!   (`duplicate-id`). Packaged conformance fails on a non-empty list.
//! - `MUST` stay bounded: at most `CAPACITY` entries (oldest evicted first) and
//!   at most `TEXT_LIMIT` characters retained per correlation or target
//!   identifier. Payloads, messages and secrets are never stored.
//!
//! ## Limits
//!
//! - In-process and non-durable; one process-wide ledger. Cross-process
//!   aggregation is the probe's job (Mountain DebugREPL `effects` form plus
//!   Sky's `globalThis.__LAND_CONFORMANCE__` mirror).
//! - Identical `(Kind, RequestID, ID)` records merge into one entry with a
//!   count; a double effect with a different target stays a separate entry
//!   and is caught by the `count-not-one` counter check.
//! - No clock, IO, task spawn or payload inspection; recording never panics.

/// Schema identifier of the ledger snapshot.
pub const SCHEMA:&str = "land.effect-ledger/1";

/// Maximum retained entries in the process-wide ledger.
pub const CAPACITY:usize = 1024;

/// Maximum characters retained for one correlation or target identifier.
pub const TEXT_LIMIT:usize = 256;

/// One user-visible effect kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Kind {

	/// One text edit applied to an open document.
	EditApplied,

	/// One workspace edit (bulk text/file edit) applied.
	WorkspaceEdit,

	/// One modal dialog shown.
	Dialog,

	/// One notification/toast shown.
	Toast,

	/// One command executed.
	CommandExecuted,

	/// One file staged in the source-control index.
	FileStaged,

	/// One provider registered.
	ProviderRegistered,
}

impl Kind {

	/// Every effect kind in catalog order.
	pub const ALL:[Kind; 7] = [
		Kind::EditApplied,

		Kind::WorkspaceEdit,

		Kind::Dialog,

		Kind::Toast,

		Kind::CommandExecuted,

		Kind::FileStaged,

		Kind::ProviderRegistered,
	];

	/// The wire spelling of this kind.
	pub fn Text(self) -> &'static str {
		match self {
			Kind::EditApplied => "EditApplied",

			Kind::WorkspaceEdit => "WorkspaceEdit",

			Kind::Dialog => "Dialog",

			Kind::Toast => "Toast",

			Kind::CommandExecuted => "CommandExecuted",

			Kind::FileStaged => "FileStaged",

			Kind::ProviderRegistered => "ProviderRegistered",
		}
	}

	/// Parse one wire spelling.
	pub fn Parse(Text:&str) -> Option<Kind> {
		Kind::ALL.into_iter().find(|Each| Each.Text() == Text)
	}
}

/// One retained effect entry.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {

	/// Effect kind.
	Kind:Kind,

	/// Correlation/request identifier.
	RequestID:String,

	/// Effect target (document URI, command id, provider handle, path).
	ID:String,

	/// Multiplicity of identical records.
	Count:u64,
}

/// Bounded process-wide ledger state.
struct State {

	/// Retained entries, oldest first.
	Entries:VecDeque<Entry>,

	/// Entries evicted at capacity.
	Evicted:u64,
}

/// The process-wide effect ledger.
static LEDGER:OnceLock<Mutex<State>> = OnceLock::new();

/// Lock the ledger, initializing it once and recovering poisoning.
fn Shared() -> MutexGuard<'static, State> {

	LEDGER
		.get_or_init(|| {
			Mutex::new(State { Entries:VecDeque::new(), Evicted:0 })
		})
		.lock()
		.unwrap_or_else(|Poisoned| Poisoned.into_inner())
}

/// Clip one identifier to the ledger text bound on a character boundary.
fn Clip(Text:&str) -> String { Text.chars().take(TEXT_LIMIT).collect() }

/// Normalize one correlation/target identifier, falling back to `Fallback`.
fn Normalize(Text:&str, Fallback:&str) -> String {

	let Clipped = Clip(Text.trim());

	if Clipped.is_empty() { Clip(Fallback) } else { Clipped }
}

/// Record one applied effect for `RequestID` on target `ID`.
pub fn Record(Kind:Kind, RequestID:&str, ID:&str) {

	let Request = Normalize(RequestID, "uncorrelated");

	let Target = Normalize(ID, &Request);

	let mut State = Shared();

	if let Some(Entry) = State
		.Entries
		.iter_mut()
		.find(|Each| {
			Each.Kind == Kind && Each.RequestID == Request && Each.ID == Target
		})

	{
		Entry.Count = Entry.Count.saturating_add(1);

		return;
	}

	if State.Entries.len() >= CAPACITY {
		let _ = State.Entries.pop_front();

		State.Evicted = State.Evicted.saturating_add(1);
	}

	State.Entries.push_back(Entry {
		Kind,

		RequestID:Request,

		ID:Target,

		Count:1,
	});
}

/// Retained total of `Kind` effects recorded for `RequestID`.
pub fn Count(Kind:Kind, RequestID:&str) -> u64 {

	let Request = Clip(RequestID.trim());

	Shared()
		.Entries
		.iter()
		.filter(|Each| Each.Kind == Kind && Each.RequestID == Request)
		.map(|Each| Each.Count)
		.sum()
}

/// Clear every retained effect entry and the eviction counter.
pub fn Clear() {

	let mut State = Shared();

	State.Entries.clear();

	State.Evicted = 0;
}

/// Snapshot of the ledger as external wire JSON.
pub fn Snapshot() -> Value {

	let State = Shared();

	let Entries:Vec<Value> = State
		.Entries
		.iter()
		.map(|Each| {
			json!({
				"count":Each.Count,
				"id":Each.ID,
				"kind":Each.Kind.Text(),
				"requestId":Each.RequestID,
			})
		})
		.collect();

	let mut Counters:Vec<Value> = Vec::new();

	for Kind in Kind::ALL {
		let mut Requests:Vec<&str> = State
			.Entries
			.iter()
			.filter(|Each| Each.Kind == Kind)
			.map(|Each| Each.RequestID.as_str())
			.collect();

		Requests.sort_unstable();

		Requests.dedup();

		for RequestID in Requests {
			let Count:u64 = State
				.Entries
				.iter()
				.filter(|Each| {
					Each.Kind == Kind && Each.RequestID == RequestID
				})
				.map(|Each| Each.Count)
				.sum();

			Counters.push(json!({
				"count":Count,
				"kind":Kind.Text(),
				"requestId":RequestID,
			}));
		}
	}

	let Duplicates:Vec<Value> = State
		.Entries
		.iter()
		.filter(|Each| Each.Count > 1)
		.map(|Each| {
			json!({
				"count":Each.Count,
				"id":Each.ID,
				"kind":Each.Kind.Text(),
				"requestId":Each.RequestID,
			})
		})
		.collect();

	json!({
		"capacity":CAPACITY,
		"counters":Counters,
		"duplicates":Duplicates,
		"entries":Entries,
		"evicted":State.Evicted,
		"schema":SCHEMA,
	})
}

/// Every expected-once violation: counters whose total is not one and every
/// duplicate target.
pub fn Violations() -> Vec<Value> {

	let Current = Snapshot();

	let mut Violations:Vec<Value> = Vec::new();

	if let Some(Counters) = Current.get("counters").and_then(Value::as_array) {
		for Counter in Counters {
			let Count = Counter.get("count").and_then(Value::as_u64).unwrap_or(0);

			if Count != 1 {
				Violations.push(json!({
					"count":Count,
					"kind":Counter.get("kind").cloned().unwrap_or(Value::Null),
					"reason":"count-not-one",
					"requestId":Counter.get("requestId").cloned().unwrap_or(Value::Null),
				}));
			}
		}
	}

	if let Some(Duplicates) = Current.get("duplicates").and_then(Value::as_array) {
		for Duplicate in Duplicates {
			Violations.push(json!({
				"count":Duplicate.get("count").cloned().unwrap_or(Value::Null),
				"id":Duplicate.get("id").cloned().unwrap_or(Value::Null),
				"kind":Duplicate.get("kind").cloned().unwrap_or(Value::Null),
				"reason":"duplicate-id",
				"requestId":Duplicate.get("requestId").cloned().unwrap_or(Value::Null),
			}));
		}
	}

	Violations
}

#[cfg(test)]
mod Test {
	use super::*;

	static TEST_LOCK:Mutex<()> = Mutex::new(());

	fn Lock() -> MutexGuard<'static, ()> {
		TEST_LOCK.lock().unwrap_or_else(|Poisoned| Poisoned.into_inner())
	}

	#[test]
	fn counts_one_effect_once_and_flags_duplicates() {
		let _Guard = Lock();

		Clear();

		Record(Kind::Toast, "r1", "toast-1");

		assert_eq!(Count(Kind::Toast, "r1"), 1);

		assert!(Violations().is_empty());

		Record(Kind::Toast, "r1", "toast-1");

		assert_eq!(Count(Kind::Toast, "r1"), 2);

		let Found = Violations();

		assert!(Found.iter().any(|Each| Each["reason"] == "count-not-one"));

		assert!(Found.iter().any(|Each| Each["reason"] == "duplicate-id"));

		Clear();
	}

	#[test]
	fn separate_targets_for_one_request_flag_the_counter() {
		let _Guard = Lock();

		Clear();

		Record(Kind::Dialog, "r2", "dialog-a");

		Record(Kind::Dialog, "r2", "dialog-b");

		let Current = Snapshot();

		let Counter = Current["counters"]
			.as_array()
			.expect("counters array")
			.iter()
			.find(|Each| Each["kind"] == "Dialog" && Each["requestId"] == "r2")
			.expect("dialog counter");

		assert_eq!(Counter["count"], 2);

		assert!(
			Violations()
				.iter()
				.any(|Each| Each["reason"] == "count-not-one")
		);

		Clear();
	}

	#[test]
	fn ledger_is_bounded_and_clips_identifiers() {
		let _Guard = Lock();

		Clear();

		for Index in 0..(CAPACITY + 5) {
			Record(
				Kind::CommandExecuted,

				&format!("r-{Index}"),

				&format!("c-{Index}"),
			);
		}

		let Current = Snapshot();

		assert_eq!(
			Current["entries"].as_array().map(Vec::len),

			Some(CAPACITY)
		);

		assert_eq!(Current["evicted"], 5);

		Clear();

		let Long = "x".repeat(TEXT_LIMIT + 10);

		Record(Kind::ProviderRegistered, &Long, &Long);

		let Current = Snapshot();

		let Entry = &Current["entries"].as_array().expect("entries array")[0];

		assert_eq!(
			Entry["requestId"].as_str().map(str::len),

			Some(TEXT_LIMIT)
		);

		Clear();
	}

	#[test]
	fn empty_correlation_falls_back_to_uncorrelated() {
		let _Guard = Lock();

		Clear();

		Record(Kind::FileStaged, "  ", "");

		let Current = Snapshot();

		let Entry = &Current["entries"].as_array().expect("entries array")[0];

		assert_eq!(Entry["requestId"], "uncorrelated");

		assert_eq!(Entry["id"], "uncorrelated");

		assert_eq!(Kind::Parse("FileStaged"), Some(Kind::FileStaged));

		assert_eq!(Kind::Parse("Nope"), None);

		Clear();
	}
}

use std::{
	collections::VecDeque,
	sync::{Mutex, MutexGuard, OnceLock},
};

use serde_json::{Value, json};
