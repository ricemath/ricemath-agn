# Java jar distribution

The Java signatures are unchanged. The binding first uses `ricemath.agn.library`, then
`RMJ_LIBRARY`, then the matching bundled native resource. Temporary native files are removed
when the JVM exits. The jar supports Linux and macOS on x86_64 and aarch64, and Windows on x86_64.

The focused jar gate replays the generated oracle fixtures at the existing relative tolerance
of 1e-12. It also checks all existing Java test programs, platform aliases, override precedence,
missing-resource diagnostics, extraction cleanup, and rejection of a mismatched POM version.
No formula or fixture value changed. Cross-platform workflow execution and publication are left
to their configured runners; this task performs no publication.
