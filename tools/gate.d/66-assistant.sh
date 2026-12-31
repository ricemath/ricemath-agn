# The Python package uses the C library copied by the earlier Python step.
step "Assistant catalogue: negative cases, examples and question search"
PYTHONPATH=python python3 tools/check_assistant.py pyrmathagn --self-test
PYTHONPATH=python python3 tools/check_assistant.py pyrmathagn
