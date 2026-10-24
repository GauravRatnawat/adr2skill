import re

DECISION_HEADING = "## Decision Outcome"


def to_skill(text: str) -> str | None:
    meta, body = _split_frontmatter(text)
    if meta.get("status", "").startswith("superseded"):
        return None
    title = re.search(r"^# (.+)$", body, re.M)
    name = _slug(title.group(1)) if title else "adr"
    return f"---\nname: {name}\n---\n\n{_decision(body)}\n"


def _split_frontmatter(text: str) -> tuple[dict[str, str], str]:
    match = re.match(r"---\n(.*?)\n---\n", text, re.S)
    if not match:
        return {}, text
    meta = dict(
        (key.strip(), value.strip())
        for key, _, value in (line.partition(":") for line in match.group(1).splitlines())
    )
    return meta, text[match.end() :]


def _decision(body: str) -> str:
    """The Decision Outcome section, its ### subsections included, up to the next ## heading."""
    start = body.find(DECISION_HEADING)
    if start == -1:
        return body.strip()
    end = body.find("\n## ", start + len(DECISION_HEADING))
    return body[start : end if end != -1 else None].strip()


def _slug(title: str) -> str:
    return re.sub(r"[^a-z0-9]+", "-", title.lower()).strip("-")
