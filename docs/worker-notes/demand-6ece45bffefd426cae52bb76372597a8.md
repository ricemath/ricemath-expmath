# demand-6ece45bf notes
Plan: python/build and python/pyrmexpmath.egg-info (build output) were committed; post-check flags them as duplicates.
Fix: git rm them, point setup.py build_base and egg_base into target/, run gate.
