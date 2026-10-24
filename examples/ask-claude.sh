#!/bin/sh
# Use local model login. Read prompt on stdin, emit choice on stdout.
unset CLAUDECODE
exec claude -p --model sonnet --tools "" \
  --strict-mcp-config --mcp-config '{"mcpServers":{}}' \
  --setting-sources "" --disable-slash-commands \
  --no-session-persistence --output-format text
