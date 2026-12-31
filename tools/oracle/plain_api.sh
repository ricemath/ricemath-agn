#!/bin/sh
# Capture the current plain-call results before behavior changes. Pins are not an independent oracle.
set -eu
WRITE_PINS=1 nice -n 10 cargo test --offline --locked -j 2 --test plain_api \
    the_plain_calls_and_their_bits_are_unchanged
