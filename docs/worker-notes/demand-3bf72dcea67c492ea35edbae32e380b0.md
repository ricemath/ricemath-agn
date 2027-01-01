I will inspect the MATLAB generator and existing coverage before changing bindings.
I will implement or document the 32 named functions without changing Rust or the C header.
I will add replay coverage in the language folder and regenerate the MATLAB gap list.
I will run focused checks only; the full gate belongs to merge tests.
The README already gives technical exclusions for budget and record calls; batch calls map to existing array-aware functions. I will expose the three settings operations and verify the mappings with replay tests.
Added the Rust coverage regression before implementation. The first focused-test invocation used the wrong mw-test syntax; retrying with the test path directly.
Added 29 explicit MATLAB coverage rows from existing README exclusions and array mappings, plus wrappers and MEX dispatch for fingerprint, validation and exact fraction assignment. Regenerated the README and gap list.
