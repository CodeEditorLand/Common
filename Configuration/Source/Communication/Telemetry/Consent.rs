//! # Telemetry::Consent: the runtime consent decision for off-device delivery
//!
//! ## Contract
//!
//! - `TelemetryLevelEnum` is the closed runtime telemetry level projected from
//!   the user's `telemetry.telemetryLevel` setting (or the legacy
//!   `telemetry.enableTelemetry` boolean): `Off`, `Crash`, `Error`, `All`.
//! - `TelemetryKindEnum` is the closed event severity class: `Crash`, `Error`
//!   or `Usage`.
//! - `TelemetryLevelEnum::Allows(Kind)`: `Off` allows nothing, `Crash` allows
//!   crash reports, `Error` allows crash and error events, `All` allows usage
//!   events as well.
//! - `TelemetryConsentRow::Allows(Kind)` refuses every kind when
//!   `Product_Enabled` is `false` (the product's `enableTelemetry` consent
//!   switch), regardless of the level (mechanism: early `false`).
//! - `TelemetryPolicyEnum::Allows(Kind)` is the OS/enterprise/managed-settings
//!   policy answer: `Unset` restricts nothing, `Disabled` refuses every kind
//!   and `Level(L)` caps telemetry at `L`; `TelemetryConsentRow::Allows(Kind)`
//!   combines it most restrictively with `Level` and `Product_Enabled`
//!   (mechanism: `&&` in `Allows`).
//! - `TelemetryPolicyEnum::From_Text` projects a policy text: `off`/`none`/ `0`
//!   -> `Disabled`, `crash`/`error`/`all`/`usage` -> `Level`, any other value
//!   -> `Unset` (an unrecognised policy text is not a recognised restriction).
//! - `TelemetryConsentRow::With_Policy` attaches the policy row; `New`,
//!   `From_Projection` and `Off` start with `TelemetryPolicyEnum::Unset`.
//! - `MUST` treat an unknown number or text as `Off` (mechanism: the catch-all
//!   arm in `From_Number`/`From_Text`).
//!
//! ## Limits
//!
//! - Pure policy: does not read configuration, environment variables, the
//!   product document or OS/managed-settings policy stores; the caller projects
//!   those into `TelemetryConsentRow` and `TelemetryPolicyEnum`.
//! - Does not model the remote-restriction policy of a remote agent.
//!
//! Because: one typed consent decision shared by the dev capture gate and the
//! off-device delivery pipeline, so every channel answers the same question.

/// Closed runtime telemetry level, matching the ext-host telemetry projection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TelemetryLevelEnum {
	/// Telemetry is switched off; nothing may leave the device.
	Off,

	/// Crash reports only.
	Crash,

	/// Crash reports and error telemetry.
	Error,

	/// Crash, error and usage telemetry.
	All,
}

/// Closed event severity class used for consent decisions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TelemetryKindEnum {
	/// A crash report.
	Crash,

	/// An error event.
	Error,

	/// A usage event.
	Usage,
}

/// The closed OS, enterprise or managed-settings telemetry policy answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TelemetryPolicyEnum {
	/// No policy value restricts telemetry.
	Unset,

	/// A policy disables telemetry entirely.
	Disabled,

	/// A policy caps telemetry at the named level.
	Level(TelemetryLevelEnum),
}

impl TelemetryPolicyEnum {
	/// Projects one policy text for `telemetry.telemetryLevel`:
	/// `off`/`none`/`0` is `Disabled`, `crash`/`error`/`all`/`usage` is
	/// `Level`, any other value is `Unset`.
	pub fn From_Text(Text: &str) -> Self {
		match Text.trim().to_ascii_lowercase().as_str() {
			"off" | "none" | "0" => TelemetryPolicyEnum::Disabled,

			"crash" => TelemetryPolicyEnum::Level(TelemetryLevelEnum::Crash),

			"error" => TelemetryPolicyEnum::Level(TelemetryLevelEnum::Error),

			"all" | "usage" => {
				TelemetryPolicyEnum::Level(TelemetryLevelEnum::All)
			},

			_ => TelemetryPolicyEnum::Unset,
		}
	}

	/// Whether this policy permits an event of `Kind`.
	pub fn Allows(self, Kind: TelemetryKindEnum) -> bool {
		match self {
			TelemetryPolicyEnum::Unset => true,

			TelemetryPolicyEnum::Disabled => false,

			TelemetryPolicyEnum::Level(Level) => Level.Allows(Kind),
		}
	}
}

/// The typed consent decision: the configured level, the product switch and the
/// OS/enterprise policy answer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TelemetryConsentRow {
	/// The configured telemetry level.
	pub Level: TelemetryLevelEnum,

	/// Whether the product document allows telemetry (`enableTelemetry` is not
	/// `false`).
	pub Product_Enabled: bool,

	/// The OS, enterprise or managed-settings policy answer.
	pub Policy: TelemetryPolicyEnum,
}

impl TelemetryLevelEnum {
	/// Projects the ext-host telemetry level number (0 none, 1 crash, 2 error,
	/// 3 usage/all); any other number is `Off`.
	pub fn From_Number(Value: u64) -> Self {
		match Value {
			0 => TelemetryLevelEnum::Off,

			1 => TelemetryLevelEnum::Crash,

			2 => TelemetryLevelEnum::Error,

			3 => TelemetryLevelEnum::All,

			_ => TelemetryLevelEnum::Off,
		}
	}

	/// Parses the configured setting text; `all`/`usage` are both the full
	/// level and anything unrecognised is `Off`.
	pub fn From_Text(Text: &str) -> Self {
		match Text.trim().to_ascii_lowercase().as_str() {
			"crash" => TelemetryLevelEnum::Crash,

			"error" => TelemetryLevelEnum::Error,

			"all" | "usage" => TelemetryLevelEnum::All,

			_ => TelemetryLevelEnum::Off,
		}
	}

	/// Whether this level permits an event of `Kind`.
	pub fn Allows(self, Kind: TelemetryKindEnum) -> bool {
		match self {
			TelemetryLevelEnum::Off => false,

			TelemetryLevelEnum::Crash => Kind == TelemetryKindEnum::Crash,

			TelemetryLevelEnum::Error => {
				matches!(
					Kind,
					TelemetryKindEnum::Crash | TelemetryKindEnum::Error
				)
			},

			TelemetryLevelEnum::All => true,
		}
	}
}

impl TelemetryConsentRow {
	/// Builds one consent decision from a level and the product switch; no
	/// policy value restricts it.
	pub fn New(Level: TelemetryLevelEnum, Product_Enabled: bool) -> Self {
		Self { Level, Product_Enabled, Policy: TelemetryPolicyEnum::Unset }
	}

	/// Builds one consent decision from the ext-host level number and the
	/// product switch.
	pub fn From_Projection(Number: u64, Product_Enabled: bool) -> Self {
		Self::New(TelemetryLevelEnum::From_Number(Number), Product_Enabled)
	}

	/// A refused consent decision: level `Off`, product enabled, no policy.
	pub const fn Off() -> Self {
		Self {
			Level: TelemetryLevelEnum::Off,

			Product_Enabled: true,

			Policy: TelemetryPolicyEnum::Unset,
		}
	}

	/// Attaches the OS, enterprise or managed-settings policy answer.
	pub fn With_Policy(mut self, Policy: TelemetryPolicyEnum) -> Self {
		self.Policy = Policy;

		self
	}

	/// Whether telemetry of `Kind` may leave the device: the product switch,
	/// the configured level and the policy answer must all allow it.
	pub fn Allows(&self, Kind: TelemetryKindEnum) -> bool {
		self.Product_Enabled
			&& self.Level.Allows(Kind)
			&& self.Policy.Allows(Kind)
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn Levels_Allow_Their_Own_Kinds_Only() {
		let Off = TelemetryConsentRow::From_Projection(0, true);

		assert!(!Off.Allows(TelemetryKindEnum::Usage));

		assert!(!Off.Allows(TelemetryKindEnum::Error));

		assert!(!Off.Allows(TelemetryKindEnum::Crash));

		let Crash = TelemetryConsentRow::From_Projection(1, true);

		assert!(Crash.Allows(TelemetryKindEnum::Crash));

		assert!(!Crash.Allows(TelemetryKindEnum::Error));

		let Error = TelemetryConsentRow::From_Projection(2, true);

		assert!(Error.Allows(TelemetryKindEnum::Error));

		assert!(Error.Allows(TelemetryKindEnum::Crash));

		assert!(!Error.Allows(TelemetryKindEnum::Usage));

		let All = TelemetryConsentRow::From_Projection(3, true);

		assert!(All.Allows(TelemetryKindEnum::Usage));
	}

	#[test]
	fn Product_Off_Refuses_Every_Kind() {
		let Disabled = TelemetryConsentRow::From_Projection(3, false);

		assert!(!Disabled.Allows(TelemetryKindEnum::Usage));

		assert!(!Disabled.Allows(TelemetryKindEnum::Error));

		assert!(!Disabled.Allows(TelemetryKindEnum::Crash));
	}

	#[test]
	fn Unknown_Values_Read_Off() {
		assert_eq!(TelemetryLevelEnum::From_Number(9), TelemetryLevelEnum::Off);

		assert_eq!(
			TelemetryLevelEnum::From_Text("verbose"),
			TelemetryLevelEnum::Off
		);

		assert_eq!(
			TelemetryLevelEnum::From_Text("ALL"),
			TelemetryLevelEnum::All
		);
	}

	#[test]
	fn Policy_Combines_Most_Restrictively() {
		let All = TelemetryConsentRow::From_Projection(3, true);

		let Disabled = All.With_Policy(TelemetryPolicyEnum::Disabled);

		assert!(!Disabled.Allows(TelemetryKindEnum::Usage));

		assert!(!Disabled.Allows(TelemetryKindEnum::Error));

		assert!(!Disabled.Allows(TelemetryKindEnum::Crash));

		let Capped = All
			.With_Policy(TelemetryPolicyEnum::Level(TelemetryLevelEnum::Error));

		assert!(!Capped.Allows(TelemetryKindEnum::Usage));

		assert!(Capped.Allows(TelemetryKindEnum::Error));

		assert!(Capped.Allows(TelemetryKindEnum::Crash));

		assert!(All.Allows(TelemetryKindEnum::Usage));
	}

	#[test]
	fn Policy_Text_Projects_Disabled_Cap_Or_Unset() {
		assert_eq!(
			TelemetryPolicyEnum::From_Text("off"),
			TelemetryPolicyEnum::Disabled
		);

		assert_eq!(
			TelemetryPolicyEnum::From_Text("0"),
			TelemetryPolicyEnum::Disabled
		);

		assert_eq!(
			TelemetryPolicyEnum::From_Text("ERROR"),
			TelemetryPolicyEnum::Level(TelemetryLevelEnum::Error)
		);

		assert_eq!(
			TelemetryPolicyEnum::From_Text("all"),
			TelemetryPolicyEnum::Level(TelemetryLevelEnum::All)
		);

		assert_eq!(
			TelemetryPolicyEnum::From_Text("verbose"),
			TelemetryPolicyEnum::Unset
		);

		assert_eq!(
			TelemetryPolicyEnum::From_Text(""),
			TelemetryPolicyEnum::Unset
		);
	}
}
