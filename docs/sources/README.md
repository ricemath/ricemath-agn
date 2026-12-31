# Source records

Source PDFs are kept outside git. The source register in `PROVENANCE.md`, joined
from `PROVENANCE.d/`, preserves their citations, links and SHA-256 values.
`PROVENANCE.d/library-rules.md` records the two PDFs removed on 2026-12-31.
Earlier statements that a PDF is in this folder describe its location when read.

The stored constants and calibration numbers remain in `spec/constants.tsv` and
`spec/calibrations/shipped.tsv`. Repository tests use those records and the
generated numerical reference data under `tests/data/`; no test needs a PDF.
