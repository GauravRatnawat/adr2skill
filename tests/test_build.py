import unittest

from adr2skill.build import to_skill

SUPERSEDED_MADR = """\
---
status: superseded by ADR-0005
date: 2026-01-10
---
# Use XML for service payloads

## Context and Problem Statement

Services need a payload format.

## Decision Outcome

Chosen option: "XML", because tooling exists.
"""


class SupersededTest(unittest.TestCase):
    def test_superseded_madr_produces_no_skill(self) -> None:
        self.assertIsNone(to_skill(SUPERSEDED_MADR))


if __name__ == "__main__":
    unittest.main()
