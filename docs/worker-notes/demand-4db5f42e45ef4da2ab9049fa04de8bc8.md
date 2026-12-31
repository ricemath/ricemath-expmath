I will inspect the number-form generator, current module lists, and generated-page workflow.
I will make only the number-form check, list/join, test, user text, and relevant gate changes required by the task.
I will run focused Rust and Python/lint checks because the session forbids running the full gate.
The complete check showed batch missing; I added its list and joined index. The generated batch test exposed nested Result wrapping in the generator, which I fixed; library tests pass. I am checking formatting, lint, docs, and package behavior next.
