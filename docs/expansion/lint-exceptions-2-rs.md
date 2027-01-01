# C test lint exceptions

The C batch tests, settings tests and shared uncertainty-test helpers now use explicit raw pointers, checked fixture-column access and bit comparisons for unchanged floating-point outputs. Each C operation in the settings tests has its own unsafe scope. Batch checks are split by function family so that each test fits the function-length limit.

There are no new library signatures or numerical algorithms. The affected tests compare C and Rust output bits, replay configuration cases, check null pointers and invalid inputs, and compare concurrent calls. All 21 affected C tests passed; the packaged crate also passed its nine batch tests. No new numerical error tolerance was introduced.

The exception count falls from 101 to 84. These three files retain five exceptions for calls through the unsafe C interface and shared test-helper behavior, each with a specific sentence explaining the requirement. Other baseline files remain for continuation. The full project gate belongs to the merge runner and was not run in this worker.
