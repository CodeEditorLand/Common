export default {

	A: "wire:b",

	B: "wire:a",
} as const satisfies Readonly<Record<string, string>>;
