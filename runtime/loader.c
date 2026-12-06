/* Charge TUCKER.EXE (format LE de DOS/4GW) dans la mémoire émulée et applique les relocations.
 * Même logique que tools/le.py ; le fichier d'origine n'est jamais modifié. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "cpu.h"
#include "rt.h"

static uint32_t u32(const uint8_t *d, uint32_t o) { return d[o] | d[o + 1] << 8 | d[o + 2] << 16 | (uint32_t)d[o + 3] << 24; }
static uint16_t u16(const uint8_t *d, uint32_t o) { return (uint16_t)(d[o] | d[o + 1] << 8); }

int load_le_image(const char *path_in, uint32_t *entry, uint32_t *stack) {
    char path[700];
    FILE *f;
    uint8_t *d;
    long n;
    uint32_t le, npages, eip_obj, eip, esp_obj, esp, page_size, last_page, obj_tab, nobj, opt, fpt, frt, data_pages;
    uint32_t base[8] = {0}, vsize[8], oflags[8] = {0}, pidx[8], pcnt[8], i, k;
    snprintf(path, sizeof path, "%s", path_in);
    path_nocase(path);                                    /* tucker.exe sur un CD en minuscules (Linux) */
    f = fopen(path, "rb");
    if (!f) return 0;
    fseek(f, 0, SEEK_END); n = ftell(f); fseek(f, 0, SEEK_SET);
    d = (uint8_t *)malloc((size_t)n);
    if (!d || fread(d, 1, (size_t)n, f) != (size_t)n) { fclose(f); return 0; }
    fclose(f);
    le = u32(d, 0x3c);
    if (d[le] != 'L' || d[le + 1] != 'E') { free(d); return 0; }
    npages = u32(d, le + 0x14); eip_obj = u32(d, le + 0x18); eip = u32(d, le + 0x1c);
    esp_obj = u32(d, le + 0x20); esp = u32(d, le + 0x24);
    page_size = u32(d, le + 0x28); last_page = u32(d, le + 0x2c);
    obj_tab = u32(d, le + 0x40); nobj = u32(d, le + 0x44); opt = u32(d, le + 0x48);
    fpt = u32(d, le + 0x68); frt = u32(d, le + 0x6c); data_pages = u32(d, le + 0x80);
    if (nobj > 8) nobj = 8;
    for (i = 0; i < nobj; i++) {
        uint32_t o = le + obj_tab + i * 24;
        vsize[i] = u32(d, o); base[i] = u32(d, o + 4); oflags[i] = u32(d, o + 8); pidx[i] = u32(d, o + 12); pcnt[i] = u32(d, o + 16);
        for (k = 0; k < pcnt[i]; k++) {
            uint32_t pn = pidx[i] + k, e = le + opt + (pn - 1) * 4;
            uint32_t num = (uint32_t)d[e] << 16 | (uint32_t)d[e + 1] << 8 | d[e + 2];
            uint32_t off = data_pages + (num - 1) * page_size;
            uint32_t ln = pn == npages ? last_page : page_size;
            memcpy(M + base[i] + k * page_size, d + off, ln);
        }
    }
    for (i = 0; i < nobj; i++) {
        for (k = 0; k < pcnt[i]; k++) {
            uint32_t pn = pidx[i] + k;
            uint32_t p = le + frt + u32(d, le + fpt + (pn - 1) * 4);
            uint32_t end = le + frt + u32(d, le + fpt + pn * 4);
            while (p < end) {
                uint8_t srct = d[p], flg = d[p + 1];
                uint32_t cnt = 1, tobj, toff = 0, j, offs_at;
                int single;
                p += 2;
                single = !(srct & 0x20);
                if (!single) { cnt = d[p]; p += 1; offs_at = 0; }
                else { offs_at = p; p += 2; }
                if (flg & 0x40) { tobj = u16(d, p); p += 2; } else { tobj = d[p]; p += 1; }
                if ((srct & 0x0f) != 2) {
                    if (flg & 0x10) { toff = u32(d, p); p += 4; } else { toff = u16(d, p); p += 2; }
                }
                if (!single) { offs_at = p; p += 2 * cnt; }
                for (j = 0; j < cnt; j++) {
                    int16_t so = (int16_t)u16(d, offs_at + 2 * j);
                    int32_t a = (int32_t)(k * page_size) + so;
                    uint32_t target = base[tobj - 1] + toff;
                    if ((srct & 0x0f) == 7 && a >= 0) WR32(base[i] + (uint32_t)a, target);
                    /* type 2 : sélecteur 16 bits de l'objet visé (modèle à plat) */
                    if ((srct & 0x0f) == 2 && a >= 0) WR16(base[i] + (uint32_t)a, (oflags[tobj - 1] & 4) ? SEL_CODE : SEL_DATA);
                }
            }
        }
    }
    *entry = base[eip_obj - 1] + eip;
    *stack = base[esp_obj - 1] + esp;
    free(d);
    return 1;
}
