# Java batch calls

The Java class `Agn` now binds all ten C batch functions. The generated
[signature table](../../java/README.md) lists their input columns,
shared parameters, caller-owned output arrays and settings overloads.
Numeric output uses `double[]`; classification output uses `AgnClass[]`.
`AgnException.failedIndex()` gives the first failed row or -1 for an error
without a row index.

`java/test/com/ricemath/agn/BatchTest.java`, called by `ReplayTest`, replays
all ten bindings from the generator-produced `tests/data/plain_api.tsv`.
Every replayed batch result matches the scalar result bit for bit and the
stored oracle value within the existing relative tolerance of 1e-12.
The tests cover each line enum present in that data, default and explicit
settings, null settings, empty arrays, unequal lengths, partial results,
invalid numeric and classification rows, and unknown calibration keys.

No Rust formula or C interface changed. This task adds no new uncertainty
or number forms. The full project gate is reserved for merge tests.

Kotlin wrappers generated from the Java API now include the batch signatures.
The generator maps Java `void` to Kotlin `Unit` and `AgnClass[]` to
`Array<AgnClass>`. A Rust regression checks these mappings, and strict Java
and Kotlin compilation checks the generated signatures.
