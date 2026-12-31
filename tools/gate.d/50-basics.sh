# Basics: small rules of the repository, the parts list and the pkg-config file of the C library.
step "Basics: small rules of the repository (self-test, then the check)"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
step "C library: parts list and pkg-config file"
basics_target="${CARGO_TARGET_DIR:-target}"
case "$basics_target" in /*) ;; *) basics_target="$PWD/$basics_target" ;; esac
basics_dir="$(mktemp -d)"
trap 'rm -rf "$basics_dir"' EXIT
python3 -I tools/make_sbom.py ricemath-agn-capi "$basics_dir/capi.cdx.json"
test -s "$basics_dir/capi.cdx.json"
mkdir -p "$basics_dir/pkg/include" "$basics_dir/pkg/lib"
cp capi/include/ricemath_agn.h "$basics_dir/pkg/include/"
cp "$basics_target/debug/libricemath_agn_capi.so" "$basics_dir/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_dir/pkg" ricemath_agn_capi
export PKG_CONFIG_PATH="$basics_dir/pkg/lib/pkgconfig"
cc -std=c99 -Wall -Wextra -Wpedantic -Werror capi/tests/smoke.c \
    $(pkg-config --cflags --libs ricemath_agn_capi) -Wl,-rpath,"$basics_dir/pkg/lib" -o "$basics_dir/smoke"
"$basics_dir/smoke"
