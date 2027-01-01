# In plain words, part 3

The website shows each text on the page of its function. The formulas, units and limits are in
[functions.md](../functions.md).

### log_radio_core_luminosity_erg_s_budget

**In plain words:** Gives estimated radio power from a galaxy centre, with large values compressed onto a smaller scale. Use it to report how measurements, fitted values and spread around the relation each affect a prediction from X-ray power and black hole mass.

### log_mass_msun_from_fundamental_plane

**In plain words:** Gives a black hole mass estimate from radio and X-ray power, on a scale that compresses large values. Use it when combining telescope observations with the built-in relation fitted to predict mass.

### log_mass_msun_from_fundamental_plane_with

**In plain words:** Gives a black hole mass estimate from radio and X-ray power using a relation you choose. Use it to compare fitted relations for the same observations; the result uses a scale that compresses large values.

### log_mass_msun_from_fundamental_plane_budget

**In plain words:** Gives a mass estimate from radio and X-ray power, separating uncertainty from measurements, fitted values and spread around the relation. Use it in an observation report that records mass on a scale that compresses large values.

### log_cavity_power_erg_s

**In plain words:** Gives an estimate of mechanical power from the whole source's radio power, on a scale that compresses large values. Use it when interpreting radio observations with a fitted relation chosen for the observed band.

### log_cavity_power_erg_s_budget

**In plain words:** Gives estimated mechanical power from radio power and separates uncertainty from the measurement, fitted values and spread around the relation. Use it when reporting this estimate on a scale that compresses large values.

### host_log_mass_msun

**In plain words:** Gives a black hole mass estimate from a property of its galaxy using a fitted relation you supply. Use it to interpret galaxy measurements; the mass is expressed on a scale that compresses large values.

### host_log_mass_msun_budget

**In plain words:** Gives a galaxy-based black hole mass estimate with uncertainty split between measurements, fitted values and spread around the relation. Use it for an observation table that expresses mass on a scale that compresses large values.

### log_mass_msun_from_velocity_dispersion

**In plain words:** Gives a black hole mass estimate from the spread in stellar speeds using the built-in relation. Use it when a galaxy observation measures stellar motion; the result uses a scale that compresses large values.

### log_mass_msun_from_bulge_mass

**In plain words:** Gives a black hole mass estimate from the mass of a galaxy's central concentration of stars. Use it with the built-in relation when analysing galaxy measurements; the result uses a scale that compresses large values.

### log_mass_msun_from_bulge_luminosity_k

**In plain words:** Gives a black hole mass estimate from the central concentration of stars' light in the band called K. Use it with matching observations and the built-in relation; the result uses a scale that compresses large values.

### log_mass_msun_from_bulge_luminosity_v

**In plain words:** Gives a black hole mass estimate from the central concentration of stars' light in the band called V. Use it when your light measurement matches this built-in relation; large mass values are compressed onto a smaller scale.

### log_mass_msun_from_stellar_mass

**In plain words:** Gives a black hole mass estimate from the total mass of a galaxy's stars using the built-in relation. Use it when your measurement covers the whole galaxy; the result uses a scale that compresses large values.

### sphere_of_influence_radius_pc

**In plain words:** Gives the size of the region associated with a black hole's gravitational influence from its mass and the spread in stellar speeds. Use it when interpreting galaxy measurements with the built-in physical constants.

### sphere_of_influence_radius_pc_with

**In plain words:** Gives the radius used to describe a black hole's gravitational reach with physical constants you choose. Use it when converting black hole mass and stellar motion measurements into a distance for your study.

### sphere_of_influence_angle_arcsec

**In plain words:** Gives the apparent radius on the sky of a black hole's region of gravitational influence. Use it when comparing a galaxy's central region with telescope observations, using the built-in constants and a distance you supply.

### sphere_of_influence_angle_arcsec_with

**In plain words:** Gives the apparent size of a black hole's region of influence as an angular radius, using your chosen physical constants. Use it when a telescope study combines black hole mass, stellar motion and distance with a consistent set of constants.

### solar_mass

**In plain words:** Gives the Sun's mass in kilograms and its uncertainty from your chosen physical constants. Use it when converting masses expressed relative to the Sun into units used in other calculations.

### info

**In plain words:** Gives descriptions, units and source details for the available settings. Use it when building a settings screen or checking what a choice in your calculation means.

### get

**In plain words:** Finds a current numeric setting by its text label, including its uncertainty. Use it when a program needs to inspect a calculation choice without naming that setting directly in its code.

### set

**In plain words:** Gives you a way to change a numeric setting or its uncertainty by text label. Use it when entering calculation choices in a program; a rejected change leaves the settings untouched.

### set_fraction

**In plain words:** Gives you a way to change a setting using a fraction of whole numbers. Use it when your calculation choice is naturally written as a fraction; the supplied value is treated as having no uncertainty.

### set_named

**In plain words:** Gives you a way to select a stored group of constants or fitted values by name. Use it when changing the reference choices for a study without entering each value separately.

### validate

**In plain words:** Answers whether your settings pass the library's checks on values and uncertainties. Use it after changing settings directly, before using them in calculations.

### named_set_value

**In plain words:** Finds a value and its uncertainty inside a stored group of constants or fitted values. Use it when inspecting a named reference group without first selecting it for your calculations.

### linear_from_log10

**In plain words:** Gives an ordinary value and lower and upper bounds from a value on a scale that compresses large numbers. Use it when turning a measured result into a table with uncertainty bounds.

### log10_from_linear

**In plain words:** Gives a positive measurement on a scale that compresses large numbers, with an approximate uncertainty. Use it when preparing ordinary measurements for calculations that work on that compressed scale.

### rest_frame_lag_days

**In plain words:** Gives the time delay at the source after removing the stretching of time caused by cosmic expansion. Use it when preparing an observed delay for a black hole mass calculation.

### virial_product_msun

**In plain words:** Gives the mass scale from a light response delay and the width of a gas emission line, using built-in constants. Use it before applying the extra factor needed for a black hole mass estimate.

### virial_product_msun_with

**In plain words:** Gives the mass scale from a light response delay and an emission line width with physical constants you choose. Use it when a delay study needs chosen constants before applying the mass conversion factor.

### reverberation_log_mass_msun

**In plain words:** Gives a black hole mass estimate from a light response delay and line width using built-in conversion factors. Use it for repeated observations of a changing source; the result uses a scale that compresses large values.

### reverberation_log_mass_msun_with

**In plain words:** Gives a black hole mass estimate from a delay and line width with constants and conversion factors you choose. Use it when comparing choices in an observation study; the result uses a scale that compresses large values.

### virial_log_mass_msun

**In plain words:** Gives a black hole mass estimate from an emission line's width and a light measurement using a fitted relation you supply. Use it for a telescope spectrum; the result uses a scale that compresses large values.

### virial_log_mass_msun_budget

**In plain words:** Gives a mass estimate from line width and light with separate uncertainties for measurements, fitted values and spread around your supplied relation. Use it when reporting a spectrum-based mass on a scale that compresses large values.

### single_epoch_log_mass_msun

**In plain words:** Gives a black hole mass estimate from a single observation's line width and light measurement using the built-in relation for that line. Use it for a telescope spectrum; the result uses a scale that compresses large values.

### single_epoch_log_mass_msun_with

**In plain words:** Gives a black hole mass estimate from one observation using your chosen relation for the emission line. Use it when comparing fits for the same spectrum; mass is expressed on a scale that compresses large values.

### single_epoch_log_mass_msun_budget

**In plain words:** Gives a mass estimate from one observation with separate uncertainties for measurements, the line's fitted relation and its spread. Use it in a spectrum report where masses are expressed on a scale that compresses large values.

### radius_luminosity_log_radius_light_days

**In plain words:** Gives the estimated radius of a gas region from its associated light measurement using a fitted relation you supply. Use it when interpreting telescope data; the radius is expressed on a scale that compresses large values.

### radius_luminosity_log_radius_light_days_budget

**In plain words:** Gives a radius estimate from light with separate uncertainties for the measurement, fitted values and spread around your supplied relation. Use it when reporting a gas region's size on a scale that compresses large values.

### hbeta_log_radius_light_days

**In plain words:** Gives the estimated radius of gas emitting a hydrogen line called H-beta, using the built-in relation. Use it with the required light measurement after removing the galaxy's light; the result uses a scale that compresses large values.

### hbeta_log_radius_light_days_with

**In plain words:** Gives a radius estimate for gas emitting the hydrogen line called H-beta using your chosen relation. Use it to compare fits to light measurements with the galaxy's contribution removed; the result uses a scale that compresses large values.

### hbeta_log_radius_light_days_budget

**In plain words:** Gives a radius estimate for gas emitting the hydrogen line called H-beta and separates measurement, fitted relation and spread uncertainties. Use it when reporting that size on a scale that compresses large values, after removing the galaxy's light.

### power_law_band_ratio

**In plain words:** Gives the factor for converting received X-ray power between energy ranges under a chosen smooth spectrum model without absorption. Use it when telescope measurements and your analysis cover different energy ranges.

### xray_luminosity_erg_s

**In plain words:** Gives the power emitted in an X-ray energy range from received power, distance and the spectrum's shape. Use it when turning a telescope measurement into a source power estimate with built-in physical constants.

### xray_luminosity_erg_s_with

**In plain words:** Gives emitted X-ray power from received power with physical constants you choose, accounting for distance and the shifted spectrum. Use it when your telescope analysis must share the same constants as other calculations.

### log_luminosity_2_10_kev_from_mir_erg_s

**In plain words:** Gives an X-ray power estimate from infrared light at a galaxy's centre using the built-in fitted relation. Use it to predict X-ray output from infrared observations; the result uses a scale that compresses large values.

### log_luminosity_2_10_kev_from_mir_erg_s_with

**In plain words:** Gives an X-ray power estimate from central infrared light using a fitted relation you choose. Use it when comparing predictions for the same infrared observation; the result uses a scale that compresses large values.
