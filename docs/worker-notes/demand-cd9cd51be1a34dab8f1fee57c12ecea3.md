Plan: make tools/python/build_sdist.sh move licence copies out of python/, run maturin sdist, restore on EXIT.
Wire it into gate.sh and wheels.yml/platform-wheels.yml; add a test that reads workflows.
