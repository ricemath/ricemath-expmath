Plan: make tools/python/build_sdist.sh move licence copies out of python/, run maturin sdist, restore on EXIT.
Wire it into gate.sh and wheels.yml/platform-wheels.yml; add a test that reads workflows.
- 00:41:24 edits done: build_sdist.sh, gate.sh, wheels.yml, tests/build_sdist_licences.rs; running focused test
- 00:41:59 focused tests pass (2/2); lint check ok; CHANGELOG added. Full gate not run (long, offline wine/gnat steps); committing.
