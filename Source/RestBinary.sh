# RestBinary.sh: resolve the Rest executable for the Element build scripts.
#
# Source it from a script and pass that script's absolute directory:
#   ScriptDir="$(CDPATH= cd -- "$(dirname "$0")" && pwd)"
#   . "$ScriptDir/../../Common/Source/RestBinary.sh"
#   RestBinary="$(Resolve_Rest "$ScriptDir")"
#
# `RestBinary` from the environment wins, then `Rest` on PATH, then the
# workspace `Target/debug` and `Target/release` binaries (`.exe` aware).

Resolve_Rest() {
	_RestDir="$1"

	if [ -n "${RestBinary:-}" ]; then
		if [ -x "$RestBinary" ] || command -v "$RestBinary" >/dev/null 2>&1; then
			printf '%s\n' "$RestBinary"

			return 0
		fi

		printf 'no Rest executable found at RestBinary=%s\n' "$RestBinary" >&2

		return 1
	fi

	_RestCandidate="$(command -v Rest 2>/dev/null || true)"

	if [ -n "$_RestCandidate" ] && [ -f "$_RestCandidate" ]; then
		printf 'Rest\n'

		return 0
	fi

	_RestRoot="$(CDPATH= cd -- "$_RestDir/../../.." && pwd)"

	for _RestCandidate in \
		"$_RestRoot/Target/debug/Rest" \
		"$_RestRoot/Target/debug/Rest.exe" \
		"$_RestRoot/Target/release/Rest" \
		"$_RestRoot/Target/release/Rest.exe"
	do
		if [ -x "$_RestCandidate" ]; then
			printf '%s\n' "$_RestCandidate"

			return 0
		fi
	done

	printf 'no Rest executable found (cargo build -p Rest, or set RestBinary)\n' >&2

	return 1
}
