I will reproduce the six JavaScript type findings and inspect the affected wrapper.
I will preserve public signatures, arithmetic, and fixture contents while adding the needed type information.
I will run focused validation and the declared project gate, and record the outcome here.
Reproduced all six findings with direct tsc input; the project config resolves only the adjacent declaration file. Added type annotations and a stable narrowed memory binding; baseline already contains only src/float.rs, so no baseline edit applies.
Direct strict TypeScript checking now passes all six sites; configured tsc, Node syntax, clippy, fixture integrity, and lint baseline checks pass. The full gate is running through language replay tests.
