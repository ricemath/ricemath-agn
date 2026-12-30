# Methods of the module `batch`
Written for the register of `docs/bibliography/`. Each section says what the function calculates, the equation, the steps of the code, the range and errors, and the source or derivation.

## batch_kernel
**What.** The name of the kernel that the batch calls use.

**Equation.** No equation.

**Steps.** It returns `avx2` with the features `simd` and `std` and a processor with AVX2, `neon` on ARM64 with the same features, `scalar` in each other case.

**Range and errors.** No error.

**Source or derivation.** Definition of a helper.

## force_scalar_kernel
**What.** Test hook: forces the scalar kernels in the current thread.

**Equation.** No equation.

**Steps.** It stores the flag in a thread-local cell. It changes no result: each kernel gives the bits of the plain function.

**Range and errors.** No error.

**Source or derivation.** Definition of a helper.
