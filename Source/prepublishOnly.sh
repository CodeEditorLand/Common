#!/usr/bin/env bash
set -e

# Common is compiled by Rest: the OXC compiler.
ScriptDir="$(CDPATH= cd -- "$(dirname "$0")" && pwd)"

. "$ScriptDir/RestBinary.source"

RestBinary="$(Resolve_Rest "$ScriptDir")"

"$RestBinary" Compile \
	--Input Configuration/Source \
	--Output Target \
	--Module esmodule \
	--Target esnext \
	--Exclude "node_modules,.d.ts,/test/"

# Shared TypeScript functions are the authored source for `Target/Function` and
# `Target/Interface`; Node consumers import
# `@codeeditorland/common/Target/Function/<Name>.js`.
"$RestBinary" Compile \
	--Input TypeScript \
	--Output Target \
	--Module esmodule \
	--Target esnext \
	--Exclude "node_modules,.d.ts,/test/"

# Emit declarations beside the compiled functions so TypeScript consumers
# resolve `@codeeditorland/common/Target/Function/<Name>.js` with their types.
tsc -p tsconfig.json
