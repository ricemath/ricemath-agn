/* A complete example of docs/c-api.md: a settings block, a settings text, three batch calls and the
 * statuses. tools/gate.sh builds it as C99 and compares its output with capi/examples/batch.expected. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "ricemath_agn.h"

#define N 4

/* Prints the status of a call; on a failure it prints the argument name of the detail. */
static int report(const char *what, int32_t status, const rm_agn_detail *detail)
{
    if (status == RM_AGN_OK) {
        printf("%s: ok\n", what);
        return 0;
    }
    printf("%s: status %d", what, (int)status);
    if (detail->argument != NULL) {
        printf(" argument %.*s", (int)detail->argument_len, detail->argument);
    }
    printf("\n");
    return 1;
}

int main(void)
{
    /* One catalogue of four objects. */
    const double luminosity_bol_erg_s[N] = {1.0e45, 3.0e46, 2.0e44, 5.0e45};
    double mass_msun[N] = {1.0e8, 2.0e9, 5.0e6, 4.0e8};
    const double log_nii_ha[N] = {-1.0, 0.5, -0.3, 0.1};
    const double log_oiii_hb[N] = {0.0, 1.0, 0.2, 0.6};
    const char *yaml = "agn:\n  constants.speed_of_light: 299792458\n";
    double ratio[N];
    int32_t cls[N];
    size_t size = 0, applied = 0, failed = 0;
    rm_agn_detail detail;
    void *settings;
    int i, problems = 0;

    /* The settings block: ask for its size, then fill it with the defaults and apply the text. */
    if (rm_agn_settings_size(&size, &detail) != RM_AGN_OK) return 1;
    settings = malloc(size); /* malloc memory has the alignment of any standard type */
    if (settings == NULL) return 1;
    problems += report("settings default", rm_agn_settings_default(settings, &detail), &detail);
    problems += report("settings yaml", rm_agn_settings_apply_yaml(settings, yaml, strlen(yaml), &applied, &detail), &detail);
    printf("lines applied: %d\n", (int)applied);

    /* A batch call: one pointer for each input, one length, the results into the buffer of the caller. */
    problems += report("eddington ratio",
                       rm_agn_eddington_ratio_batch(settings, luminosity_bol_erg_s, mass_msun, N, ratio, &failed, &detail),
                       &detail);
    for (i = 0; i < N; i++) printf("ratio[%d] = %.6e\n", i, ratio[i]);

    /* A class call: the code of each point of the [N II] diagram. */
    problems += report("nii class", rm_agn_nii_class_batch(settings, log_nii_ha, log_oiii_hb, N, cls, &failed, &detail), &detail);
    for (i = 0; i < N; i++) printf("class[%d] = %d\n", i, (int)cls[i]);

    /* A bad element: its result is NaN, the others have their values, and the index of the first one is given. */
    mass_msun[2] = -1.0;
    report("bad mass", rm_agn_eddington_ratio_batch(settings, luminosity_bol_erg_s, mass_msun, N, ratio, &failed, &detail), &detail);
    printf("first failed index: %d\n", (int)failed);
    printf("ratio[2] is NaN: %d, ratio[3] = %.6e\n", ratio[2] != ratio[2], ratio[3]);

    /* A length that no array can have: the status is RM_AGN_LENGTH and the buffer is unchanged. */
    printf("length error: %d\n", rm_agn_eddington_ratio_batch(settings, luminosity_bol_erg_s, mass_msun, (size_t)-1, ratio, NULL, &detail) == RM_AGN_LENGTH);

    free(settings);
    return problems;
}
