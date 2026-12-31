# Prove independent language gap updates merge and preserve strict coverage checks.
step "Language gap files: independent updates and merge regression"
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-agn --test language_parity
