# Releasing pyrmathexpmath to PyPI

The Python package `pyrmathexpmath` is built and published by `.github/workflows/wheels.yml`.
The workflow runs only when a `py-v*` tag is pushed (or by hand with `workflow_dispatch`, which
does not publish). Publishing uses PyPI trusted publishing: no token and no secret.

The Python version follows the version of the Rust crate `ricemath-expmath`. The first PyPI
release is 0.1.1, and its tag is `py-v0.1.1`.

## One-time setup: the trusted publisher

Create the trusted publisher on PyPI before the first release. Use these fields:

- PyPI project: `pyrmathexpmath`
- Owner: `ricemath`
- Repository: `ricemath-expmath`
- Workflow: `wheels.yml`
- Environment: `pypi`

## Release steps

1. Bump `version` in `python/pyproject.toml` (the `[project]` table) together with the root
   `Cargo.toml`: the two must be equal, and the gate checks this.
2. Merge the change to `main`.
3. Push the tag `py-v<version>` on `main`, for example `py-v0.1.1` for version `0.1.1`.
   The tag must match the `version` in `python/pyproject.toml`, or the `publish` job fails before upload.

The `wheels` jobs build the wheels for each platform. The `publish` job then checks the version
and the file names in `dist`, and uploads the wheels to PyPI.

The Rust crate tags (`v*`) do not start this workflow.
