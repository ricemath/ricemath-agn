# CPAN archive and workflow

No Rust public signatures or mathematical formulas changed. Numerical accuracy is unchanged;
this task checks packaging and library discovery, not a new numerical method.

The Perl archive contains its licence texts, changes, README, modules and tests. The generator
synchronizes module versions with Cargo.toml and copies the existing licence texts unchanged.
Archive tests run outside the checkout with RICEMATH_CAPI_LIB pointing to the built C library.
Repository fixture replay and header coverage skip with a reason outside the checkout and run
in the repository gate. Standalone settings, error handling and README examples run in the archive.

The loader tries the explicit variable, optional Alien::RiceMath dynamic libraries, system
libraries through FFI::CheckLib, then repository targets for Linux, macOS and Windows.
A missing or unusable library reports the C package, Perl packages and variable in one error.

The workflow tests the archive before saving it as an artifact. Publication requires a matching
version tag and the cpan environment. Existing MetaCPAN releases are skipped; unexpected HTTP
responses fail. No release, tag or upload was made during this task. Live publication and native
macOS/Windows loading are left to their runners; the focused local checks use Linux.
