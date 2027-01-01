# In plain words, part 1

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### batch_kernel

**In plain words:** Tells you which calculation method is in use for groups of measurements. Use it when checking whether a catalogue calculation uses the processor's special instructions.

### force_scalar_kernel

**In plain words:** Gives you a way to make grouped calculations process values without special processor instructions in the current thread. Use it when comparing calculation methods; the results stay the same.

### bolometric_luminosity_constant_erg_s

**In plain words:** Gives an estimate of total power emitted from the power measured in one part of the spectrum. Use it when your observation covers only that part and you have chosen a fixed conversion factor.

### bolometric_luminosity_constant_erg_s_budget

**In plain words:** Gives the total emitted power estimate and separates uncertainty from the measurement, the conversion factor and the spread in the fitted relation. Use it when an observation report needs more than a single estimate.

### bolometric_luminosity_power_law_erg_s

**In plain words:** Gives an estimate of total emitted power with a conversion that changes with brightness. Use it when comparing observations with a chosen relation drawn through models of a disc of gas feeding a black hole.

### xray_bolometric_correction

**In plain words:** Gives the factor linking total emitted power to power in a hard X-ray band, using the built-in relation. Use it when converting a total power estimate into the part seen by an X-ray telescope.

### xray_bolometric_correction_with

**In plain words:** Gives the factor linking total power to hard X-ray power with settings you choose. Use it when your analysis needs a different fitted relation or different physical constants.

### xray_bolometric_correction_budget

**In plain words:** Gives the X-ray conversion factor and separates uncertainty from the supplied brightness, the fitted values and the spread around the relation. Use it when reporting how well the conversion is known.

### bolometric_luminosity_xray_erg_s

**In plain words:** Gives an estimate of total emitted power from hard X-ray power with the built-in relation. Use it when an X-ray telescope provides the measurement and you need an estimate across the whole spectrum.

### bolometric_luminosity_xray_erg_s_with

**In plain words:** Gives total emitted power estimated from hard X-rays using your chosen settings. Use it when comparing how different fitted relations change the interpretation of the same telescope measurement.

### bolometric_luminosity_xray_erg_s_budget

**In plain words:** Gives total power estimated from hard X-rays with separate uncertainty parts for measurements, fitted values and the spread of the relation. Use it when preparing error estimates for a table of observations.

### alpha_ox

**In plain words:** Tells you how ultraviolet and X-ray brightness compare through the slope between them. Use it when describing the shape of an observed spectrum with the built-in physical constants.

### alpha_ox_with

**In plain words:** Gives the slope comparing ultraviolet and X-ray brightness with physical constants you choose. Use it when keeping the constants in a spectrum analysis consistent with the rest of your calculations.

### bolometric_luminosity_continuum_erg_s

**In plain words:** Gives total emitted power estimated from the smooth light in a chosen band, using built-in conversion factors. Use it when a spectrum gives a brightness measurement between emission lines.

### bolometric_luminosity_continuum_erg_s_with

**In plain words:** Gives a total power estimate from the smooth light in a band with conversion factors you supply. Use it when the built-in factors do not match the choices in your observation study.

### log_luminosity_2_kev_erg_s_hz

**In plain words:** Gives an X-ray brightness estimate from ultraviolet brightness, with both expressed on a logarithmic scale. Use it when predicting an X-ray measurement from ultraviolet observations with the built-in fitted relation.

### log_luminosity_2_kev_erg_s_hz_with

**In plain words:** Gives a logarithmic X-ray brightness estimate from ultraviolet brightness using a relation you choose. Use it when comparing predictions from different fits to telescope observations.

### log_luminosity_2_kev_erg_s_hz_budget

**In plain words:** Gives a logarithmic X-ray brightness estimate and splits its uncertainty into measurement, fitted values and spread around the relation. Use it when recording the uncertainty of a prediction based on ultraviolet observations.

### alpha_ox_expected

**In plain words:** Gives the expected slope between ultraviolet and X-ray brightness from ultraviolet brightness alone. Use it when checking whether an observed source is stronger or weaker in X-rays than the built-in relation predicts.

### alpha_ox_expected_with

**In plain words:** Gives the expected ultraviolet to X-ray slope from a fitted relation you select. Use it when checking an observed spectrum against a chosen reference relation rather than the built-in choice.

### by_key

**In plain words:** Finds a stored set of fitted values by its text label. Use it when a program needs to select a named relation for a calculation without entering all its values again.

### is_valid

**In plain words:** Answers whether a set of fitted values meets the library's checks on allowed values. Use it after changing a set, before using it to interpret measurements.

### apply_yaml

**In plain words:** Counts the setting entries applied from structured configuration text and updates your settings. Use it when your program already has settings and receives a configuration document; an error leaves them unchanged.

### apply_env_text

**In plain words:** Gives updated settings from text containing environment variable assignments. Use it when your program supplies a block of configuration lines; entries for other libraries are ignored.

### apply_env_var

**In plain words:** Answers whether a supplied environment variable belongs to this library and applies its value when valid. Use it when your program passes configuration entries one at a time.

### from_yaml

**In plain words:** Gives a fresh set of settings by applying structured configuration text to the built-in defaults. Use it when starting a calculation from a configuration document rather than changing an existing set.

### yaml

**In plain words:** Gives the full settings as structured configuration text with source labels. Use it when saving the choices behind a calculation so that someone can repeat it.

### fingerprint

**In plain words:** Gives a short numeric label derived from the full settings text. Use it when attaching a settings reference to a calculation report; it is not a security check.

### demarcation_log_ratio

**In plain words:** Gives the height of a chosen dividing curve on a chart of emission line comparisons. Use it when plotting the boundary used to sort observations into classes.

### demarcation_excess_dex

**In plain words:** Tells you how far an observation sits above or below a dividing curve, measured vertically on a logarithmic chart. Use it when assessing an observation near a classification boundary.

### nii_class

**In plain words:** Gives an emission class from nitrogen, oxygen and hydrogen light comparisons with built-in boundaries. Use it when sorting spectra into groups associated with star formation, a bright galaxy centre or a mixture.

### nii_class_with

**In plain words:** Gives the class on the nitrogen emission chart using boundaries you choose. Use it when your spectrum survey needs different dividing curves, including the region for mixed sources.

### sii_class

**In plain words:** Gives an emission class from sulfur, oxygen and hydrogen light comparisons with built-in boundaries. Use it when sorting spectra on the sulfur chart, which has no separate mixed-source class.

### sii_class_with

**In plain words:** Gives a class on the sulfur emission chart with your chosen dividing curves. Use it when comparing how boundary choices change the grouping of the same spectra.

### oi_class

**In plain words:** Gives an emission class from neutral oxygen and other oxygen and hydrogen light comparisons with built-in boundaries. Use it when sorting telescope spectra on the neutral oxygen chart.

### oi_class_with

**In plain words:** Gives the class on the neutral oxygen emission chart with boundaries you supply. Use it when a spectrum analysis calls for a chosen set of dividing curves.

### combined_class

**In plain words:** Gives a class by checking the nitrogen, sulfur and neutral oxygen charts together with built-in boundaries. Use it when combining line measurements; observations that do not fit the combined rules receive an uncertain classification.

### combined_class_with

**In plain words:** Gives a combined emission class from all the line charts using your chosen boundaries. Use it when you need the charts to agree under a particular set of classification choices.

### electron_density_cm3

**In plain words:** Gives an estimate of how tightly free electrons are packed in gas from the relative strengths of paired sulfur or oxygen lines. Use it when examining a gas spectrum with the built-in fitted relations.

### electron_density_cm3_with

**In plain words:** Gives the number of free electrons per volume estimated from paired emission lines with a relation you choose. Use it when your gas measurements need a different fit from the built-in one.

### electron_temperature_oiii_k

**In plain words:** Gives an estimate of how hot the electrons in gas are from the relative strengths of oxygen emission lines. Use it when interpreting a gas spectrum with the built-in temperature relation.

### electron_temperature_oiii_k_with

**In plain words:** Gives a gas electron temperature estimate from oxygen line strengths using your chosen fit. Use it when comparing the effect of different fitted temperature relations on a spectrum.

### eddington_luminosity_erg_s

**In plain words:** Gives the emitted power at which outward light pressure on free electrons balances gravity for a given mass. Use it when comparing a black hole's brightness with this reference limit using built-in settings.

### eddington_luminosity_erg_s_with

**In plain words:** Gives the balance point between light pressure and gravity for a mass with settings you choose. Use it when a black hole study needs chosen physical constants or a different mass per electron.

### eddington_luminosity_opacity_erg_s

**In plain words:** Gives the light pressure balance limit from a mass and a supplied measure of how strongly matter scatters light. Use it when that measure is known and should be entered directly.

### eddington_luminosity_opacity_erg_s_with

**In plain words:** Gives the emitted power that balances gravity for your supplied mass and light scattering strength, with chosen constants. Use it when keeping this reference limit consistent with the constants in a study.

### electron_scattering_opacity_cm2_g

**In plain words:** Gives the light scattering strength per mass of hydrogen and helium gas whose electrons are all free. Use it when estimating light pressure from the gas mixture with built-in physical constants.

### electron_scattering_opacity_cm2_g_with

**In plain words:** Gives the light scattering strength of hydrogen and helium gas with all electrons freed, using constants you supply. Use it when your calculation of light pressure needs the same physical constants as your other calculations.
