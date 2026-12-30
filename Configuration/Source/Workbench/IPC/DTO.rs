//! # IPC::DTO: IPC data transfer objects
//!
//! ## Contract
//!
//! - Declares `HealthStatus`, `MessageType` and `Target`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `DTO::Target` owns the target
//!   enum and its refusals.
//!
//! Schema index: `DTO` declares the `DTO` namespace and its children.

/// Health-status DTOs (`SeverityLevel`).
#[path = "DTO/HealthStatus.rs"]
pub mod HealthStatus;

/// Message-type DTOs (`MessagePriority`).
#[path = "DTO/MessageType.rs"]
pub mod MessageType;

pub mod Target {
	//! # IPC::DTO::Target: the RPC routing target
	//!
	//! ## Contract
	//!
	//! - `Enum` names every service target reachable across the IPC boundary,
	//!   mirroring VS Code's `MainContext`/`ExtHostContext`.
	//! - `AsStr(&self) -> &'static str` returns the declared wire prefix;
	//!   `Name`, `All`, `Display` and `GetTargetPrefix` expose the identifier,
	//!   order, display and `String` prefix.
	//! - `MUST NOT` derive the prefix from the Rust spelling: the mapping is an
	//!   explicit table (mechanism: `DefineWireEnum!` table).
	//! - Refuses a duplicate wire prefix: two targets would route to each
	//!   other's handlers (mechanism: `WirePrefixesAreUnique` test).
	//!
	//! ## Limits
	//!
	//! - Does not check prefix uniqueness at compile time; the test guards it.
	//!   The prefix currently equals the variant name, but that is a migration
	//!   witness, not a guarantee.

	/// Generates `Enum` and its wire impls through the shared `IPC::Wire`
	/// macro.
	macro_rules! DefineTargets {

		($($Variant:ident => $Wire:literal,)* $(,)?) => {

			crate::DefineWireEnum! {
				Doc = "The target service context of one RPC message.",

				From = None,

				$($Variant => $Wire,)*
			}
		};
	}

	DefineTargets! {

		// --- For ExtHost -> MainThread calls (Cocoon -> Mountain) ---
		MainThreadAuthentication            => "MainThreadAuthentication",

		MainThreadCommands                  => "MainThreadCommands",

		MainThreadConfiguration             => "MainThreadConfiguration",

		MainThreadDiagnostics               => "MainThreadDiagnostics",

		MainThreadDocuments                 => "MainThreadDocuments",

		MainThreadExtensionEnablement       => "MainThreadExtensionEnablement",

		MainThreadFileSystem                => "MainThreadFileSystem",

		MainThreadLanguageFeatures          => "MainThreadLanguageFeatures",

		MainThreadLanguages                 => "MainThreadLanguages",

		MainThreadOutputService             => "MainThreadOutputService",

		MainThreadSecrets                   => "MainThreadSecrets",

		MainThreadStorage                   => "MainThreadStorage",

		MainThreadTerminalService           => "MainThreadTerminalService",

		MainThreadWindow                    => "MainThreadWindow",

		MainThreadWebviews                  => "MainThreadWebviews",

		MainThreadTelemetry                 => "MainThreadTelemetry",

		MainThreadWorkspace                 => "MainThreadWorkspace",

		MainThreadStatusBar                 => "MainThreadStatusBar",

		MainThreadSourceControlManagement   => "MainThreadSourceControlManagement",

		MainThreadSCM                       => "MainThreadSCM",

		MainThreadTesting                   => "MainThreadTesting",

		MainThreadDebugService              => "MainThreadDebugService",

		MainThreadTaskService               => "MainThreadTaskService",

		MainThreadTask                      => "MainThreadTask",

		MainThreadCustomEditors             => "MainThreadCustomEditors",

		MainThreadTreeView                  => "MainThreadTreeView",

		// --- For MainThread -> ExtHost calls (Mountain -> Cocoon) ---
		ExtHostCommands                     => "ExtHostCommands",

		ExtHostConfiguration                => "ExtHostConfiguration",

		ExtHostDiagnostics                  => "ExtHostDiagnostics",

		ExtHostDocuments                    => "ExtHostDocuments",

		ExtHostExtensionService             => "ExtHostExtensionService",

		ExtHostFileSystemInfo               => "ExtHostFileSystemInfo",

		ExtHostLanguageFeatures             => "ExtHostLanguageFeatures",

		ExtHostLanguages                    => "ExtHostLanguages",

		ExtHostOutputService                => "ExtHostOutputService",

		ExtHostStorage                      => "ExtHostStorage",

		ExtHostTerminalService              => "ExtHostTerminalService",

		ExtHostEnvironment                  => "ExtHostEnvironment",

		ExtHostWebviews                     => "ExtHostWebviews",

		ExtHostTelemetry                    => "ExtHostTelemetry",

		ExtHostChatProvider                 => "ExtHostChatProvider",

		ExtHostExtensionEnablement          => "ExtHostExtensionEnablement",

		ExtHostCustomEditors                => "ExtHostCustomEditors",

		ExtHostQuickInput                   => "ExtHostQuickInput",

		ExtHostMessageService               => "ExtHostMessageService",

		ExtHostDialogs                      => "ExtHostDialogs",

		ExtHostAuthentication               => "ExtHostAuthentication",

		ExtHostDebugService                 => "ExtHostDebugService",

		ExtHostTaskService                  => "ExtHostTaskService",

		ExtHostManagedSockets               => "ExtHostManagedSockets",

		ExtHostTreeView                     => "ExtHostTreeView",

		ExtHostStatusBar                    => "ExtHostStatusBar",

		ExtHostSourceControlManagement      => "ExtHostSourceControlManagement",

		ExtHostTesting                      => "ExtHostTesting",

		ExtHostDebug                        => "ExtHostDebug",
	}

	impl Enum {
		/// Returns the string prefix representing the target, used in
		/// constructing fully qualified RPC method names (e.g.
		/// `MainThreadCommands$ExecuteCommand`).
		pub fn GetTargetPrefix(&self) -> String { self.AsStr().to_string() }
	}

	/// Proves every target prefix is unique, displayable and mapped.
	#[cfg(test)]
	mod Test {
		/// Every target is declared once: a duplicate prefix would route two
		/// targets to one handler set.
		#[test]
		fn WirePrefixesAreUnique() {
			let mut Seen = BBTreeSet::new();

			for Target in Enum::All() {
				assert!(
					Seen.insert(Target.AsStr()),
					"duplicate target prefix: {}",
					Target.AsStr()
				);
			}
		}

		/// The prefix is the variant name today. This is a migration witness:
		/// the table may change the prefix later without changing this test's
		/// subject.
		#[test]
		fn PrefixMatchesTheVariantName() {
			for Target in Enum::All() {
				assert_eq!(Target.AsStr(), Target.Name());
			}
		}

		/// `GetTargetPrefix` returns the same prefix as `AsStr`.
		#[test]
		fn GetTargetPrefixUsesTheTable() {
			assert_eq!(
				Enum::MainThreadCommands.GetTargetPrefix(),
				"MainThreadCommands"
			);

			assert_eq!(Enum::ExtHostDebug.GetTargetPrefix(), "ExtHostDebug");

			assert_eq!(
				Enum::MainThreadAuthentication.GetTargetPrefix(),
				"MainThreadAuthentication"
			);

			assert_eq!(Enum::MainThreadSCM.GetTargetPrefix(), "MainThreadSCM");

			assert_eq!(
				Enum::MainThreadTask.GetTargetPrefix(),
				"MainThreadTask"
			);
		}

		/// `Display` prints the declared wire prefix.
		#[test]
		fn DisplayUsesTheTable() {
			assert_eq!(
				format!("{}", Enum::MainThreadFileSystem),
				"MainThreadFileSystem"
			);
		}

		/// The table declares all 55 targets (26 MainThread, 29 ExtHost).
		#[test]
		fn TheTableIsComplete() {
			// 26 MainThread targets and 29 ExtHost targets.
			assert_eq!(Enum::All().len(), 55);
		}

		use bbtree::unsync::BBTreeSet;

		use super::Enum;
	}
}
