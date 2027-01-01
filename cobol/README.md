<!-- user-page -->
# ricemath-agn for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-agn/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-agn/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-agn/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-agn/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-agn/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-agn/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-agn/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-agn/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-agn/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-agn/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-agn/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-agn/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-agn/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-agn/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-agn/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-agn/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-agn/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-agn/blob/main/vb/README.md)

## What it does

This package gives you the functions of the ricemath-agn library in GnuCOBOL. The functions are for the
physics of active galactic nuclei: Eddington limits, black hole masses, bolometric corrections, line
diagnostics, outflows, X-ray and radio relations, and luminosity functions. A COBOL program calls the C
functions of the library directly with `CALL`. Each function that has a form with an uncertainty in the
C library has this form here too.

## Install from the source folder

You need GnuCOBOL 3.2 (`cobc`), a C compiler and Rust (`cargo`). In the source folder do these steps:

```sh
cargo build -p ricemath-agn-capi
cc -c -Icapi/include cobol/support/rm_agn_cobol_support.c -o rm_agn_cobol_support.o
cc -c -Icapi/include cobol/generated/rm_agn_cobol_shim.c -o rm_agn_cobol_shim.o
cobc -x -free -Wall -fstatic-call -I cobol/copy -I cobol/generated your_program.cob \
    rm_agn_cobol_support.o rm_agn_cobol_shim.o target/debug/libricemath_agn_capi.a -lm -ldl -lpthread
```

In your program, put `COPY "rmagn_ws.cpy".` in WORKING-STORAGE SECTION. Put `COPY "rmagn_calls.cpy".`
at the end of PROCEDURE DIVISION, after `STOP RUN`. The copybooks `rmagn_constants.cpy` and
`rmagn_status.cpy` give the names of the constants and of the status codes.

## Example

This program is cobol/examples/example.cob.

```cobol
*> Eddington ratio of a black hole with 1e8 solar masses and a luminosity of 1e46 erg/s.
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "rmagn_status.cpy".
COPY "rmagn_constants.cpy".
COPY "rmagn_ws.cpy".
01 SHOWN PIC X(24).
01 SHOWN-LEN USAGE BINARY-C-LONG UNSIGNED VALUE 24.
01 ARGUMENT-NAME PIC X(64).
01 ARGUMENT-CAP USAGE BINARY-C-LONG UNSIGNED VALUE 64.
01 WHICH-ARGUMENT USAGE BINARY-LONG VALUE 0.
PROCEDURE DIVISION.
MAIN.
    MOVE 1.0E8 TO RM-MASS-MSUN
    PERFORM RM-AGN-EDDINGTON-LUMINOSITY-ERG-S
    CALL "rm_agn_cobol_format_double" USING BY VALUE RM-OUT-VALUE BY REFERENCE SHOWN BY VALUE SHOWN-LEN
    DISPLAY "Eddington luminosity (erg/s): " FUNCTION TRIM(SHOWN)

    MOVE 1.0E46 TO RM-LUMINOSITY-BOL-ERG-S
    PERFORM RM-AGN-EDDINGTON-RATIO
    CALL "rm_agn_cobol_format_double" USING BY VALUE RM-OUT-VALUE BY REFERENCE SHOWN BY VALUE SHOWN-LEN
    DISPLAY "Eddington ratio: " FUNCTION TRIM(SHOWN)

    *> An input that the library refuses: a mass below zero. The program goes on.
    MOVE -1.0 TO RM-MASS-MSUN
    PERFORM RM-AGN-EDDINGTON-RATIO
    IF RM-STATUS NOT = RM-AGN-OK
        CALL "rm_agn_cobol_detail_text" USING BY REFERENCE RM-DETAIL BY VALUE WHICH-ARGUMENT
            BY REFERENCE ARGUMENT-NAME BY VALUE ARGUMENT-CAP
        DISPLAY "Error " RM-DETAIL-KIND " for the argument " FUNCTION TRIM(ARGUMENT-NAME)
    END-IF
    MOVE 0 TO RETURN-CODE
    STOP RUN.

COPY "rmagn_calls.cpy".
```

Output:

```
Eddington luminosity (erg/s): 1.257065187e+46
Eddington ratio: 0.7955036943
Error +0000000010 for the argument mass_msun
```

## How to read an error

Each paragraph sets `RM-STATUS`. The value 0 is success. After an error `RM-DETAIL-KIND` has the same
code, and the helper `rm_agn_cobol_detail_text` gives the name of the argument (`which` = 0) or the
reason (`which` = 1) as text. The codes are in `rmagn_status.cpy`. For example `RM-AGN-OUT-OF-RANGE`
(10) means that an argument is outside the range of the function. The program does not stop: you
decide what to do after the call.

## How to give an uncertainty

A function that has a form with an uncertainty has two more paragraphs in `rmagn_calls.cpy`. The name
of the paragraph ends in `-U` or `-PROPAGATE`. Fill each input as a pair in the items `RM-M-<NAME>`
(`-VALUE` and `-STD-DEV`) for the `-U` form. For the `-PROPAGATE` form, fill the tables `RM-VALUES-E`
and `RM-STD-DEVS-E` (one entry for each input, in the order of the arguments) and, when the inputs are
correlated, the table `RM-CORRELATION-E` (the matrix by rows). The result is in `RM-OUT-UNCERTAIN`:
the value, the standard deviation and a warning kind with the name of the input that caused it. The
rules are the rules of the C library: a standard deviation is not negative; a missing correlation
means no correlation. A `-BUDGET` paragraph gives the parts of the uncertainty in `RM-OUT-BUDGET`.

## Settings

A function that uses a constant of a paper has a paragraph with the ending `-WITH`. It takes the
settings in `RM-SETTINGS`. The paragraph without `-WITH` uses the defaults. These paragraphs work
with the settings:

- `RM-AGN-SETTINGS-DEFAULT` writes the default settings.
- `RM-AGN-SETTINGS-APPLY-YAML` applies the text of a YAML file (section `agn`); read the file with COBOL
  and put the text in `RM-TEXT-YAML`. `RM-AGN-SETTINGS-APPLY-ENV-TEXT` does the same for `.env` text.
- `CALL "rm_agn_cobol_apply_environment"` applies the variables `RICEMATH_AGN_*` of the process.
- `RM-AGN-SETTINGS-SET` and `RM-AGN-SETTINGS-SET-NAMED` change one value or choose a named set.
- `RM-AGN-SETTINGS-YAML` writes the settings as YAML text. `RM-AGN-SETTINGS-INFO` describes one setting
  (key, unit, citation, locator, text); `RM-AGN-SETTINGS-INFO-COUNT` gives the number of settings.

The parser is the one of the C library.

## Functions

Each row is one C function and its paragraph. The inputs are the arguments in order; the unit of an
input is in its name (`mass_msun`, `luminosity_erg_s`, `fwhm_km_s`). A name with `log_` is the log10 of
the quantity. The result is in the item that the row names.

- `RM-AGN-EDDINGTON-LUMINOSITY-ERG-S`: The Eddington luminosity in erg/s of a mass in solar masses (default settings). Inputs: `RM-MASS-MSUN`. Result: `RM-OUT-VALUE`.
- `RM-AGN-EDDINGTON-LUMINOSITY-ERG-S-WITH`: The Eddington luminosity in erg/s of a mass in solar masses, with the settings block. Inputs: `RM-SETTINGS`, `RM-MASS-MSUN`. Result: `RM-OUT-VALUE`.
- `RM-AGN-EDDINGTON-LUMINOSITY-OPACITY-ERG-S`: The Eddington luminosity in erg/s for a given opacity in cm^2/g. Inputs: `RM-MASS-MSUN`, `RM-OPACITY-CM2-G`. Result: `RM-OUT-VALUE`.
- `RM-AGN-EDDINGTON-LUMINOSITY-OPACITY-ERG-S-WITH`: The Eddington luminosity in erg/s for a given opacity in cm^2/g, with the settings block. Inputs: `RM-SETTINGS`, `RM-MASS-MSUN`, `RM-OPACITY-CM2-G`. Result: `RM-OUT-VALUE`.
- `RM-AGN-ELECTRON-SCATTERING-OPACITY-CM2-G`: The electron scattering opacity in cm^2/g of a hydrogen mass fraction. Inputs: `RM-HYDROGEN-MASS-FRACTION`. Result: `RM-OUT-VALUE`.
- `RM-AGN-ELECTRON-SCATTERING-OPACITY-CM2-G-WITH`: The electron scattering opacity in cm^2/g of a hydrogen mass fraction, with the settings block. Inputs: `RM-SETTINGS`, `RM-HYDROGEN-MASS-FRACTION`. Result: `RM-OUT-VALUE`.
- `RM-AGN-EDDINGTON-RATIO`: The Eddington ratio of a bolometric luminosity in erg/s and a mass in solar masses. Inputs: `RM-LUMINOSITY-BOL-ERG-S`, `RM-MASS-MSUN`. Result: `RM-OUT-VALUE`.
- `RM-AGN-EDDINGTON-RATIO-WITH`: The Eddington ratio of a bolometric luminosity in erg/s and a mass in solar masses, with the settings block. Inputs: `RM-SETTINGS`, `RM-LUMINOSITY-BOL-ERG-S`, `RM-MASS-MSUN`. Result: `RM-OUT-VALUE`.
- `RM-AGN-ACCRETION-RATE-MSUN-YR`: The accretion rate in Msun/yr of a bolometric luminosity in erg/s. Inputs: `RM-LUMINOSITY-BOL-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-ACCRETION-RATE-MSUN-YR-WITH`: The accretion rate in Msun/yr of a bolometric luminosity in erg/s, with the settings block. Inputs: `RM-SETTINGS`, `RM-LUMINOSITY-BOL-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-EDDINGTON-ACCRETION-RATE-MSUN-YR`: The Eddington accretion rate in Msun/yr of a mass in solar masses. Inputs: `RM-MASS-MSUN`. Result: `RM-OUT-VALUE`.
- `RM-AGN-EDDINGTON-ACCRETION-RATE-MSUN-YR-WITH`: The Eddington accretion rate in Msun/yr of a mass in solar masses, with the settings block. Inputs: `RM-SETTINGS`, `RM-MASS-MSUN`. Result: `RM-OUT-VALUE`.
- `RM-AGN-SALPETER-TIME-YR`: The Salpeter time in years of an Eddington ratio. Inputs: `RM-EDDINGTON-RATIO`. Result: `RM-OUT-VALUE`.
- `RM-AGN-SALPETER-TIME-YR-WITH`: The Salpeter time in years of an Eddington ratio, with the settings block. Inputs: `RM-SETTINGS`, `RM-EDDINGTON-RATIO`. Result: `RM-OUT-VALUE`.
- `RM-AGN-MASS-AFTER-GROWTH-MSUN`: The mass in solar masses after growth at a constant Eddington ratio for a time in years. Inputs: `RM-MASS-MSUN`, `RM-EDDINGTON-RATIO`, `RM-TIME-YR`. Result: `RM-OUT-VALUE`.
- `RM-AGN-MASS-AFTER-GROWTH-MSUN-WITH`: The mass in solar masses after growth at a constant Eddington ratio, with the settings block. Inputs: `RM-SETTINGS`, `RM-MASS-MSUN`, `RM-EDDINGTON-RATIO`, `RM-TIME-YR`. Result: `RM-OUT-VALUE`.
- `RM-AGN-ACCRETION-RATE-THIN-DISC-MSUN-YR`: The thin disc accretion rate in Msun/yr from the optical luminosity in erg/s, the mass in solar masses and the cosine of the inclination. Inputs: `RM-LUMINOSITY-OPT-ERG-S`, `RM-MASS-MSUN`, `RM-COS-INCLINATION`. Result: `RM-OUT-VALUE`.
- `RM-AGN-ACCRETION-RATE-THIN-DISC-MSUN-YR-WITH`: The thin disc accretion rate in Msun/yr, with the settings block. Inputs: `RM-SETTINGS`, `RM-LUMINOSITY-OPT-ERG-S`, `RM-MASS-MSUN`, `RM-COS-INCLINATION`. Result: `RM-OUT-VALUE`.
- `RM-AGN-DIMENSIONLESS-ACCRETION-RATE-THIN-DISC`: The dimensionless thin disc accretion rate from the luminosity at 5100 Angstrom in erg/s. Inputs: `RM-LUMINOSITY-5100-ERG-S`, `RM-MASS-MSUN`, `RM-COS-INCLINATION`. Result: `RM-OUT-VALUE`.
- `RM-AGN-DIMENSIONLESS-ACCRETION-RATE-THIN-DISC-WITH`: The dimensionless thin disc accretion rate, with the settings block. Inputs: `RM-SETTINGS`, `RM-LUMINOSITY-5100-ERG-S`, `RM-MASS-MSUN`, `RM-COS-INCLINATION`. Result: `RM-OUT-VALUE`.
- `RM-AGN-REST-FRAME-LAG-DAYS`: The rest frame lag in days of an observed lag in days at a redshift. Inputs: `RM-LAG-OBSERVED-DAYS`, `RM-REDSHIFT`. Result: `RM-OUT-VALUE`.
- `RM-AGN-VIRIAL-PRODUCT-MSUN`: The virial product in solar masses of a lag in days and a line width in km/s. Inputs: `RM-LAG-DAYS`, `RM-LINE-WIDTH-KM-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-VIRIAL-PRODUCT-MSUN-WITH`: The virial product in solar masses, with the settings block. Inputs: `RM-SETTINGS`, `RM-LAG-DAYS`, `RM-LINE-WIDTH-KM-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-REVERBERATION-LOG-MASS-MSUN`: The log mass in solar masses from a lag; 'width_kind' is 'RM_AGN_WIDTH_*'. Inputs: `RM-WIDTH-KIND`, `RM-LAG-DAYS`, `RM-LINE-WIDTH-KM-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-REVERBERATION-LOG-MASS-MSUN-WITH`: The log mass in solar masses from a lag, with the settings block; 'width_kind' is 'RM_AGN_WIDTH_*'. Inputs: `RM-SETTINGS`, `RM-WIDTH-KIND`, `RM-LAG-DAYS`, `RM-LINE-WIDTH-KM-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-SINGLE-EPOCH-LOG-MASS-MSUN`: The single epoch log mass in solar masses of a line ('RM_AGN_LINE_*'), a width in km/s and a luminosity in erg/s. Inputs: `RM-LINE`, `RM-LINE-WIDTH-KM-S`, `RM-LUMINOSITY-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-SINGLE-EPOCH-LOG-MASS-MSUN-WITH`: The single epoch log mass in solar masses, with the settings block. Inputs: `RM-SETTINGS`, `RM-LINE`, `RM-LINE-WIDTH-KM-S`, `RM-LUMINOSITY-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-HBETA-LOG-RADIUS-LIGHT-DAYS`: The log radius in light days of the H-beta region from the luminosity at 5100 Angstrom in erg/s. Inputs: `RM-LUMINOSITY-5100-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-HBETA-LOG-RADIUS-LIGHT-DAYS-WITH`: The log radius in light days of the H-beta region, with the settings block. Inputs: `RM-SETTINGS`, `RM-LUMINOSITY-5100-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-XRAY-BOLOMETRIC-CORRECTION`: The X-ray bolometric correction of a bolometric luminosity in erg/s. Inputs: `RM-LUMINOSITY-BOL-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-XRAY-BOLOMETRIC-CORRECTION-WITH`: The X-ray bolometric correction, with the settings block. Inputs: `RM-SETTINGS`, `RM-LUMINOSITY-BOL-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-BOLOMETRIC-LUMINOSITY-XRAY-ERG-S`: The bolometric luminosity in erg/s from the 2-10 keV luminosity in erg/s. Inputs: `RM-LUMINOSITY-2-10-KEV-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-BOLOMETRIC-LUMINOSITY-XRAY-ERG-S-WITH`: The bolometric luminosity in erg/s from the 2-10 keV luminosity, with the settings block. Inputs: `RM-SETTINGS`, `RM-LUMINOSITY-2-10-KEV-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-ALPHA-OX`: The optical to X-ray spectral index from the luminosities at 2500 Angstrom and 2 keV in erg/s/Hz. Inputs: `RM-LUMINOSITY-2500-ERG-S-HZ`, `RM-LUMINOSITY-2-KEV-ERG-S-HZ`. Result: `RM-OUT-VALUE`.
- `RM-AGN-ALPHA-OX-WITH`: The optical to X-ray spectral index, with the settings block. Inputs: `RM-SETTINGS`, `RM-LUMINOSITY-2500-ERG-S-HZ`, `RM-LUMINOSITY-2-KEV-ERG-S-HZ`. Result: `RM-OUT-VALUE`.
- `RM-AGN-BOLOMETRIC-LUMINOSITY-CONTINUUM-ERG-S`: The bolometric luminosity in erg/s from 'lambda L_lambda' of a band ('RM_AGN_BAND_*'). Inputs: `RM-BAND`, `RM-LUMINOSITY-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-BOLOMETRIC-LUMINOSITY-CONTINUUM-ERG-S-WITH`: The bolometric luminosity in erg/s from 'lambda L_lambda' of a band, with the settings block. Inputs: `RM-SETTINGS`, `RM-BAND`, `RM-LUMINOSITY-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-LOG-LUMINOSITY-2-KEV-ERG-S-HZ`: The log luminosity at 2 keV in erg/s/Hz from the log luminosity at 2500 Angstrom. Inputs: `RM-LOG-LUMINOSITY-2500-ERG-S-HZ`. Result: `RM-OUT-VALUE`.
- `RM-AGN-LOG-LUMINOSITY-2-KEV-ERG-S-HZ-WITH`: The log luminosity at 2 keV in erg/s/Hz, with the settings block. Inputs: `RM-SETTINGS`, `RM-LOG-LUMINOSITY-2500-ERG-S-HZ`. Result: `RM-OUT-VALUE`.
- `RM-AGN-ALPHA-OX-EXPECTED`: The expected optical to X-ray index from the log luminosity at 2500 Angstrom. Inputs: `RM-LOG-LUMINOSITY-2500-ERG-S-HZ`. Result: `RM-OUT-VALUE`.
- `RM-AGN-ALPHA-OX-EXPECTED-WITH`: The expected optical to X-ray index, with the settings block. Inputs: `RM-SETTINGS`, `RM-LOG-LUMINOSITY-2500-ERG-S-HZ`. Result: `RM-OUT-VALUE`.
- `RM-AGN-POWER-LAW-BAND-RATIO`: The ratio of the power law flux in a target band to that in a source band (energies in keV). Inputs: `RM-PHOTON-INDEX`, `RM-FROM-LOW-KEV`, `RM-FROM-HIGH-KEV`, `RM-TO-LOW-KEV`, `RM-TO-HIGH-KEV`. Result: `RM-OUT-VALUE`.
- `RM-AGN-XRAY-LUMINOSITY-ERG-S`: The 2-10 keV luminosity in erg/s from a flux in erg/s/cm^2, a distance in Mpc, a redshift and a photon index. Inputs: `RM-FLUX-ERG-S-CM2`, `RM-LUMINOSITY-DISTANCE-MPC`, `RM-REDSHIFT`, `RM-PHOTON-INDEX`. Result: `RM-OUT-VALUE`.
- `RM-AGN-XRAY-LUMINOSITY-ERG-S-WITH`: The 2-10 keV luminosity in erg/s, with the settings block. Inputs: `RM-SETTINGS`, `RM-FLUX-ERG-S-CM2`, `RM-LUMINOSITY-DISTANCE-MPC`, `RM-REDSHIFT`, `RM-PHOTON-INDEX`. Result: `RM-OUT-VALUE`.
- `RM-AGN-LOG-LUMINOSITY-2-10-KEV-FROM-MIR-ERG-S`: The log 2-10 keV luminosity in erg/s from the log luminosity at 12 um in erg/s. Inputs: `RM-LOG-LUMINOSITY-12UM-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-LOG-LUMINOSITY-2-10-KEV-FROM-MIR-ERG-S-WITH`: The log 2-10 keV luminosity in erg/s from the log luminosity at 12 um, with the settings block. Inputs: `RM-SETTINGS`, `RM-LOG-LUMINOSITY-12UM-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-RADIO-LUMINOSITY-W-HZ`: The radio luminosity in W/Hz from a flux density in Jy, a distance in Mpc, a redshift and a spectral index. Inputs: `RM-FLUX-DENSITY-JY`, `RM-LUMINOSITY-DISTANCE-MPC`, `RM-REDSHIFT`, `RM-SPECTRAL-INDEX`. Result: `RM-OUT-VALUE`.
- `RM-AGN-RADIO-LUMINOSITY-W-HZ-WITH`: The radio luminosity in W/Hz, with the settings block. Inputs: `RM-SETTINGS`, `RM-FLUX-DENSITY-JY`, `RM-LUMINOSITY-DISTANCE-MPC`, `RM-REDSHIFT`, `RM-SPECTRAL-INDEX`. Result: `RM-OUT-VALUE`.
- `RM-AGN-RADIO-LOUDNESS`: The radio loudness from the radio flux density in Jy at a frequency in GHz and the flux density at 2500 Angstrom in Jy. Inputs: `RM-FLUX-DENSITY-RADIO-JY`, `RM-FREQUENCY-GHZ`, `RM-REDSHIFT`, `RM-SPECTRAL-INDEX`, `RM-FLUX-DENSITY-2500-JY`. Result: `RM-OUT-VALUE`.
- `RM-AGN-RADIO-LOUDNESS-WITH`: The radio loudness, with the settings block. Inputs: `RM-SETTINGS`, `RM-FLUX-DENSITY-RADIO-JY`, `RM-FREQUENCY-GHZ`, `RM-REDSHIFT`, `RM-SPECTRAL-INDEX`, `RM-FLUX-DENSITY-2500-JY`. Result: `RM-OUT-VALUE`.
- `RM-AGN-LOG-RADIO-CORE-LUMINOSITY-ERG-S`: The log radio core luminosity in erg/s from the log 2-10 keV luminosity in erg/s and the log mass in solar masses. Inputs: `RM-LOG-LUMINOSITY-2-10-KEV-ERG-S`, `RM-LOG-MASS-MSUN`. Result: `RM-OUT-VALUE`.
- `RM-AGN-LOG-RADIO-CORE-LUMINOSITY-ERG-S-WITH`: The log radio core luminosity in erg/s, with the settings block. Inputs: `RM-SETTINGS`, `RM-LOG-LUMINOSITY-2-10-KEV-ERG-S`, `RM-LOG-MASS-MSUN`. Result: `RM-OUT-VALUE`.
- `RM-AGN-LOG-MASS-MSUN-FROM-FUNDAMENTAL-PLANE`: The log mass in solar masses from the fundamental plane. Inputs: `RM-LOG-RADIO-CORE-LUMINOSITY-ERG-S`, `RM-LOG-LUMINOSITY-2-10-KEV-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-LOG-MASS-MSUN-FROM-FUNDAMENTAL-PLANE-WITH`: The log mass in solar masses from the fundamental plane, with the settings block. Inputs: `RM-SETTINGS`, `RM-LOG-RADIO-CORE-LUMINOSITY-ERG-S`, `RM-LOG-LUMINOSITY-2-10-KEV-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-VIRIAL-LOG-MASS-MSUN`: The log mass in solar masses of a virial set (key, for example 'vp06_hbeta_fwhm_l5100'), a line width in km/s and a luminosity in erg/s. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-LINE-WIDTH-KM-S`, `RM-LUMINOSITY-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-RADIUS-LUMINOSITY-LOG-RADIUS-LIGHT-DAYS`: The log radius in light days of a radius-luminosity set (key, for example 'bentz13_rl_all') and a luminosity in erg/s. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-LUMINOSITY-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-BOLOMETRIC-LUMINOSITY-CONSTANT-ERG-S`: The bolometric luminosity in erg/s with a constant correction set (key, for example 'heckman04_oiii'). Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-LUMINOSITY-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-BOLOMETRIC-LUMINOSITY-POWER-LAW-ERG-S`: The bolometric luminosity in erg/s with a power law correction set (key, for example 'netzer19_5100'). Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-LUMINOSITY-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-LOG-CAVITY-POWER-ERG-S`: The log cavity power in erg/s of a log linear set (key 'cavagnolo10_14' or 'cavagnolo10_200_400') and a log radio luminosity in erg/s. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-LOG-RADIO-LUMINOSITY-ERG-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-LOG-MASS-MSUN-FROM-VELOCITY-DISPERSION`: The log mass in solar masses from the velocity dispersion in km/s (default relation). Inputs: `RM-VELOCITY-DISPERSION-KM-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-LOG-MASS-MSUN-FROM-BULGE-MASS`: The log mass in solar masses from the bulge mass in solar masses (default relation). Inputs: `RM-BULGE-MASS-MSUN`. Result: `RM-OUT-VALUE`.
- `RM-AGN-LOG-MASS-MSUN-FROM-BULGE-LUMINOSITY-K`: The log mass in solar masses from the K band bulge luminosity in solar luminosities (default relation). Inputs: `RM-BULGE-LUMINOSITY-K-LSUN`. Result: `RM-OUT-VALUE`.
- `RM-AGN-LOG-MASS-MSUN-FROM-BULGE-LUMINOSITY-V`: The log mass in solar masses from the V band bulge luminosity in solar luminosities (default relation). Inputs: `RM-BULGE-LUMINOSITY-V-LSUN`. Result: `RM-OUT-VALUE`.
- `RM-AGN-LOG-MASS-MSUN-FROM-STELLAR-MASS`: The log mass in solar masses from the stellar mass in solar masses (default relation). Inputs: `RM-STELLAR-MASS-MSUN`. Result: `RM-OUT-VALUE`.
- `RM-AGN-SPHERE-OF-INFLUENCE-RADIUS-PC`: The radius in pc of the sphere of influence of a mass in solar masses and a dispersion in km/s. Inputs: `RM-MASS-MSUN`, `RM-VELOCITY-DISPERSION-KM-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-SPHERE-OF-INFLUENCE-RADIUS-PC-WITH`: The radius in pc of the sphere of influence, with the settings block. Inputs: `RM-SETTINGS`, `RM-MASS-MSUN`, `RM-VELOCITY-DISPERSION-KM-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-SPHERE-OF-INFLUENCE-ANGLE-ARCSEC`: The angle in arcsec of the sphere of influence at a distance in Mpc. Inputs: `RM-MASS-MSUN`, `RM-VELOCITY-DISPERSION-KM-S`, `RM-DISTANCE-MPC`. Result: `RM-OUT-VALUE`.
- `RM-AGN-SPHERE-OF-INFLUENCE-ANGLE-ARCSEC-WITH`: The angle in arcsec of the sphere of influence, with the settings block. Inputs: `RM-SETTINGS`, `RM-MASS-MSUN`, `RM-VELOCITY-DISPERSION-KM-S`, `RM-DISTANCE-MPC`. Result: `RM-OUT-VALUE`.
- `RM-AGN-HOST-LOG-MASS-MSUN`: The log mass in solar masses of a host scaling set (key, for example 'kh13_msigma') and the host property in the unit of the set. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-HOST-PROPERTY`. Result: `RM-OUT-VALUE`.
- `RM-AGN-DEMARCATION-LOG-RATIO`: The log line ratio 'y' on a demarcation curve (key, for example 'ka03_sf_nii') at 'log_x'. Inputs: `RM-TEXT-CURVE-KEY`, `RM-CURVE-KEY-LEN`, `RM-LOG-X`. Result: `RM-OUT-VALUE`.
- `RM-AGN-DEMARCATION-EXCESS-DEX`: The excess in dex of a point above a demarcation curve (key, for example 'ka03_sf_nii'). Inputs: `RM-TEXT-CURVE-KEY`, `RM-CURVE-KEY-LEN`, `RM-LOG-X`, `RM-LOG-Y`. Result: `RM-OUT-VALUE`.
- `RM-AGN-NII-CLASS`: The class ('RM_AGN_CLASS_*') in the [N II] diagram. Inputs: `RM-LOG-NII-HA`, `RM-LOG-OIII-HB`. Result: `RM-OUT-VALUE-INT`.
- `RM-AGN-NII-CLASS-WITH`: The class ('RM_AGN_CLASS_*') in the [N II] diagram, with the settings block. Inputs: `RM-SETTINGS`, `RM-LOG-NII-HA`, `RM-LOG-OIII-HB`. Result: `RM-OUT-VALUE-INT`.
- `RM-AGN-SII-CLASS`: The class ('RM_AGN_CLASS_*') in the [S II] diagram. Inputs: `RM-LOG-SII-HA`, `RM-LOG-OIII-HB`. Result: `RM-OUT-VALUE-INT`.
- `RM-AGN-SII-CLASS-WITH`: The class ('RM_AGN_CLASS_*') in the [S II] diagram, with the settings block. Inputs: `RM-SETTINGS`, `RM-LOG-SII-HA`, `RM-LOG-OIII-HB`. Result: `RM-OUT-VALUE-INT`.
- `RM-AGN-OI-CLASS`: The class ('RM_AGN_CLASS_*') in the [O I] diagram. Inputs: `RM-LOG-OI-HA`, `RM-LOG-OIII-HB`. Result: `RM-OUT-VALUE-INT`.
- `RM-AGN-OI-CLASS-WITH`: The class ('RM_AGN_CLASS_*') in the [O I] diagram, with the settings block. Inputs: `RM-SETTINGS`, `RM-LOG-OI-HA`, `RM-LOG-OIII-HB`. Result: `RM-OUT-VALUE-INT`.
- `RM-AGN-COMBINED-CLASS`: The class ('RM_AGN_CLASS_*') of the three diagrams together. Inputs: `RM-LOG-NII-HA`, `RM-LOG-SII-HA`, `RM-LOG-OI-HA`, `RM-LOG-OIII-HB`. Result: `RM-OUT-VALUE-INT`.
- `RM-AGN-COMBINED-CLASS-WITH`: The class ('RM_AGN_CLASS_*') of the three diagrams together, with the settings block. Inputs: `RM-SETTINGS`, `RM-LOG-NII-HA`, `RM-LOG-SII-HA`, `RM-LOG-OI-HA`, `RM-LOG-OIII-HB`. Result: `RM-OUT-VALUE-INT`.
- `RM-AGN-ELECTRON-DENSITY-CM3`: The electron density in cm^-3 of a doublet ('RM_AGN_DOUBLET_*') and its line ratio. Inputs: `RM-DOUBLET`, `RM-RATIO`. Result: `RM-OUT-VALUE`.
- `RM-AGN-ELECTRON-DENSITY-CM3-WITH`: The electron density in cm^-3 of a doublet and its line ratio, with the settings block. Inputs: `RM-SETTINGS`, `RM-DOUBLET`, `RM-RATIO`. Result: `RM-OUT-VALUE`.
- `RM-AGN-ELECTRON-TEMPERATURE-OIII-K`: The [O III] electron temperature in K of the line ratio. Inputs: `RM-RATIO`. Result: `RM-OUT-VALUE`.
- `RM-AGN-ELECTRON-TEMPERATURE-OIII-K-WITH`: The [O III] electron temperature in K of the line ratio, with the settings block. Inputs: `RM-SETTINGS`, `RM-RATIO`. Result: `RM-OUT-VALUE`.
- `RM-AGN-OUTFLOW-MAX-VELOCITY-KM-S`: The maximum outflow velocity in km/s of a shift and a width in km/s. Inputs: `RM-VELOCITY-SHIFT-KM-S`, `RM-SIGMA-KM-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-OUTFLOW-MAX-VELOCITY-KM-S-WITH`: The maximum outflow velocity in km/s, with the settings block. Inputs: `RM-SETTINGS`, `RM-VELOCITY-SHIFT-KM-S`, `RM-SIGMA-KM-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-IONISED-GAS-MASS-BALMER-MSUN`: The ionised gas mass in solar masses from a Balmer line ('RM_AGN_GAS_LINE_*'), a luminosity in erg/s and a density in cm^-3. Inputs: `RM-LINE`, `RM-LUMINOSITY-ERG-S`, `RM-DENSITY-CM3`. Result: `RM-OUT-VALUE`.
- `RM-AGN-IONISED-GAS-MASS-BALMER-MSUN-WITH`: The ionised gas mass in solar masses from a Balmer line, with the settings block. Inputs: `RM-SETTINGS`, `RM-LINE`, `RM-LUMINOSITY-ERG-S`, `RM-DENSITY-CM3`. Result: `RM-OUT-VALUE`.
- `RM-AGN-IONISED-GAS-MASS-OIII-MSUN`: The ionised gas mass in solar masses from [O III], a luminosity in erg/s, a density in cm^-3 and the log oxygen abundance to solar. Inputs: `RM-LUMINOSITY-ERG-S`, `RM-DENSITY-CM3`, `RM-LOG-OXYGEN-TO-SOLAR`. Result: `RM-OUT-VALUE`.
- `RM-AGN-IONISED-GAS-MASS-OIII-MSUN-WITH`: The ionised gas mass in solar masses from [O III], with the settings block. Inputs: `RM-SETTINGS`, `RM-LUMINOSITY-ERG-S`, `RM-DENSITY-CM3`, `RM-LOG-OXYGEN-TO-SOLAR`. Result: `RM-OUT-VALUE`.
- `RM-AGN-MASS-OUTFLOW-RATE-MSUN-YR`: The mass outflow rate in Msun/yr of a mass in solar masses, a velocity in km/s and a radius in kpc. Inputs: `RM-MASS-MSUN`, `RM-VELOCITY-KM-S`, `RM-RADIUS-KPC`. Result: `RM-OUT-VALUE`.
- `RM-AGN-MASS-OUTFLOW-RATE-MSUN-YR-WITH`: The mass outflow rate in Msun/yr, with the settings block. Inputs: `RM-SETTINGS`, `RM-MASS-MSUN`, `RM-VELOCITY-KM-S`, `RM-RADIUS-KPC`. Result: `RM-OUT-VALUE`.
- `RM-AGN-OUTFLOW-KINETIC-POWER-ERG-S`: The kinetic power in erg/s of an outflow of a rate in Msun/yr, a velocity and a width in km/s. Inputs: `RM-MASS-RATE-MSUN-YR`, `RM-VELOCITY-KM-S`, `RM-SIGMA-KM-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-OUTFLOW-KINETIC-POWER-ERG-S-WITH`: The kinetic power in erg/s of an outflow, with the settings block. Inputs: `RM-SETTINGS`, `RM-MASS-RATE-MSUN-YR`, `RM-VELOCITY-KM-S`, `RM-SIGMA-KM-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-OUTFLOW-MOMENTUM-RATE-DYN`: The momentum rate in dyn of an outflow of a rate in Msun/yr and a velocity in km/s. Inputs: `RM-MASS-RATE-MSUN-YR`, `RM-VELOCITY-KM-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-OUTFLOW-MOMENTUM-RATE-DYN-WITH`: The momentum rate in dyn of an outflow, with the settings block. Inputs: `RM-SETTINGS`, `RM-MASS-RATE-MSUN-YR`, `RM-VELOCITY-KM-S`. Result: `RM-OUT-VALUE`.
- `RM-AGN-PROFILE-VELOCITIES`: The velocities of a profile: the velocity grid in km/s and the flux on it (two lengths; Rust checks that they agree). Inputs: `RM-VELOCITY-KM-S-TABLE`, `RM-VELOCITY-LEN`, `RM-FLUX-TABLE`, `RM-FLUX-LEN`. Result: `RM-OUT-VELOCITIES`.
- `RM-AGN-GAUSSIAN-SUM-VELOCITIES`: The velocities of a sum of Gaussian components (at most 'RM_AGN_MAX_COMPONENTS'; more gives 'RM_AGN_OUT_OF_RANGE'). Inputs: `RM-COMPONENTS`, `RM-COMPONENTS-LEN`. Result: `RM-OUT-VELOCITIES`.
- `RM-AGN-DOUBLE-POWER-LAW-PER-DEX`: The double power law per dex of the log luminosity. Inputs: `RM-LOG-LUMINOSITY`, `RM-LOG-LUMINOSITY-STAR`, `RM-PHI-STAR`, `RM-GAMMA-1`, `RM-GAMMA-2`. Result: `RM-OUT-VALUE`.
- `RM-AGN-DOUBLE-POWER-LAW-PER-MAG`: The double power law per magnitude of the absolute magnitude. Inputs: `RM-ABSOLUTE-MAGNITUDE`, `RM-MAGNITUDE-STAR`, `RM-PHI-STAR-PER-MAG`, `RM-ALPHA`, `RM-BETA`. Result: `RM-OUT-VALUE`.
- `RM-AGN-BOLOMETRIC-LF-PER-DEX-MPC3`: The bolometric luminosity function per dex per Mpc^3 of a log luminosity in erg/s and a redshift. Inputs: `RM-LOG-LUMINOSITY-BOL-ERG-S`, `RM-REDSHIFT`. Result: `RM-OUT-VALUE`.
- `RM-AGN-BOLOMETRIC-LF-PER-DEX-MPC3-WITH`: The bolometric luminosity function per dex per Mpc^3, with the settings block. Inputs: `RM-SETTINGS`, `RM-LOG-LUMINOSITY-BOL-ERG-S`, `RM-REDSHIFT`. Result: `RM-OUT-VALUE`.
- `RM-AGN-XRAY-LF-PER-DEX-MPC3`: The X-ray luminosity function per dex per Mpc^3 of a log 2-10 keV luminosity in erg/s and a redshift. Inputs: `RM-LOG-LUMINOSITY-2-10-KEV-ERG-S`, `RM-REDSHIFT`. Result: `RM-OUT-VALUE`.
- `RM-AGN-XRAY-LF-PER-DEX-MPC3-WITH`: The X-ray luminosity function per dex per Mpc^3, with the settings block. Inputs: `RM-SETTINGS`, `RM-LOG-LUMINOSITY-2-10-KEV-ERG-S`, `RM-REDSHIFT`. Result: `RM-OUT-VALUE`.
- `RM-AGN-IRAC-AGN-SELECTED`: 1 when the four IRAC flux densities pass the AGN selection, else 0. Inputs: `RM-FLUX-DENSITY-CH1`, `RM-FLUX-DENSITY-CH2`, `RM-FLUX-DENSITY-CH3`, `RM-FLUX-DENSITY-CH4`. Result: `RM-OUT-VALUE-INT`.
- `RM-AGN-IRAC-AGN-SELECTED-WITH`: 1 when the four IRAC flux densities pass the AGN selection, else 0, with the settings block. Inputs: `RM-SETTINGS`, `RM-FLUX-DENSITY-CH1`, `RM-FLUX-DENSITY-CH2`, `RM-FLUX-DENSITY-CH3`, `RM-FLUX-DENSITY-CH4`. Result: `RM-OUT-VALUE-INT`.
- `RM-AGN-DOUBLE-POWER-LAW-MAG-PARAMETERS`: The parameters of the magnitude form from those of the dex form. Inputs: `RM-PHI-STAR-PER-DEX`, `RM-GAMMA-1`, `RM-GAMMA-2`. Result: `RM-OUT-MAG-PARAMETERS`.
- `RM-AGN-ONE-OVER-VA-DENSITY`: The 1/Vmax density of the accessible volumes in Mpc^3 of the sources of a bin and the bin width. Inputs: `RM-ACCESSIBLE-VOLUMES-MPC3-TABLE`, `RM-VOLUMES-LEN`, `RM-BIN-WIDTH`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-BINNED-DENSITY`: The density of a count in a bin from the nodes and the accessible volumes in Mpc^3. Inputs: `RM-COUNT`, `RM-NODES-TABLE`, `RM-NODES-LEN`, `RM-ACCESSIBLE-VOLUMES-MPC3-TABLE`, `RM-VOLUMES-LEN`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-BOLOMETRIC-LUMINOSITY-CONSTANT-ERG-S-U`: The 'u' form of 'bolometric_luminosity_constant_erg_s' (bolometric), with the standard deviation and the warning. The first argument is a calibration set, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-M-LUMINOSITY-ERG-S`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-BOLOMETRIC-LUMINOSITY-CONSTANT-ERG-S-PROPAGATE`: The 'propagate' form of 'bolometric_luminosity_constant_erg_s' (bolometric), with the gradient; the correlation matrix is row by row, null for none. The first argument is a calibration set, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-BOLOMETRIC-LUMINOSITY-CONSTANT-ERG-S-BUDGET`: The 'budget' form of 'bolometric_luminosity_constant_erg_s' (bolometric), with the three parts of the uncertainty. The first argument is a calibration set, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-M-LUMINOSITY-ERG-S`. Result: `RM-OUT-BUDGET`.
- `RM-AGN-BOLOMETRIC-LUMINOSITY-POWER-LAW-ERG-S-U`: The 'u' form of 'bolometric_luminosity_power_law_erg_s' (bolometric), with the standard deviation and the warning. The first argument is a calibration set, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-M-LUMINOSITY-ERG-S`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-BOLOMETRIC-LUMINOSITY-POWER-LAW-ERG-S-PROPAGATE`: The 'propagate' form of 'bolometric_luminosity_power_law_erg_s' (bolometric), with the gradient; the correlation matrix is row by row, null for none. The first argument is a calibration set, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-XRAY-BOLOMETRIC-CORRECTION-U`: The 'u' form of 'xray_bolometric_correction' (bolometric), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-LUMINOSITY-BOL-ERG-S`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-XRAY-BOLOMETRIC-CORRECTION-PROPAGATE`: The 'propagate' form of 'xray_bolometric_correction' (bolometric), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-XRAY-BOLOMETRIC-CORRECTION-BUDGET`: The 'budget' form of 'xray_bolometric_correction' (bolometric), with the three parts of the uncertainty. Inputs: `RM-SETTINGS`, `RM-M-LUMINOSITY-BOL-ERG-S`. Result: `RM-OUT-BUDGET`.
- `RM-AGN-BOLOMETRIC-LUMINOSITY-XRAY-ERG-S-U`: The 'u' form of 'bolometric_luminosity_xray_erg_s' (bolometric), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-LUMINOSITY-2-10-KEV-ERG-S`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-BOLOMETRIC-LUMINOSITY-XRAY-ERG-S-PROPAGATE`: The 'propagate' form of 'bolometric_luminosity_xray_erg_s' (bolometric), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-BOLOMETRIC-LUMINOSITY-XRAY-ERG-S-BUDGET`: The 'budget' form of 'bolometric_luminosity_xray_erg_s' (bolometric), with the three parts of the uncertainty. Inputs: `RM-SETTINGS`, `RM-M-LUMINOSITY-2-10-KEV-ERG-S`. Result: `RM-OUT-BUDGET`.
- `RM-AGN-ALPHA-OX-U`: The 'u' form of 'alpha_ox' (bolometric), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-LUMINOSITY-2500-ERG-S-HZ`, `RM-M-LUMINOSITY-2-KEV-ERG-S-HZ`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-ALPHA-OX-PROPAGATE`: The 'propagate' form of 'alpha_ox' (bolometric), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-BOLOMETRIC-LUMINOSITY-CONTINUUM-ERG-S-U`: The 'u' form of 'bolometric_luminosity_continuum_erg_s' (bolometric), with the standard deviation and the warning. Enums: 'band' is 'RM_AGN_BAND_*'. Inputs: `RM-SETTINGS`, `RM-BAND`, `RM-M-LUMINOSITY-ERG-S`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-BOLOMETRIC-LUMINOSITY-CONTINUUM-ERG-S-PROPAGATE`: The 'propagate' form of 'bolometric_luminosity_continuum_erg_s' (bolometric), with the gradient; the correlation matrix is row by row, null for none. Enums: 'band' is 'RM_AGN_BAND_*'. Inputs: `RM-SETTINGS`, `RM-BAND`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-LOG-LUMINOSITY-2-KEV-ERG-S-HZ-U`: The 'u' form of 'log_luminosity_2_kev_erg_s_hz' (bolometric), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-X`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-LOG-LUMINOSITY-2-KEV-ERG-S-HZ-PROPAGATE`: The 'propagate' form of 'log_luminosity_2_kev_erg_s_hz' (bolometric), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-LOG-LUMINOSITY-2-KEV-ERG-S-HZ-BUDGET`: The 'budget' form of 'log_luminosity_2_kev_erg_s_hz' (bolometric), with the three parts of the uncertainty. Inputs: `RM-SETTINGS`, `RM-M-X`. Result: `RM-OUT-BUDGET`.
- `RM-AGN-ALPHA-OX-EXPECTED-U`: The 'u' form of 'alpha_ox_expected' (bolometric), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-X`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-ALPHA-OX-EXPECTED-PROPAGATE`: The 'propagate' form of 'alpha_ox_expected' (bolometric), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-DEMARCATION-LOG-RATIO-U`: The 'u' form of 'demarcation_log_ratio' (diagnostics), with the standard deviation and the warning. The first argument is a demarcation curve, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-M-LOG-X`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-DEMARCATION-LOG-RATIO-PROPAGATE`: The 'propagate' form of 'demarcation_log_ratio' (diagnostics), with the gradient; the correlation matrix is row by row, null for none. The first argument is a demarcation curve, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-DEMARCATION-EXCESS-DEX-U`: The 'u' form of 'demarcation_excess_dex' (diagnostics), with the standard deviation and the warning. The first argument is a demarcation curve, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-M-LOG-X`, `RM-M-LOG-Y`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-DEMARCATION-EXCESS-DEX-PROPAGATE`: The 'propagate' form of 'demarcation_excess_dex' (diagnostics), with the gradient; the correlation matrix is row by row, null for none. The first argument is a demarcation curve, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-ELECTRON-DENSITY-CM3-U`: The 'u' form of 'electron_density_cm3' (diagnostics), with the standard deviation and the warning. Enums: 'doublet' is 'RM_AGN_DOUBLET_*'. Inputs: `RM-SETTINGS`, `RM-DOUBLET`, `RM-M-RATIO`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-ELECTRON-DENSITY-CM3-PROPAGATE`: The 'propagate' form of 'electron_density_cm3' (diagnostics), with the gradient; the correlation matrix is row by row, null for none. Enums: 'doublet' is 'RM_AGN_DOUBLET_*'. Inputs: `RM-SETTINGS`, `RM-DOUBLET`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-ELECTRON-TEMPERATURE-OIII-K-U`: The 'u' form of 'electron_temperature_oiii_k' (diagnostics), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-RATIO`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-ELECTRON-TEMPERATURE-OIII-K-PROPAGATE`: The 'propagate' form of 'electron_temperature_oiii_k' (diagnostics), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-EDDINGTON-LUMINOSITY-ERG-S-U`: The 'u' form of 'eddington_luminosity_erg_s' (eddington), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-MASS-MSUN`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-EDDINGTON-LUMINOSITY-ERG-S-PROPAGATE`: The 'propagate' form of 'eddington_luminosity_erg_s' (eddington), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-EDDINGTON-LUMINOSITY-OPACITY-ERG-S-U`: The 'u' form of 'eddington_luminosity_opacity_erg_s' (eddington), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-MASS-MSUN`, `RM-M-OPACITY-CM2-G`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-EDDINGTON-LUMINOSITY-OPACITY-ERG-S-PROPAGATE`: The 'propagate' form of 'eddington_luminosity_opacity_erg_s' (eddington), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-ELECTRON-SCATTERING-OPACITY-CM2-G-U`: The 'u' form of 'electron_scattering_opacity_cm2_g' (eddington), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-HYDROGEN-MASS-FRACTION`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-ELECTRON-SCATTERING-OPACITY-CM2-G-PROPAGATE`: The 'propagate' form of 'electron_scattering_opacity_cm2_g' (eddington), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-EDDINGTON-RATIO-U`: The 'u' form of 'eddington_ratio' (eddington), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-LUMINOSITY-BOL-ERG-S`, `RM-M-MASS-MSUN`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-EDDINGTON-RATIO-PROPAGATE`: The 'propagate' form of 'eddington_ratio' (eddington), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-ACCRETION-RATE-MSUN-YR-U`: The 'u' form of 'accretion_rate_msun_yr' (eddington), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-LUMINOSITY-BOL-ERG-S`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-ACCRETION-RATE-MSUN-YR-PROPAGATE`: The 'propagate' form of 'accretion_rate_msun_yr' (eddington), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-EDDINGTON-ACCRETION-RATE-MSUN-YR-U`: The 'u' form of 'eddington_accretion_rate_msun_yr' (eddington), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-MASS-MSUN`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-EDDINGTON-ACCRETION-RATE-MSUN-YR-PROPAGATE`: The 'propagate' form of 'eddington_accretion_rate_msun_yr' (eddington), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-SALPETER-TIME-YR-U`: The 'u' form of 'salpeter_time_yr' (eddington), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-EDDINGTON-RATIO`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-SALPETER-TIME-YR-PROPAGATE`: The 'propagate' form of 'salpeter_time_yr' (eddington), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-MASS-AFTER-GROWTH-MSUN-U`: The 'u' form of 'mass_after_growth_msun' (eddington), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-MASS-MSUN`, `RM-M-EDDINGTON-RATIO`, `RM-M-TIME-YR`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-MASS-AFTER-GROWTH-MSUN-PROPAGATE`: The 'propagate' form of 'mass_after_growth_msun' (eddington), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-ACCRETION-RATE-THIN-DISC-MSUN-YR-U`: The 'u' form of 'accretion_rate_thin_disc_msun_yr' (eddington), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-LUMINOSITY-OPT-ERG-S`, `RM-M-MASS-MSUN`, `RM-M-COS-INCLINATION`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-ACCRETION-RATE-THIN-DISC-MSUN-YR-PROPAGATE`: The 'propagate' form of 'accretion_rate_thin_disc_msun_yr' (eddington), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-ACCRETION-RATE-THIN-DISC-MSUN-YR-BUDGET`: The 'budget' form of 'accretion_rate_thin_disc_msun_yr' (eddington), with the three parts of the uncertainty. Inputs: `RM-SETTINGS`, `RM-M-LUMINOSITY-OPT-ERG-S`, `RM-M-MASS-MSUN`, `RM-M-COS-INCLINATION`. Result: `RM-OUT-BUDGET`.
- `RM-AGN-DIMENSIONLESS-ACCRETION-RATE-THIN-DISC-U`: The 'u' form of 'dimensionless_accretion_rate_thin_disc' (eddington), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-LUMINOSITY-5100-ERG-S`, `RM-M-MASS-MSUN`, `RM-M-COS-INCLINATION`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-DIMENSIONLESS-ACCRETION-RATE-THIN-DISC-PROPAGATE`: The 'propagate' form of 'dimensionless_accretion_rate_thin_disc' (eddington), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-DIMENSIONLESS-ACCRETION-RATE-THIN-DISC-BUDGET`: The 'budget' form of 'dimensionless_accretion_rate_thin_disc' (eddington), with the three parts of the uncertainty. Inputs: `RM-SETTINGS`, `RM-M-LUMINOSITY-5100-ERG-S`, `RM-M-MASS-MSUN`, `RM-M-COS-INCLINATION`. Result: `RM-OUT-BUDGET`.
- `RM-AGN-DOUBLE-POWER-LAW-PER-DEX-U`: The 'u' form of 'double_power_law_per_dex' (lf), with the standard deviation and the warning. Inputs: `RM-M-LOG-LUMINOSITY`, `RM-M-LOG-LUMINOSITY-STAR`, `RM-M-PHI-STAR`, `RM-M-GAMMA-1`, `RM-M-GAMMA-2`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-DOUBLE-POWER-LAW-PER-DEX-PROPAGATE`: The 'propagate' form of 'double_power_law_per_dex' (lf), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-DOUBLE-POWER-LAW-PER-MAG-U`: The 'u' form of 'double_power_law_per_mag' (lf), with the standard deviation and the warning. Inputs: `RM-M-ABSOLUTE-MAGNITUDE`, `RM-M-MAGNITUDE-STAR`, `RM-M-PHI-STAR-PER-MAG`, `RM-M-ALPHA`, `RM-M-BETA`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-DOUBLE-POWER-LAW-PER-MAG-PROPAGATE`: The 'propagate' form of 'double_power_law_per_mag' (lf), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-BOLOMETRIC-LF-PER-DEX-MPC3-U`: The 'u' form of 'bolometric_lf_per_dex_mpc3' (lf), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-LOG-LUMINOSITY-BOL-ERG-S`, `RM-M-REDSHIFT`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-BOLOMETRIC-LF-PER-DEX-MPC3-PROPAGATE`: The 'propagate' form of 'bolometric_lf_per_dex_mpc3' (lf), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-XRAY-LF-PER-DEX-MPC3-U`: The 'u' form of 'xray_lf_per_dex_mpc3' (lf), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-LOG-LUMINOSITY-2-10-KEV-ERG-S`, `RM-M-REDSHIFT`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-XRAY-LF-PER-DEX-MPC3-PROPAGATE`: The 'propagate' form of 'xray_lf_per_dex_mpc3' (lf), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-OUTFLOW-MAX-VELOCITY-KM-S-U`: The 'u' form of 'outflow_max_velocity_km_s' (outflow), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-VELOCITY-SHIFT-KM-S`, `RM-M-SIGMA-KM-S`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-OUTFLOW-MAX-VELOCITY-KM-S-PROPAGATE`: The 'propagate' form of 'outflow_max_velocity_km_s' (outflow), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-IONISED-GAS-MASS-BALMER-MSUN-U`: The 'u' form of 'ionised_gas_mass_balmer_msun' (outflow), with the standard deviation and the warning. Enums: 'line' is 'RM_AGN_GAS_LINE_*'. Inputs: `RM-SETTINGS`, `RM-LINE`, `RM-M-LUMINOSITY-ERG-S`, `RM-M-DENSITY-CM3`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-IONISED-GAS-MASS-BALMER-MSUN-PROPAGATE`: The 'propagate' form of 'ionised_gas_mass_balmer_msun' (outflow), with the gradient; the correlation matrix is row by row, null for none. Enums: 'line' is 'RM_AGN_GAS_LINE_*'. Inputs: `RM-SETTINGS`, `RM-LINE`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-IONISED-GAS-MASS-OIII-MSUN-U`: The 'u' form of 'ionised_gas_mass_oiii_msun' (outflow), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-LUMINOSITY-ERG-S`, `RM-M-DENSITY-CM3`, `RM-M-LOG-OXYGEN-TO-SOLAR`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-IONISED-GAS-MASS-OIII-MSUN-PROPAGATE`: The 'propagate' form of 'ionised_gas_mass_oiii_msun' (outflow), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-MASS-OUTFLOW-RATE-MSUN-YR-U`: The 'u' form of 'mass_outflow_rate_msun_yr' (outflow), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-MASS-MSUN`, `RM-M-VELOCITY-KM-S`, `RM-M-RADIUS-KPC`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-MASS-OUTFLOW-RATE-MSUN-YR-PROPAGATE`: The 'propagate' form of 'mass_outflow_rate_msun_yr' (outflow), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-OUTFLOW-KINETIC-POWER-ERG-S-U`: The 'u' form of 'outflow_kinetic_power_erg_s' (outflow), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-MASS-RATE-MSUN-YR`, `RM-M-VELOCITY-KM-S`, `RM-M-SIGMA-KM-S`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-OUTFLOW-KINETIC-POWER-ERG-S-PROPAGATE`: The 'propagate' form of 'outflow_kinetic_power_erg_s' (outflow), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-OUTFLOW-MOMENTUM-RATE-DYN-U`: The 'u' form of 'outflow_momentum_rate_dyn' (outflow), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-MASS-RATE-MSUN-YR`, `RM-M-VELOCITY-KM-S`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-OUTFLOW-MOMENTUM-RATE-DYN-PROPAGATE`: The 'propagate' form of 'outflow_momentum_rate_dyn' (outflow), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-RADIO-LUMINOSITY-W-HZ-U`: The 'u' form of 'radio_luminosity_w_hz' (radio), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-FLUX-DENSITY-JY`, `RM-M-LUMINOSITY-DISTANCE-MPC`, `RM-M-REDSHIFT`, `RM-M-SPECTRAL-INDEX`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-RADIO-LUMINOSITY-W-HZ-PROPAGATE`: The 'propagate' form of 'radio_luminosity_w_hz' (radio), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-RADIO-LOUDNESS-U`: The 'u' form of 'radio_loudness' (radio), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-FLUX-DENSITY-RADIO-JY`, `RM-M-FREQUENCY-GHZ`, `RM-M-REDSHIFT`, `RM-M-SPECTRAL-INDEX`, `RM-M-FLUX-DENSITY-2500-JY`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-RADIO-LOUDNESS-PROPAGATE`: The 'propagate' form of 'radio_loudness' (radio), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-LOG-RADIO-CORE-LUMINOSITY-ERG-S-U`: The 'u' form of 'log_radio_core_luminosity_erg_s' (radio), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-LOG-LUMINOSITY-2-10-KEV-ERG-S`, `RM-M-LOG-MASS-MSUN`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-LOG-RADIO-CORE-LUMINOSITY-ERG-S-PROPAGATE`: The 'propagate' form of 'log_radio_core_luminosity_erg_s' (radio), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-LOG-RADIO-CORE-LUMINOSITY-ERG-S-BUDGET`: The 'budget' form of 'log_radio_core_luminosity_erg_s' (radio), with the three parts of the uncertainty. Inputs: `RM-SETTINGS`, `RM-M-LOG-LUMINOSITY-2-10-KEV-ERG-S`, `RM-M-LOG-MASS-MSUN`. Result: `RM-OUT-BUDGET`.
- `RM-AGN-LOG-MASS-MSUN-FROM-FUNDAMENTAL-PLANE-U`: The 'u' form of 'log_mass_msun_from_fundamental_plane' (radio), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-LOG-RADIO-CORE-LUMINOSITY-ERG-S`, `RM-M-LOG-LUMINOSITY-2-10-KEV-ERG-S`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-LOG-MASS-MSUN-FROM-FUNDAMENTAL-PLANE-PROPAGATE`: The 'propagate' form of 'log_mass_msun_from_fundamental_plane' (radio), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-LOG-MASS-MSUN-FROM-FUNDAMENTAL-PLANE-BUDGET`: The 'budget' form of 'log_mass_msun_from_fundamental_plane' (radio), with the three parts of the uncertainty. Inputs: `RM-SETTINGS`, `RM-M-LOG-RADIO-CORE-LUMINOSITY-ERG-S`, `RM-M-LOG-LUMINOSITY-2-10-KEV-ERG-S`. Result: `RM-OUT-BUDGET`.
- `RM-AGN-LOG-CAVITY-POWER-ERG-S-U`: The 'u' form of 'log_cavity_power_erg_s' (radio), with the standard deviation and the warning. The first argument is a calibration set, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-M-LOG-RADIO-LUMINOSITY-ERG-S`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-LOG-CAVITY-POWER-ERG-S-PROPAGATE`: The 'propagate' form of 'log_cavity_power_erg_s' (radio), with the gradient; the correlation matrix is row by row, null for none. The first argument is a calibration set, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-LOG-CAVITY-POWER-ERG-S-BUDGET`: The 'budget' form of 'log_cavity_power_erg_s' (radio), with the three parts of the uncertainty. The first argument is a calibration set, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-M-LOG-RADIO-LUMINOSITY-ERG-S`. Result: `RM-OUT-BUDGET`.
- `RM-AGN-HOST-LOG-MASS-MSUN-U`: The 'u' form of 'host_log_mass_msun' (scaling), with the standard deviation and the warning. The first argument is a calibration set, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-M-HOST-PROPERTY`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-HOST-LOG-MASS-MSUN-PROPAGATE`: The 'propagate' form of 'host_log_mass_msun' (scaling), with the gradient; the correlation matrix is row by row, null for none. The first argument is a calibration set, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-HOST-LOG-MASS-MSUN-BUDGET`: The 'budget' form of 'host_log_mass_msun' (scaling), with the three parts of the uncertainty. The first argument is a calibration set, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-M-HOST-PROPERTY`. Result: `RM-OUT-BUDGET`.
- `RM-AGN-SPHERE-OF-INFLUENCE-RADIUS-PC-U`: The 'u' form of 'sphere_of_influence_radius_pc' (scaling), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-MASS-MSUN`, `RM-M-VELOCITY-DISPERSION-KM-S`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-SPHERE-OF-INFLUENCE-RADIUS-PC-PROPAGATE`: The 'propagate' form of 'sphere_of_influence_radius_pc' (scaling), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-SPHERE-OF-INFLUENCE-ANGLE-ARCSEC-U`: The 'u' form of 'sphere_of_influence_angle_arcsec' (scaling), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-MASS-MSUN`, `RM-M-VELOCITY-DISPERSION-KM-S`, `RM-M-DISTANCE-MPC`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-SPHERE-OF-INFLUENCE-ANGLE-ARCSEC-PROPAGATE`: The 'propagate' form of 'sphere_of_influence_angle_arcsec' (scaling), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-REST-FRAME-LAG-DAYS-U`: The 'u' form of 'rest_frame_lag_days' (virial), with the standard deviation and the warning. Inputs: `RM-M-LAG-OBSERVED-DAYS`, `RM-M-REDSHIFT`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-REST-FRAME-LAG-DAYS-PROPAGATE`: The 'propagate' form of 'rest_frame_lag_days' (virial), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-VIRIAL-PRODUCT-MSUN-U`: The 'u' form of 'virial_product_msun' (virial), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-LAG-DAYS`, `RM-M-LINE-WIDTH-KM-S`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-VIRIAL-PRODUCT-MSUN-PROPAGATE`: The 'propagate' form of 'virial_product_msun' (virial), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-REVERBERATION-LOG-MASS-MSUN-U`: The 'u' form of 'reverberation_log_mass_msun' (virial), with the standard deviation and the warning. Enums: 'width_kind' is 'RM_AGN_WIDTH_*'. Inputs: `RM-SETTINGS`, `RM-WIDTH-KIND`, `RM-M-LAG-DAYS`, `RM-M-LINE-WIDTH-KM-S`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-REVERBERATION-LOG-MASS-MSUN-PROPAGATE`: The 'propagate' form of 'reverberation_log_mass_msun' (virial), with the gradient; the correlation matrix is row by row, null for none. Enums: 'width_kind' is 'RM_AGN_WIDTH_*'. Inputs: `RM-SETTINGS`, `RM-WIDTH-KIND`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-VIRIAL-LOG-MASS-MSUN-U`: The 'u' form of 'virial_log_mass_msun' (virial), with the standard deviation and the warning. The first argument is a calibration set, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-M-LINE-WIDTH-KM-S`, `RM-M-LUMINOSITY-ERG-S`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-VIRIAL-LOG-MASS-MSUN-PROPAGATE`: The 'propagate' form of 'virial_log_mass_msun' (virial), with the gradient; the correlation matrix is row by row, null for none. The first argument is a calibration set, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-VIRIAL-LOG-MASS-MSUN-BUDGET`: The 'budget' form of 'virial_log_mass_msun' (virial), with the three parts of the uncertainty. The first argument is a calibration set, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-M-LINE-WIDTH-KM-S`, `RM-M-LUMINOSITY-ERG-S`. Result: `RM-OUT-BUDGET`.
- `RM-AGN-SINGLE-EPOCH-LOG-MASS-MSUN-U`: The 'u' form of 'single_epoch_log_mass_msun' (virial), with the standard deviation and the warning. Enums: 'line' is 'RM_AGN_LINE_*'. Inputs: `RM-SETTINGS`, `RM-LINE`, `RM-M-LINE-WIDTH-KM-S`, `RM-M-LUMINOSITY-ERG-S`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-SINGLE-EPOCH-LOG-MASS-MSUN-PROPAGATE`: The 'propagate' form of 'single_epoch_log_mass_msun' (virial), with the gradient; the correlation matrix is row by row, null for none. Enums: 'line' is 'RM_AGN_LINE_*'. Inputs: `RM-SETTINGS`, `RM-LINE`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-SINGLE-EPOCH-LOG-MASS-MSUN-BUDGET`: The 'budget' form of 'single_epoch_log_mass_msun' (virial), with the three parts of the uncertainty. Enums: 'line' is 'RM_AGN_LINE_*'. Inputs: `RM-SETTINGS`, `RM-LINE`, `RM-M-LINE-WIDTH-KM-S`, `RM-M-LUMINOSITY-ERG-S`. Result: `RM-OUT-BUDGET`.
- `RM-AGN-RADIUS-LUMINOSITY-LOG-RADIUS-LIGHT-DAYS-U`: The 'u' form of 'radius_luminosity_log_radius_light_days' (virial), with the standard deviation and the warning. The first argument is a calibration set, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-M-LUMINOSITY-ERG-S`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-RADIUS-LUMINOSITY-LOG-RADIUS-LIGHT-DAYS-PROPAGATE`: The 'propagate' form of 'radius_luminosity_log_radius_light_days' (virial), with the gradient; the correlation matrix is row by row, null for none. The first argument is a calibration set, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-RADIUS-LUMINOSITY-LOG-RADIUS-LIGHT-DAYS-BUDGET`: The 'budget' form of 'radius_luminosity_log_radius_light_days' (virial), with the three parts of the uncertainty. The first argument is a calibration set, by key. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-M-LUMINOSITY-ERG-S`. Result: `RM-OUT-BUDGET`.
- `RM-AGN-HBETA-LOG-RADIUS-LIGHT-DAYS-U`: The 'u' form of 'hbeta_log_radius_light_days' (virial), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-LUMINOSITY-5100-ERG-S`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-HBETA-LOG-RADIUS-LIGHT-DAYS-PROPAGATE`: The 'propagate' form of 'hbeta_log_radius_light_days' (virial), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-HBETA-LOG-RADIUS-LIGHT-DAYS-BUDGET`: The 'budget' form of 'hbeta_log_radius_light_days' (virial), with the three parts of the uncertainty. Inputs: `RM-SETTINGS`, `RM-M-LUMINOSITY-5100-ERG-S`. Result: `RM-OUT-BUDGET`.
- `RM-AGN-POWER-LAW-BAND-RATIO-U`: The 'u' form of 'power_law_band_ratio' (xray), with the standard deviation and the warning. Inputs: `RM-M-PHOTON-INDEX`, `RM-M-FROM-LOW-KEV`, `RM-M-FROM-HIGH-KEV`, `RM-M-TO-LOW-KEV`, `RM-M-TO-HIGH-KEV`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-POWER-LAW-BAND-RATIO-PROPAGATE`: The 'propagate' form of 'power_law_band_ratio' (xray), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-XRAY-LUMINOSITY-ERG-S-U`: The 'u' form of 'xray_luminosity_erg_s' (xray), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-FLUX-ERG-S-CM2`, `RM-M-LUMINOSITY-DISTANCE-MPC`, `RM-M-REDSHIFT`, `RM-M-PHOTON-INDEX`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-XRAY-LUMINOSITY-ERG-S-PROPAGATE`: The 'propagate' form of 'xray_luminosity_erg_s' (xray), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-LOG-LUMINOSITY-2-10-KEV-FROM-MIR-ERG-S-U`: The 'u' form of 'log_luminosity_2_10_kev_from_mir_erg_s' (xray), with the standard deviation and the warning. Inputs: `RM-SETTINGS`, `RM-M-X`. Result: `RM-OUT-UNCERTAIN`.
- `RM-AGN-LOG-LUMINOSITY-2-10-KEV-FROM-MIR-ERG-S-PROPAGATE`: The 'propagate' form of 'log_luminosity_2_10_kev_from_mir_erg_s' (xray), with the gradient; the correlation matrix is row by row, null for none. Inputs: `RM-SETTINGS`, `RM-VALUES`, `RM-STD-DEVS`, `RM-CORRELATION`. Result: `RM-OUT-UNCERTAIN`, `RM-OUT-GRADIENT`.
- `RM-AGN-VIRIAL-LOG-MASS-MSUN-BATCH`: For each element: the log mass in solar masses of a virial set (key), as 'rm_agn_virial_log_mass_msun'. Inputs: `RM-TEXT-SET-KEY`, `RM-SET-KEY-LEN`, `RM-LINE-WIDTH-KM-S-TABLE`, `RM-LUMINOSITY-ERG-S-TABLE`, `RM-N`. Result: `RM-OUT-VALUES`, `RM-OUT-FAILED-INDEX`.
- `RM-AGN-SINGLE-EPOCH-LOG-MASS-MSUN-BATCH`: For each element: the log mass in solar masses of the set of the settings block for a line, as 'rm_agn_single_epoch_log_mass_msun_with'. Inputs: `RM-SETTINGS`, `RM-LINE`, `RM-LINE-WIDTH-KM-S-TABLE`, `RM-LUMINOSITY-ERG-S-TABLE`, `RM-N`. Result: `RM-OUT-VALUES`, `RM-OUT-FAILED-INDEX`.
- `RM-AGN-EDDINGTON-RATIO-BATCH`: For each element: the Eddington ratio of a bolometric luminosity in erg/s and a mass in solar masses. Inputs: `RM-SETTINGS`, `RM-LUMINOSITY-BOL-ERG-S-TABLE`, `RM-MASS-MSUN-TABLE`, `RM-N`. Result: `RM-OUT-VALUES`, `RM-OUT-FAILED-INDEX`.
- `RM-AGN-BOLOMETRIC-LUMINOSITY-CONTINUUM-ERG-S-BATCH`: For each element: the bolometric luminosity in erg/s from 'lambda L_lambda' of a band ('RM_AGN_BAND_*'). Inputs: `RM-SETTINGS`, `RM-BAND`, `RM-LUMINOSITY-ERG-S-TABLE`, `RM-N`. Result: `RM-OUT-VALUES`, `RM-OUT-FAILED-INDEX`.
- `RM-AGN-NII-CLASS-BATCH`: For each element: the class ('RM_AGN_CLASS_*') in the [N II] diagram. Inputs: `RM-SETTINGS`, `RM-LOG-NII-HA-TABLE`, `RM-LOG-OIII-HB-TABLE`, `RM-N`. Result: `RM-OUT-VALUES-INT`, `RM-OUT-FAILED-INDEX`.
- `RM-AGN-SII-CLASS-BATCH`: For each element: the class ('RM_AGN_CLASS_*') in the [S II] diagram. Inputs: `RM-SETTINGS`, `RM-LOG-SII-HA-TABLE`, `RM-LOG-OIII-HB-TABLE`, `RM-N`. Result: `RM-OUT-VALUES-INT`, `RM-OUT-FAILED-INDEX`.
- `RM-AGN-OI-CLASS-BATCH`: For each element: the class ('RM_AGN_CLASS_*') in the [O I] diagram. Inputs: `RM-SETTINGS`, `RM-LOG-OI-HA-TABLE`, `RM-LOG-OIII-HB-TABLE`, `RM-N`. Result: `RM-OUT-VALUES-INT`, `RM-OUT-FAILED-INDEX`.
- `RM-AGN-DOUBLE-POWER-LAW-PER-DEX-BATCH`: For each element: the double power law per dex; the four parameters are the same for the whole array. Inputs: `RM-LOG-LUMINOSITY-TABLE`, `RM-LOG-LUMINOSITY-STAR`, `RM-PHI-STAR`, `RM-GAMMA-1`, `RM-GAMMA-2`, `RM-N`. Result: `RM-OUT-VALUES`, `RM-OUT-FAILED-INDEX`.
- `RM-AGN-DOUBLE-POWER-LAW-PER-MAG-BATCH`: For each element: the double power law per magnitude; the four parameters are the same for the whole array. Inputs: `RM-ABSOLUTE-MAGNITUDE-TABLE`, `RM-MAGNITUDE-STAR`, `RM-PHI-STAR-PER-MAG`, `RM-ALPHA`, `RM-BETA`, `RM-N`. Result: `RM-OUT-VALUES`, `RM-OUT-FAILED-INDEX`.
- `RM-AGN-BOLOMETRIC-LF-PER-DEX-MPC3-BATCH`: For each element: the bolometric quasar luminosity function per dex per Mpc^3 (log10 of erg/s and redshift). Inputs: `RM-SETTINGS`, `RM-LOG-LUMINOSITY-BOL-ERG-S-TABLE`, `RM-REDSHIFT-TABLE`, `RM-N`. Result: `RM-OUT-VALUES`, `RM-OUT-FAILED-INDEX`.

## Release notes

- First release of the COBOL package: all functions of the C header, the forms with an uncertainty,
  the settings calls, and the tests that replay the reference data of the library.

## Technical notes

### Example

This program is cobol/examples/example.cob. The gate compiles and runs it.

### Settings tests

The cases of spec/config_cases.tsv are replayed by
cobol/tests/settings.cob.

not-in-cobol: rm_agn_bolometric_luminosity_constant_erg_s_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_luminosity_constant_erg_s_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_luminosity_constant_erg_s_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_luminosity_power_law_erg_s_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_luminosity_power_law_erg_s_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_luminosity_power_law_erg_s_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_xray_bolometric_correction_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_xray_bolometric_correction_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_xray_bolometric_correction_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_luminosity_xray_erg_s_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_luminosity_xray_erg_s_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_luminosity_xray_erg_s_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_alpha_ox_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_alpha_ox_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_alpha_ox_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_alpha_ox_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_alpha_ox_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_alpha_ox_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_luminosity_continuum_erg_s_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_luminosity_continuum_erg_s_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_luminosity_continuum_erg_s_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_luminosity_continuum_erg_s_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_luminosity_continuum_erg_s_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_luminosity_continuum_erg_s_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_log_luminosity_2_kev_erg_s_hz_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_log_luminosity_2_kev_erg_s_hz_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_log_luminosity_2_kev_erg_s_hz_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_log_luminosity_2_kev_erg_s_hz_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_log_luminosity_2_kev_erg_s_hz_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_log_luminosity_2_kev_erg_s_hz_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_alpha_ox_expected_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_alpha_ox_expected_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_alpha_ox_expected_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_alpha_ox_expected_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_alpha_ox_expected_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_alpha_ox_expected_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_demarcation_log_ratio_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_demarcation_log_ratio_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_demarcation_log_ratio_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_demarcation_excess_dex_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_demarcation_excess_dex_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_demarcation_excess_dex_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_nii_class_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_nii_class_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_nii_class_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_nii_class_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_nii_class_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_nii_class_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_sii_class_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_sii_class_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_sii_class_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_sii_class_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_sii_class_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_sii_class_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_oi_class_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_oi_class_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_oi_class_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_oi_class_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_oi_class_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_oi_class_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_combined_class_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_combined_class_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_combined_class_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_combined_class_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_combined_class_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_combined_class_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_electron_density_cm3_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_electron_density_cm3_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_electron_density_cm3_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_electron_density_cm3_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_electron_density_cm3_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_electron_density_cm3_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_electron_temperature_oiii_k_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_electron_temperature_oiii_k_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_electron_temperature_oiii_k_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_electron_temperature_oiii_k_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_electron_temperature_oiii_k_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_electron_temperature_oiii_k_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_luminosity_erg_s_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_luminosity_erg_s_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_luminosity_erg_s_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_luminosity_erg_s_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_luminosity_erg_s_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_luminosity_erg_s_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_luminosity_opacity_erg_s_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_luminosity_opacity_erg_s_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_luminosity_opacity_erg_s_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_luminosity_opacity_erg_s_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_luminosity_opacity_erg_s_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_luminosity_opacity_erg_s_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_electron_scattering_opacity_cm2_g_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_electron_scattering_opacity_cm2_g_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_electron_scattering_opacity_cm2_g_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_electron_scattering_opacity_cm2_g_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_electron_scattering_opacity_cm2_g_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_electron_scattering_opacity_cm2_g_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_ratio_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_ratio_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_ratio_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_ratio_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_ratio_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_ratio_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_accretion_rate_msun_yr_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_accretion_rate_msun_yr_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_accretion_rate_msun_yr_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_accretion_rate_msun_yr_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_accretion_rate_msun_yr_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_accretion_rate_msun_yr_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_accretion_rate_msun_yr_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_accretion_rate_msun_yr_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_accretion_rate_msun_yr_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_accretion_rate_msun_yr_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_accretion_rate_msun_yr_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_eddington_accretion_rate_msun_yr_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_salpeter_time_yr_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_salpeter_time_yr_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_salpeter_time_yr_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_salpeter_time_yr_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_salpeter_time_yr_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_salpeter_time_yr_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_mass_after_growth_msun_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_mass_after_growth_msun_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_mass_after_growth_msun_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_mass_after_growth_msun_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_mass_after_growth_msun_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_mass_after_growth_msun_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_accretion_rate_thin_disc_msun_yr_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_accretion_rate_thin_disc_msun_yr_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_accretion_rate_thin_disc_msun_yr_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_accretion_rate_thin_disc_msun_yr_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_accretion_rate_thin_disc_msun_yr_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_accretion_rate_thin_disc_msun_yr_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_dimensionless_accretion_rate_thin_disc_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_dimensionless_accretion_rate_thin_disc_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_dimensionless_accretion_rate_thin_disc_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_dimensionless_accretion_rate_thin_disc_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_dimensionless_accretion_rate_thin_disc_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_dimensionless_accretion_rate_thin_disc_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_double_power_law_per_dex_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_double_power_law_per_dex_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_double_power_law_per_dex_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_double_power_law_per_mag_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_double_power_law_per_mag_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_double_power_law_per_mag_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_lf_per_dex_mpc3_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_lf_per_dex_mpc3_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_lf_per_dex_mpc3_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_lf_per_dex_mpc3_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_lf_per_dex_mpc3_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_bolometric_lf_per_dex_mpc3_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_xray_lf_per_dex_mpc3_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_xray_lf_per_dex_mpc3_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_xray_lf_per_dex_mpc3_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_xray_lf_per_dex_mpc3_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_xray_lf_per_dex_mpc3_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_xray_lf_per_dex_mpc3_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_irac_agn_selected_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_irac_agn_selected_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_irac_agn_selected_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_irac_agn_selected_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_irac_agn_selected_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_irac_agn_selected_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_outflow_max_velocity_km_s_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_outflow_max_velocity_km_s_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_outflow_max_velocity_km_s_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_outflow_max_velocity_km_s_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_outflow_max_velocity_km_s_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_outflow_max_velocity_km_s_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_ionised_gas_mass_balmer_msun_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_ionised_gas_mass_balmer_msun_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_ionised_gas_mass_balmer_msun_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_ionised_gas_mass_balmer_msun_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_ionised_gas_mass_balmer_msun_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_ionised_gas_mass_balmer_msun_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_ionised_gas_mass_oiii_msun_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_ionised_gas_mass_oiii_msun_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_ionised_gas_mass_oiii_msun_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_ionised_gas_mass_oiii_msun_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_ionised_gas_mass_oiii_msun_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_ionised_gas_mass_oiii_msun_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_mass_outflow_rate_msun_yr_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_mass_outflow_rate_msun_yr_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_mass_outflow_rate_msun_yr_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_mass_outflow_rate_msun_yr_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_mass_outflow_rate_msun_yr_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_mass_outflow_rate_msun_yr_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_outflow_kinetic_power_erg_s_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_outflow_kinetic_power_erg_s_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_outflow_kinetic_power_erg_s_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_outflow_kinetic_power_erg_s_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_outflow_kinetic_power_erg_s_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_outflow_kinetic_power_erg_s_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_outflow_momentum_rate_dyn_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_outflow_momentum_rate_dyn_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_outflow_momentum_rate_dyn_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_outflow_momentum_rate_dyn_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_outflow_momentum_rate_dyn_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_outflow_momentum_rate_dyn_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_radio_luminosity_w_hz_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_radio_luminosity_w_hz_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_radio_luminosity_w_hz_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_radio_luminosity_w_hz_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_radio_luminosity_w_hz_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_radio_luminosity_w_hz_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_radio_loudness_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_radio_loudness_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_radio_loudness_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_radio_loudness_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_radio_loudness_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_radio_loudness_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_log_radio_core_luminosity_erg_s_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_log_radio_core_luminosity_erg_s_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_log_radio_core_luminosity_erg_s_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_log_radio_core_luminosity_erg_s_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_log_radio_core_luminosity_erg_s_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_log_radio_core_luminosity_erg_s_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_fundamental_plane_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_fundamental_plane_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_fundamental_plane_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_fundamental_plane_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_fundamental_plane_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_fundamental_plane_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_log_cavity_power_erg_s_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_log_cavity_power_erg_s_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_log_cavity_power_erg_s_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_host_log_mass_msun_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_host_log_mass_msun_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_host_log_mass_msun_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_velocity_dispersion_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_velocity_dispersion_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_velocity_dispersion_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_bulge_mass_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_bulge_mass_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_bulge_mass_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_bulge_luminosity_k_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_bulge_luminosity_k_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_bulge_luminosity_k_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_bulge_luminosity_v_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_bulge_luminosity_v_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_bulge_luminosity_v_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_stellar_mass_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_stellar_mass_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_log_mass_msun_from_stellar_mass_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_sphere_of_influence_radius_pc_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_sphere_of_influence_radius_pc_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_sphere_of_influence_radius_pc_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_sphere_of_influence_radius_pc_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_sphere_of_influence_radius_pc_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_sphere_of_influence_radius_pc_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_sphere_of_influence_angle_arcsec_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_sphere_of_influence_angle_arcsec_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_sphere_of_influence_angle_arcsec_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_sphere_of_influence_angle_arcsec_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_sphere_of_influence_angle_arcsec_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_sphere_of_influence_angle_arcsec_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_rest_frame_lag_days_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_rest_frame_lag_days_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_rest_frame_lag_days_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_virial_product_msun_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_virial_product_msun_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_virial_product_msun_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_virial_product_msun_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_virial_product_msun_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_virial_product_msun_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_reverberation_log_mass_msun_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_reverberation_log_mass_msun_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_reverberation_log_mass_msun_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_reverberation_log_mass_msun_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_reverberation_log_mass_msun_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_reverberation_log_mass_msun_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_virial_log_mass_msun_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_virial_log_mass_msun_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_virial_log_mass_msun_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_single_epoch_log_mass_msun_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_single_epoch_log_mass_msun_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_single_epoch_log_mass_msun_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_single_epoch_log_mass_msun_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_single_epoch_log_mass_msun_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_single_epoch_log_mass_msun_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_radius_luminosity_log_radius_light_days_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_radius_luminosity_log_radius_light_days_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_radius_luminosity_log_radius_light_days_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_hbeta_log_radius_light_days_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_hbeta_log_radius_light_days_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_hbeta_log_radius_light_days_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_hbeta_log_radius_light_days_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_hbeta_log_radius_light_days_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_hbeta_log_radius_light_days_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_power_law_band_ratio_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_power_law_band_ratio_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_power_law_band_ratio_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_xray_luminosity_erg_s_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_xray_luminosity_erg_s_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_xray_luminosity_erg_s_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_xray_luminosity_erg_s_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_xray_luminosity_erg_s_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_xray_luminosity_erg_s_with_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_i64: the forms of this language come with its own task
not-in-cobol: rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_with_f32: the forms of this language come with its own task
not-in-cobol: rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_with_ratio: the forms of this language come with its own task
not-in-cobol: rm_agn_log_luminosity_2_10_kev_from_mir_erg_s_with_i64: the forms of this language come with its own task

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-agn/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
