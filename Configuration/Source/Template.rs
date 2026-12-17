//! # Template: Common's local lexeme
//!
//! ## What this is
//!
//! The local `C!` lexicon for Common's string-keyed metadata maps and its
//! typed `InvalidArgument` refusal. The shared `Factory::T!` lexicon owns the
//! `serde_json::Value` extraction shapes; Common's transport metadata and
//! error context are `HashMap<String, String>`, so the shared `Key`/`Texted`
//! atoms cannot name them.
//!
//! ## Why it exists
//!
//! `Transport::Request` reads `timeout_ms` and `priority` from metadata, and
//! `IPC::Proxy` refuses a call without a `Method` string; both shapes are
//! declared once here instead of repeating the parse-or-refuse rule at each
//! call site.
//!
//! ## What it refuses
//!
//! - A shape whose fold fails: refused at the shape's name span.
//! - Anything outside the declared shapes: `C!` has only these arms.

use FactoryMacro::L;

L! {
	local C

	shape Meta_Option(Value, Key) = quote {
		(#Value).get(#Key).and_then(|Each| Each.parse().ok())
	};

	shape Meta_Text(Value, Key) = quote {
		(#Value).get(#Key).cloned()
	};

	shape Require_Argument(Value, Name, Reason) = quote {
		(#Value).ok_or_else(|| crate::Error::Common::Enum::InvalidArgument {
			ArgumentName:(#Name).to_string(),
			Reason:(#Reason).to_string(),
		})
	};
}
