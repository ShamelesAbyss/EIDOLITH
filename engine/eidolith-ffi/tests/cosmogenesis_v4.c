//! Standalone C11 negative-control & ABI safety verifier for `eidolith_cosmogenesis_v4.h`.
#include "eidolith_cosmogenesis_v4.h"
#include <assert.h>
#include <stdio.h>

int main(void) {
    EidolithCosmoSessionV4 *s = NULL;
    /* Reject null pointers */
    assert(eidolith_cosmo_v4_open(NULL, &s) == EIDOLITH_COSMO_ERR_INVALID_INPUT);

    /* Reject bad struct_size / ABI version */
    EidolithCosmoDescV4 bad = {0};
    bad.struct_size = 4;
    bad.abi_version = 99;
    assert(eidolith_cosmo_v4_open(&bad, &s) == EIDOLITH_COSMO_ERR_BAD_VERSION);

    /* Reject zero world_id */
    EidolithCosmoDescV4 zero_id = {0};
    zero_id.struct_size = sizeof(zero_id);
    zero_id.abi_version = EIDOLITH_COSMO_V4_ABI_VERSION;
    zero_id.size_index = 0;
    zero_id.seed = 20261220;
    assert(eidolith_cosmo_v4_open(&zero_id, &s) == EIDOLITH_COSMO_ERR_BAD_DESCRIPTOR);

    /* Open valid Tiny Cosmogenesis world & reject Bedrock(10) edit */
    zero_id.world_id[0] = 0x55;
    assert(eidolith_cosmo_v4_open(&zero_id, &s) == EIDOLITH_COSMO_OK);
    assert(eidolith_cosmo_v4_edit_tile(s, 0, 128, 10) == EIDOLITH_COSMO_ERR_INVALID_INPUT);

    /* Pass digest across all 35 passes */
    uint64_t dig = 0;
    uint32_t halo = 0;
    assert(eidolith_cosmo_v4_pass_digest(s, 0, 128, 34, &dig, &halo) == EIDOLITH_COSMO_OK);
    assert(eidolith_cosmo_v4_pass_digest(s, 0, 128, 35, &dig, &halo) == EIDOLITH_COSMO_ERR_INVALID_INPUT);

    /* Additive v0.3.0 terrain acoustics check: solid wall attenuates more than excavated air */
    uint32_t occ_solid = 0, occ_open = 0, encl = 0, tiles_solid = 0, tiles_open = 0;
    assert(eidolith_cosmo_v4_edit_tile(s, 2, 120, 4 /* Stone */) == EIDOLITH_COSMO_OK);
    assert(eidolith_cosmo_v4_edit_tile(s, 3, 120, 4 /* Stone */) == EIDOLITH_COSMO_OK);
    assert(eidolith_cosmo_v4_trace_acoustics(s, 0, 120, 5, 120, &occ_solid, &encl, &tiles_solid) == EIDOLITH_COSMO_OK);
    assert(eidolith_cosmo_v4_edit_tile(s, 2, 120, 0 /* Air */) == EIDOLITH_COSMO_OK);
    assert(eidolith_cosmo_v4_edit_tile(s, 3, 120, 0 /* Air */) == EIDOLITH_COSMO_OK);
    assert(eidolith_cosmo_v4_trace_acoustics(s, 0, 120, 5, 120, &occ_open, &encl, &tiles_open) == EIDOLITH_COSMO_OK);
    assert(tiles_solid >= 2 && tiles_open < tiles_solid && occ_open > occ_solid);

    assert(eidolith_cosmo_v4_close(s) == EIDOLITH_COSMO_OK);
    printf("COSMOGENESIS_C11_ABI_PASS\n");
    return 0;
}
