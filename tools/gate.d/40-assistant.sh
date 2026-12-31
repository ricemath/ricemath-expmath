step "assistant catalog: examples, search, self-test and package resource"
PYTHONPATH=python RICEMATH_EXPMATH_LIB="$PWD/target/release/libricemath_expmath_capi.so" python3 tools/check_assistant.py pyrmathexpmath --self-test
PYTHONPATH=python RICEMATH_EXPMATH_LIB="$PWD/target/release/libricemath_expmath_capi.so" python3 tools/check_assistant.py pyrmathexpmath
ruff check --config tools/lint/ruff.toml tools/check_assistant.py
ruff format --config tools/lint/ruff.toml --check tools/check_assistant.py
# Build outside the test timer, using the same library staging as the Python wheel step.
bash tools/python/stage_licences.sh
mkdir -p python/pyrmathexpmath/_lib target/assistant/wheels
cp capi/include/ricemath_expmath.h target/release/libricemath_expmath_capi.so python/pyrmathexpmath/_lib/
(cd python && nice -n 10 maturin build --quiet --release --offline --locked -j 2 -o ../target/assistant/wheels)
python3 -m venv --clear target/assistant/venv
for assistant_wheel in target/assistant/wheels/pyrmathexpmath-*.whl; do
    target/assistant/venv/bin/python -m pip install --quiet --no-deps --no-index "$assistant_wheel"
done
ASSISTANT_INSTALLED_PYTHON="$PWD/target/assistant/venv/bin/python" RICEMATH_EXPMATH_LIB="$PWD/target/release/libricemath_expmath_capi.so" node --test tests/assistant.mjs
