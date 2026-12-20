#include "eidolith_worldforge_v1.h"
#include <assert.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

_Static_assert(sizeof(WorldForgeSpecV1) == 40, "ABI layout");
_Static_assert(offsetof(WorldForgeSpecV1, seed) == 8, "seed offset");
_Static_assert(offsetof(WorldForgeSpecV1, world_id) == 16, "world id offset");
_Static_assert(sizeof(WorldForgeRectV1) == 16, "rect layout");

int main(void) {
    WorldForgeSpecV1 spec = {1, 0, 82, {1}, 4, 64};
    WorldForgeSpecV1 other = spec;
    other.world_id[0] = 2;
    const WorldForgeRectV1 view = {-1, 191, 1, 192};
    const uint8_t palette[11] = {42, 91, 2, 3, 4, 5, 6, 7, 8, 9, 10};
    uint8_t a[6], b[6], check[6];
    memset(a, 0xa5, sizeof(a));
    WorldForgeV1 *x = eidolith_worldforge_open_v1(&spec, NULL, 0);
    WorldForgeV1 *y = eidolith_worldforge_open_v1(&other, NULL, 0);
    assert(x && y);
    assert(eidolith_worldforge_advance_v1(x, view, 1) == 0);
    assert(eidolith_worldforge_project_v1(x, view, palette, a, sizeof(a)) == 0);
    for (size_t i = 0; i < sizeof(a); ++i) assert(a[i] == 0xa5);
    assert(eidolith_worldforge_advance_v1(x, view, 3) == 1);
    assert(eidolith_worldforge_advance_v1(y, view, 4) == 1);
    assert(eidolith_worldforge_project_v1(x, view, palette, a, sizeof(a)) == 6);
    assert(eidolith_worldforge_project_v1(y, view, palette, b, sizeof(b)) == 6);
    assert(memcmp(a, b, sizeof(a)) == 0);
    const uint8_t material = a[0] == palette[0] ? 4 : 0;
    assert(eidolith_worldforge_edit_v1(x, -1, 191, material) == 1);
    assert(eidolith_worldforge_project_v1(x, view, palette, check, sizeof(check)) == 6);
    assert(check[0] == palette[material] && check[0] != b[0]);
    int bytes = eidolith_worldforge_save_v1(x, NULL, 0);
    assert(bytes > 0);
    uint8_t *save = malloc((size_t)bytes);
    assert(save);
    assert(eidolith_worldforge_save_v1(x, save, (size_t)bytes - 1) < 0);
    assert(eidolith_worldforge_save_v1(x, save, (size_t)bytes) == bytes);
    eidolith_worldforge_close_v1(x);
    assert(!eidolith_worldforge_open_v1(&other, save, (size_t)bytes));
    assert(!eidolith_worldforge_open_v1(&spec, save, (size_t)bytes - 1));
    assert(!eidolith_worldforge_open_v1(&spec, (const uint8_t *)"VSPR", 4));
    x = eidolith_worldforge_open_v1(&spec, save, (size_t)bytes);
    assert(x);
    assert(eidolith_worldforge_advance_v1(x, view, 4) == 1);
    assert(eidolith_worldforge_project_v1(x, view, palette, a, sizeof(a)) == 6);
    assert(memcmp(a, check, sizeof(a)) == 0);
    assert(eidolith_worldforge_project_v1(y, view, palette, a, sizeof(a)) == 6);
    assert(memcmp(a, b, sizeof(a)) == 0);
    assert(!eidolith_worldforge_open_profile_v1(&spec, 2, save, (size_t)bytes));
    WorldForgeV1 *continental = eidolith_worldforge_open_profile_v1(&spec, 2, NULL, 0);
    assert(continental);
    assert(eidolith_worldforge_save_v1(continental, save, (size_t)bytes) > 4);
    assert(save[4] == 2);
    eidolith_worldforge_close_v1(continental);
    free(save);
    eidolith_worldforge_close_v1(x);
    eidolith_worldforge_close_v1(y);
    puts("WORLDFORGE_C_HOST_PASS");
    return 0;
}
