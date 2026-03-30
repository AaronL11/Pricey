#!/bin/bash
set -e

# Get the directory of the script
SCRIPT_DIR="$( cd "$( dirname "${BASH_SOURCE[0]}" )" && pwd )"

# Find the release directory (handles both dev and bundled paths)
if [ -d "$SCRIPT_DIR/../_build/prod/rel/todo_app" ]; then
    # Development path
    RELEASE_DIR="$SCRIPT_DIR/../_build/prod/rel/todo_app"
elif [ -d "$SCRIPT_DIR/../Resources/todo_app" ]; then
    # macOS bundled path
    RELEASE_DIR="$SCRIPT_DIR/../Resources/todo_app"
elif [ -d "$SCRIPT_DIR/../../Resources/_build/prod/rel/todo_app" ]; then
    # Windows/Linux bundled path (may vary)
    RELEASE_DIR="$SCRIPT_DIR/../../Resources/_build/prod/rel/todo_app"
else
    echo "ERROR: Could not find Elixir release directory" >&2
    exit 1
fi

# Set environment variables required by the release
export RELEASE_ROOT="$RELEASE_DIR"
unset RELEASE_NODE
unset RELEASE_DISTRIBUTION

echo "Starting Phoenix server from: $RELEASE_DIR" >&2

# Execute the release command, replacing the current shell process
exec "$RELEASE_DIR/bin/todo_app" start