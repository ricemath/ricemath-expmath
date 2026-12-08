# Worker notes: EXPMATH-PYPI-PUBLISH-JOB

- Plan: change the trigger of .github/workflows/wheels.yml to py-v* and workflow_dispatch.
- Add a publish job (trusted publishing, pypi environment, version check, dist prefix check).
- Add docs/python-release.md with the release steps and the trusted publisher fields.
- Add a gate check in tools/gate.sh for the trigger, the publish job, id-token scope and the environment url.
- Run tools/gate.sh; report what it cannot run here.
