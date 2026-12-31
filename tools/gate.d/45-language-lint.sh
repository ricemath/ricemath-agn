# Independent language lint runs without building the C library.
step "Language lint: each installed binding"
sh tools/lint.sh --all
