//! # IPC::DTO::Target: the RPC routing target
//!
//! An enum that provides strongly-typed identifiers for every service that can
//! be communicated with across the IPC boundary, mirroring the
//! `MainContext`/`ExtHostContext` pattern from VS Code.
//!
//! ## Why a table
//!
//! The target name is part of the wire: an RPC method is
//! `<Target>$<Method>`. The previous implementation derived the prefix with
//! `format!("{:?}", self)`, which made the Rust spelling the wire contract: a
//! rename that reads as a refactor would silently change every method name on
//! the wire. The table states the prefix explicitly, so a variant may be
//! renamed without moving the wire.
//!
//! ## What it refuses
//!
//! - A duplicate wire prefix: two targets that resolve to one prefix would
//!   route to each other's handlers.
//! - A guessed prefix: the mapping is declared here, not inferred from the
//!   identifier or from `Debug`.
//!
//! Exports: `Enum`.

macro_rules! DefineTargets {

	($($Variant:ident => $Wire:literal,)* $(,)?) => {

		/// The target service context of one RPC message.
		#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
		pub enum Enum {

			$($Variant,)*
		}

		impl Enum {

			/// The variant's own identifier.
			pub fn Name(&self) -> &'static str {

				match self {

					$(Self::$Variant => stringify!($Variant),)*
				}
			}

			/// The wire prefix used to build `<Prefix>$<Method>`.
			pub fn AsStr(&self) -> &'static str {

				match self {

					$(Self::$Variant => $Wire,)*
				}
			}

			/// Every target, in declaration order.
			pub fn All() -> &'static [Self] {

				&[$(Self::$Variant,)*]
			}
		}

		impl ::std::fmt::Display for Enum {

			fn fmt(&self, Formatter:&mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {

				Formatter.write_str(self.AsStr())
			}
		}
	};
}

DefineTargets! {

	// --- For ExtHost -> MainThread calls (Cocoon -> Mountain) ---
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

	MainThreadTesting                   => "MainThreadTesting",

	MainThreadDebugService              => "MainThreadDebugService",

	MainThreadTaskService               => "MainThreadTaskService",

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
	/// Returns the string prefix representing the target, used in constructing
	/// fully qualified RPC method names (e.g.
	/// `MainThreadCommands$ExecuteCommand`).
	pub fn GetTargetPrefix(&self) -> String { self.AsStr().to_string() }
}

#[cfg(test)]
mod Tests {

	use super::Enum;

	/// Every target is declared once: a duplicate prefix would route two
	/// targets to one handler set.
	#[test]
	fn WirePrefixesAreUnique() {
		let mut Seen = std::collections::HashSet::new();

		for Target in Enum::All() {
			assert!(
				Seen.insert(Target.AsStr()),
				"duplicate target prefix: {}",
				Target.AsStr()
			);
		}
	}

	/// The prefix is the variant name today. This is a migration witness: the
	/// table may change the prefix later without changing this test's subject.
	#[test]
	fn PrefixMatchesTheVariantName() {
		for Target in Enum::All() {
			assert_eq!(Target.AsStr(), Target.Name());
		}
	}

	#[test]
	fn GetTargetPrefixUsesTheTable() {
		assert_eq!(
			Enum::MainThreadCommands.GetTargetPrefix(),
			"MainThreadCommands"
		);

		assert_eq!(Enum::ExtHostDebug.GetTargetPrefix(), "ExtHostDebug");
	}

	#[test]
	fn DisplayUsesTheTable() {
		assert_eq!(
			format!("{}", Enum::MainThreadFileSystem),
			"MainThreadFileSystem"
		);
	}

	#[test]
	fn TheTableIsComplete() {
		// 23 MainThread targets and 29 ExtHost targets.
		assert_eq!(Enum::All().len(), 52);
	}
}
