# Provenance

Every citation needs a source, locator and read value (`direct`, `via` or `none`).
Write `missing` for a locator that was not read. Before a task uses a source, it adds a row here
(title, address, date, sha256 of the fetched file, terms, what is used).

## Which documents are in this repository

Only documents whose licence permits republication are in `docs/sources/`: `arxiv-2305.01014.pdf` (CC BY 4.0), `arxiv-2409.03787.pdf` (CC BY 4.0).
The other arXiv papers were read and are cited here with their address and sha256; their files are not in this repository,
because the arXiv non-exclusive licence (or a licence with more limits) does not permit it. Text below that says that a
document "is in `docs/sources/`" tells where the file was when the task read it.

## Constants of the first version (`spec/constants.tsv`)

Used from each source: numbers and the names of quantities, with a citation. No text is copied.
The planner read these documents on 2026-12-24. The first task reads them again and adds the sha256 values.

| Source | Address | What is used |
|---|---|---|
| CODATA 2022 adjustment (Mohr, Newell, Taylor, Tiesinga 2024) | https://arxiv.org/abs/2409.03787 | G, c, h, k, e, Stefan-Boltzmann constant, proton, electron and atomic mass constants, Thomson cross section (Tables XXXII, XXXIII) |
| IAU 2015 Resolution B3 (Prsa et al. 2016) | https://arxiv.org/abs/1605.09788 | nominal solar mass parameter, luminosity and radius (Table 1); parsec (Section 5) |
| IAU 2015 Resolution B3, text (Mamajek et al. 2015) | https://arxiv.org/abs/1510.07674 | astronomical unit (Endnote 4); mass in kilograms from the mass parameter (Recommendations 4 and 5) |
| IAU 2015 Resolution B2 (Mamajek et al. 2015) | https://arxiv.org/abs/1510.06262 | zero point luminosity of the bolometric magnitude scale (Eq. 1) |
| Rots et al. 2015, time coordinates in FITS | https://arxiv.org/abs/1409.7583 | Julian year of 365.25 days of 86400 s |
<!-- parts -->

The run of the first task was offline. The five documents are requested through the input service; the sha256 values, the terms and the direct reading of each locator are added when they arrive (read: direct, done in the second run; every value agrees with spec/constants.tsv).

## Planner records (`spec/calibrations/*.md`)

The records name their sources. A record is not a value of the library until a task reads its source again,
see `spec/calibrations/README.md`.
| https://arxiv.org/pdf/2409.03787 | 2026-12-24 | e28b75e78eb78978772f8bd7fb61735e62c9f7532e25d77afaf8183321c8d1a5 | docs/sources/arxiv-2409.03787.pdf |
| https://arxiv.org/pdf/1605.09788 | 2026-12-24 | 2b7bcd88a5169f3a18caae9326f3c51905721cd3b7c034d1de45f7b85d6f4a99 | not in this repository |
| https://arxiv.org/pdf/1510.06262 | 2026-12-24 | d84f5a222c42f8edc62dd6cb40e31a97b6752c003a7bf12fd5bf60f5925227ba | not in this repository |
| https://arxiv.org/pdf/1510.07674 | 2026-12-24 | a4a38ecf4ab6ac71a38780456beffbc43c17c98ed320e82585a127057e498417 | not in this repository |
| https://arxiv.org/pdf/1409.7583 | 2026-12-24 | e561cfe0e713d8eb27d4603924832294263e903a6969f420d6dec70208af1425 | not in this repository |
| https://arxiv.org/pdf/astro-ph/0203082 | 2026-12-24 | f6550213242e4fb36fb624c0c750716dfd1068d589fcad60e2c41229ae0d081c | not in this repository |
| https://arxiv.org/pdf/1012.3213 | 2026-12-24 | e5fdb1beac90c214697d44d3064878c797d51b9f19f507277ad5971c2be54a4d | not in this repository |
| https://arxiv.org/pdf/1604.06218 | 2026-12-24 | ec449b55d10862e8d3e34fcc07e909ee98acf17372233bd3bdf2219b1fc9546e | not in this repository |
| https://arxiv.org/pdf/astro-ph/0601303 | 2026-12-24 | 7549e84eda824dfa6015c878eb8cee5034a22a2e5e9741675499ef3706b3ee99 | not in this repository |
| https://arxiv.org/pdf/0904.3348 | 2026-12-24 | 19898f9373f06fa352a277454430724c03de8f611d3487246ed555ebb8195876 | not in this repository |
| https://arxiv.org/pdf/1006.5178 | 2026-12-24 | 4cd9d9617f0810e7616be7e15d8deac870277e5d0f9541a6a0a650f7e7cf15ac | not in this repository |
| https://arxiv.org/pdf/1412.7225 | 2026-12-24 | 8df1b10464789232cce45120112ee07493f4400f869c524b80c7568820781ea7 | not in this repository |
| https://arxiv.org/pdf/2305.01014 | 2026-12-24 | 94d1c8063a38c793dd3f431eaf22a367cfb7f0b2b0ffd27ef2cd37e2a00a6df3 | docs/sources/arxiv-2305.01014.pdf |
| https://arxiv.org/pdf/1303.1742 | 2026-12-24 | 388de9f682f8388f9256216ecbf0726fb4213e8f1aa6c6c5230e14a4a14b1574 | not in this repository |
| https://arxiv.org/pdf/1508.05065 | 2026-12-25 | 6c728cafa10899af954655d5a3b4da8a761154b82fd57775acc3f2bafa65710f | not in this repository |
| https://arxiv.org/pdf/astro-ph/0305261 | 2026-12-25 | 5b75879f9c3c1d19017056f843bd4d9ef18da741b72787a9661918c65d3ae578 | not in this repository |
| https://arxiv.org/pdf/1901.02530 | 2026-12-25 | f0fa0fa4bb196f2b67176a85338db356b6ecd8b7211aaefaf858a1cc9ec6297b | not in this repository |
| https://arxiv.org/pdf/1006.5699 | 2026-12-25 | f267a598c2b7454daaf338f1d6b719ea2db2f8250519ee68abbbaef54d95fa62 | not in this repository |
| https://arxiv.org/pdf/astro-ph/0611453 | 2026-12-25 | ac34107ee9bcf72209b107d4b3b0a3a20273bddf06856351aacffc6471c62220 | not in this repository |
| https://arxiv.org/pdf/1907.09534 | 2026-12-24 | 5d4e13d7c4156bbd3044227fef8fa667faf2cee246268c3fa91d54672d7b8f90 | not in this repository |
| https://arxiv.org/pdf/2001.09984 | 2026-12-24 | 40527e8012d3cabd5a8e5f5982e08a177e34071634b6b2c67ec3e54f8065d032 | not in this repository |
| https://arxiv.org/pdf/astro-ph/0406218 | 2026-12-24 | e0cda1c813e9e29cb0fde052d4f9265648cff815b4bd75e49ba1161dbd724974 | not in this repository |
| https://arxiv.org/pdf/0705.3059 | 2026-12-24 | c5f8d9aa8fda7d5f0060c4c040a0194ab9885d7de0a464fb371cb232cc614bf4 | not in this repository |
| https://arxiv.org/pdf/1602.01090 | 2026-12-24 | 35fb1965418a1a37c60633c3ba0d54ab8d483d2519133c823665f9f39470b7b6 | not in this repository |
| https://arxiv.org/pdf/1304.7762 | 2026-12-25 | afd6f2754c5eec5802fe8d7f412cd20a82080e9c78e198e5347b5ad6dd4133bf | not in this repository |
| https://arxiv.org/pdf/1211.2816 | 2026-12-25 | 4bb302b6e2a935ba2deeb397993ea9951b91f16b3591627762fd906d38ec4aaa | not in this repository |
| https://arxiv.org/pdf/0903.4897 | 2026-12-25 | 60c8bcb975556a2a1e0f4b3ee08bae1def4abd189b79bc381492b1ae7bfd1e56 | not in this repository |
| https://arxiv.org/pdf/1911.09678 | 2026-12-25 | 3ecc63e5f32f8a04229c7de1f683b81591c1dc43387f78e54353907023ff85b0 | not in this repository |
| https://arxiv.org/pdf/1508.06274 | 2026-12-25 | 2a5d3b36243aa6e39a463411b8aa4b426a9930abcae898b03042d688c8095e25 | not in this repository |
| https://arxiv.org/pdf/1606.01246 | 2026-12-25 | 3c780a54ae1dbf7e5e596b957e3ea93a99087a1de527f7ee31d2e793cc1f1a0d | not in this repository |

## Host scaling sources (task AGN-HOST-SCALING-RELATIONS-RS)

Each document is an arXiv e-print (the arXiv non-exclusive licence or a more open one): it may be read and cited.
The library does not republish its text. The fetched files are in `docs/sources/` and not in the package.

| Title | Address | Date | sha256 | Terms | Used |
|---|---|---|---|---|---|
| Kormendy & Ho 2013, Coevolution (or not) of supermassive black holes and host galaxies | https://arxiv.org/pdf/1304.7762 | 2026-12-25 | afd6f2754c5eec5802fe8d7f412cd20a82080e9c78e198e5347b5ad6dd4133bf | arXiv licence | Eqs. 3, 6, 10: three sets |
| McConnell & Ma 2013, Revisiting the scaling relations of black hole masses and host galaxy properties | https://arxiv.org/pdf/1211.2816 | 2026-12-25 | 4bb302b6e2a935ba2deeb397993ea9951b91f16b3591627762fd906d38ec4aaa | arXiv licence | Table 2: five sets |
| Gultekin et al. 2009, The M-sigma and M-L relations in galactic bulges | https://arxiv.org/pdf/0903.4897 | 2026-12-25 | 60c8bcb975556a2a1e0f4b3ee08bae1def4abd189b79bc381492b1ae7bfd1e56 | arXiv licence | Eqs. 7, 8: two sets |
| Greene, Strader & Ho 2020, Intermediate-mass black holes | https://arxiv.org/pdf/1911.09678 | 2026-12-25 | 3ecc63e5f32f8a04229c7de1f683b81591c1dc43387f78e54353907023ff85b0 | arXiv licence | Table 9: six sets |
| Reines & Volonteri 2015, Relations between central black hole mass and total galaxy stellar mass | https://arxiv.org/pdf/1508.06274 | 2026-12-25 | 2a5d3b36243aa6e39a463411b8aa4b426a9930abcae898b03042d688c8095e25 | arXiv licence | Eqs. 4 to 6: two sets |
| van den Bosch 2016, Unification of the fundamental plane and supermassive black hole masses | https://arxiv.org/pdf/1606.01246 | 2026-12-25 | 3c780a54ae1dbf7e5e596b957e3ea93a99087a1de527f7ee31d2e793cc1f1a0d | arXiv licence | Eq. 2: one set |
| Kewley, Dopita, Sutherland, Heisler & Trevena 2001, Theoretical modeling of starburst galaxies (ApJ) | https://arxiv.org/pdf/astro-ph/0106324 | 2026-12-25 | 594e114b06ef262cf5c2a0ddc3ddf7319b6f66713f7de3c1f9be61c5f881f4cf | arXiv e-print (arXiv non-exclusive licence, as the task text says; the document has no licence text of its own): read and cited, not republished | Eqs. 5 to 7: three maximum starburst curves (`k01_maxsb_nii`, `_sii`, `_oi`); model error range of Fig. 16 |
| Kauffmann et al. 2003, The host galaxies of AGN (MNRAS) | https://arxiv.org/pdf/astro-ph/0304239 | 2026-12-25 | c7c842be8aead067457c117247d4b5a20858628cab31e78cbf97a6ab08c10276 | arXiv e-print (arXiv non-exclusive licence, as the task text says; the document has no licence text of its own): read and cited, not republished | Eq. 1: `ka03_sf_nii` |
| Schawinski et al. 2007, Observational evidence for AGN feedback in early-type galaxies (MNRAS) | https://arxiv.org/pdf/0709.3015 | 2026-12-25 | 1ad27e81d9b37b7340eb4500c5cece01e5b78fe8f056d28989bdbc9695a5b6d2 | arXiv e-print (arXiv non-exclusive licence, as the task text says; the document has no licence text of its own): read and cited, not republished | Eq. 1: `schawinski07_nii` |
| Kewley, Groves, Kauffmann & Heckman 2006, The host galaxies and classification of AGN (MNRAS) | https://arxiv.org/pdf/astro-ph/0605681 | 2026-12-25 | e07fa3931349426ec54bb4b33aa9bbcbb477a4085707020b2563c3b4f1371004 | arXiv e-print (arXiv non-exclusive licence, as the task text says; the document has no licence text of its own): read and cited, not republished | Eqs. 1 to 5 and 10 to 11: the scheme of `combined_class`, `ke06_seyfert_liner_sii`, `ke06_seyfert_liner_oi` |
| Sanders et al. 2016, MOSDEF survey: electron density and ISM pressure (ApJ) | https://arxiv.org/pdf/1509.03636 | 2026-12-25 | 056a10fbd3f6e8b8f99d3a06109cde9bf149a3ef22716f1c99bd9862bea915b8 | arXiv e-print (arXiv non-exclusive licence, as the task text says; the document has no licence text of its own): read and cited, not republished | Table 1: `sanders16_sii`, `sanders16_oii` |
| Proxauf, Oettl & Kimeswenger 2014, New diagnostic equations for electron temperature and density (A&A) | https://arxiv.org/pdf/1311.5041 | 2026-12-25 | 137d4f1780103ad61d91859c64fd8ee4bb8e0c4fffedd3e039a07c9c78c17466 | arXiv e-print (arXiv non-exclusive licence, as the task text says; the document has no licence text of its own): read and cited, not republished | Eq. 1: `proxauf14_oiii_temperature` |
| Hopkins, Richards & Hernquist 2007, An observational determination of the bolometric quasar luminosity function | https://arxiv.org/pdf/astro-ph/0605678 | 2026-12-25 | 8b0c90db3883be64833da7da522f50e3d4e1a53890c56bcf40232dcc4a38661b | arXiv e-print (arXiv non-exclusive licence, as the task text says; the document has no licence text of its own): read and cited, not republished | Section 3.2 (the analytic form), Table 3 (the Full column): the set `hopkins2007_full_fit_parameters`; the PLE column is not used |
| Ueda, Akiyama, Hasinger, Miyaji & Watson 2014, Toward the standard population synthesis model of the X-ray background | https://arxiv.org/pdf/1402.1836 | 2026-12-25 | 4996eff1228260d0a24d41ab4b1bba69e7eaa3db42d6b12a5de38017fbbbe39d | arXiv e-print (arXiv non-exclusive licence, as the task text says; the document has no licence text of its own): read and cited, not republished | Eq. 14 to 19, Table 4 (the 2-10 keV row) and its note: the set `ueda2014_parameters` and `xray_lf_per_dex_mpc3` |
| Donley et al. 2012, Identifying luminous AGN in deep surveys: revised IRAC selection criteria | https://arxiv.org/pdf/1201.3899 | 2026-12-25 | 9d8a4aa113346ee17cc3dec1092ce7b9dc4b62047a4934c2ecfbd8a652e55457 | arXiv e-print (arXiv non-exclusive licence, as the task text says; the document has no licence text of its own): read and cited, not republished | Eq. 1 and 2: the set `donley2012_irac_wedge` and `irac_agn_selected` |
| Shen, X. et al. 2020, The bolometric quasar luminosity function at z = 0-7 | https://arxiv.org/pdf/2001.02696 | 2026-12-25 | 0e1ad6675dfd5745b3373d3ac15c180aa6bb01b75d9ac046ae64f63bde121ee0 | arXiv e-print (arXiv non-exclusive licence, as the task text says; the document has no licence text of its own): read and cited, not republished | Eq. 11 to 13: the conventions of the double power law (the form is derived from the definition; no set is built) |
| Page & Carrera 2000, An improved method of constructing binned luminosity functions | https://arxiv.org/pdf/astro-ph/9909434 | 2026-12-25 | 2169e2cf87506c8fd50e832b2174b674a1345867bd08b34fafb0a83dc913bd08 | arXiv e-print (arXiv non-exclusive licence, as the task text says; the document has no licence text of its own): read and cited, not republished | Eq. 5 and 6 (the binned estimate and its error), Eq. 7 (the error of the 1/Va estimate): `binned_density`, `one_over_va_density` |
| https://arxiv.org/pdf/astro-ph/0106324 | 2026-12-25 | 594e114b06ef262cf5c2a0ddc3ddf7319b6f66713f7de3c1f9be61c5f881f4cf | not in this repository |
| https://arxiv.org/pdf/astro-ph/0304239 | 2026-12-25 | c7c842be8aead067457c117247d4b5a20858628cab31e78cbf97a6ab08c10276 | not in this repository |
| https://arxiv.org/pdf/0709.3015 | 2026-12-25 | 1ad27e81d9b37b7340eb4500c5cece01e5b78fe8f056d28989bdbc9695a5b6d2 | not in this repository |
| https://arxiv.org/pdf/astro-ph/0605681 | 2026-12-25 | e07fa3931349426ec54bb4b33aa9bbcbb477a4085707020b2563c3b4f1371004 | not in this repository |
| https://arxiv.org/pdf/1509.03636 | 2026-12-25 | 056a10fbd3f6e8b8f99d3a06109cde9bf149a3ef22716f1c99bd9862bea915b8 | not in this repository |
| https://arxiv.org/pdf/1311.5041 | 2026-12-25 | 137d4f1780103ad61d91859c64fd8ee4bb8e0c4fffedd3e039a07c9c78c17466 | not in this repository |
| https://arxiv.org/pdf/1506.03096 | 2026-12-25 | 13af407ef72fe3c1382f3e6d4274a9ad29f2e60004416495ec9449bffcf81d86 | not in this repository |
| https://arxiv.org/pdf/1702.04507 | 2026-12-25 | 9632cbb4d7383b9e01ff66b3fd72a11c9f1d5712e37c948d5426076de829206b | not in this repository |
| https://arxiv.org/pdf/1610.02057 | 2026-12-25 | 43bb0409ca10ff3cf6a487199238b0b8ae287eaf2b75d1a6b12c5b6742d68c70 | not in this repository |
| https://arxiv.org/pdf/1112.3071 | 2026-12-25 | ac1d12269f93d44b3985fc5be630788310ffb95eefdc7df799eb04d1222a1962 | not in this repository |
| https://arxiv.org/pdf/astro-ph/0605678 | 2026-12-25 | 8b0c90db3883be64833da7da522f50e3d4e1a53890c56bcf40232dcc4a38661b | not in this repository |
| https://arxiv.org/pdf/1402.1836 | 2026-12-25 | 4996eff1228260d0a24d41ab4b1bba69e7eaa3db42d6b12a5de38017fbbbe39d | not in this repository |
| https://arxiv.org/pdf/1201.3899 | 2026-12-25 | 9d8a4aa113346ee17cc3dec1092ce7b9dc4b62047a4934c2ecfbd8a652e55457 | not in this repository |
| https://arxiv.org/pdf/2001.02696 | 2026-12-25 | 0e1ad6675dfd5745b3373d3ac15c180aa6bb01b75d9ac046ae64f63bde121ee0 | not in this repository |
| https://arxiv.org/pdf/astro-ph/9909434 | 2026-12-25 | 2169e2cf87506c8fd50e832b2174b674a1345867bd08b34fafb0a83dc913bd08 | not in this repository |
