# Crate search metadata audit

The manifest already supplies description, repository, readme, five keywords,
categories and rust-version. Its values remain unchanged.

The existing basics checker now rejects missing metadata, invalid types, empty
strings or lists, empty list entries and more than five keywords. Rust regression
tests check Cargo's metadata in both the checkout and the unpacked crate and
exercise invalid inputs to the checker when repository tools are present.

No public signatures or numerical formulas change; numerical accuracy is
unchanged. Network checks of the repository address are outside this offline audit.
