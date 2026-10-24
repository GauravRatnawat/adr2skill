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


ACCEPTED_MADR = """\
---
status: accepted
date: 2026-02-01
---
# Use JSON for service payloads

## Context and Problem Statement

Long history nobody needs at coding time.

## Considered Options

* JSON
* XML

## Decision Outcome

Chosen option: "JSON", because every client parses it.

### Consequences

* Good, because payloads are human readable.

## Pros and Cons of the Options

More history.
"""


class SupersededTest(unittest.TestCase):
    def test_superseded_madr_produces_no_skill(self) -> None:
        self.assertIsNone(to_skill(SUPERSEDED_MADR))

    def test_rejected_or_deprecated_madr_produces_no_skill(self) -> None:
        for status in ("rejected", "deprecated"):
            with self.subTest(status=status):
                text = ACCEPTED_MADR.replace("status: accepted", f"status: {status}")
                self.assertIsNone(to_skill(text))


class AcceptedTest(unittest.TestCase):
    def test_accepted_madr_keeps_decision_and_drops_history(self) -> None:
        skill = to_skill(ACCEPTED_MADR)

        assert skill is not None
        self.assertTrue(skill.startswith("---\nname: use-json-for-service-payloads\n"))
        self.assertIn('Chosen option: "JSON"', skill)
        self.assertIn("payloads are human readable", skill)
        self.assertNotIn("Long history", skill)
        self.assertNotIn("More history", skill)

    def test_description_names_topic_and_choice(self) -> None:
        skill = to_skill(ACCEPTED_MADR)

        assert skill is not None
        self.assertIn(
            '\ndescription: "Apply when work touches use json for service payloads.'
            ' Team decision: Chosen option: \\"JSON\\", because every client parses it."\n',
            skill,
        )


if __name__ == "__main__":
    unittest.main()
