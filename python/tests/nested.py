"""Shared test helper with no import side effects: it loads no layer of pyrmathexpmath."""


def flatten(value: object) -> list:
    """Flatten nested output pairs while preserving every integer bit."""
    if isinstance(value, (tuple, list)):
        return [item for v in value for item in flatten(v)]
    return [value]
