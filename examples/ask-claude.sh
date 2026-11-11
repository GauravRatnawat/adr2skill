#!/bin/sh
# Model command for `adr2skill eval`. Reads the prompt on stdin and prints the answer.
# Uses your local Claude login, with tools, MCP servers and settings turned off.
unset CLAUDECODE
exec claude -p --model sonnet --tools "" \
  --strict-mcp-config --mcp-config '{"mcpServers":{}}' \
  --setting-sources "" --disable-slash-commands \
  --no-session-persistence --output-format text
