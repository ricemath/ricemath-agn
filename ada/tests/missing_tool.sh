#!/bin/sh
# ada/gate.sh must stop with an error, not skip, on a machine without alr or gnat.
set -u
cd "$(dirname "$0")/../.."
if PATH=/nonexistent /bin/sh ada/gate.sh >/dev/null 2>&1; then
    echo "missing_tool: ada/gate.sh passed without alr and gnat" >&2
    exit 1
fi
echo "missing_tool: ada/gate.sh stops without alr and gnat"
