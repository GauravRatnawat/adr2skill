---
status: accepted
---
# Return problem details for HTTP errors

## Context and Problem Statement

Clients need one shape for error responses.

## Decision Outcome

Return RFC 9457 problem details when adding HTTP endpoints, changing API error handlers, or mapping validation failures to HTTP responses. Include type, title, status, detail, and instance where known.

### Consequences

Clients can parse errors with one shared handler.
