//! # Transport::Policy::Row::CoalescingPolicy::Table: every coalescable renderer channel row

/// Every coalescable renderer channel row.
pub const Const: &[Struct] = &[
	Struct {
		Channel: "sky://decorations/changed",

		Mode: Coalescing::Enum::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
	Struct {
		Channel: "sky://diagnostics/changed",

		Mode: Coalescing::Enum::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
	Struct {
		Channel: "sky://configuration/changed",

		Mode: Coalescing::Enum::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
	Struct {
		Channel: "sky://statusbar/create",

		Mode: Coalescing::Enum::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
	Struct {
		Channel: "sky://statusbar/set-entry",

		Mode: Coalescing::Enum::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
	Struct {
		Channel: "sky://statusbar/update",

		Mode: Coalescing::Enum::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
	Struct {
		Channel: "sky://statusbar/dispose",

		Mode: Coalescing::Enum::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
	Struct {
		Channel: "sky://statusbar/dispose-entry",

		Mode: Coalescing::Enum::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
	Struct {
		Channel: "sky://statusbar/set-message",

		Mode: Coalescing::Enum::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
	Struct {
		Channel: "sky://statusbar/dispose-message",

		Mode: Coalescing::Enum::MergeByKey,

		Capacity: 4096,

		WindowMilliseconds: 8,

		MaxItems: 4096,

		MaxBytes: 8 * 1024 * 1024,
	},
];

use super::Struct;

use super::super::super::Vocabulary::Coalescing;
