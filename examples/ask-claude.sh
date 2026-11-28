#!/bin/sh
# Model command for `adr2skill eval`. Reads the prompt on stdin and prints the answer.
# Uses your local Claude login, with tools, MCP servers and settings turned off.
# Full model ID, not an alias: aliases can be remapped to other models.
unset CLAUDECODE
exec claude -p --model "${ADR2SKILL_MODEL:-claude-sonnet-5-5}" --tools "" \
  --strict-mcp-config --mcp-config '{"mcpServers":{}}' \
  --setting-sources "" --disable-slash-commands \
  --no-session-persistence --output-format text
