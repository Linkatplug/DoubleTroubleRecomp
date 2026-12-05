/* Décodeur PNG (voir png.h). Inflate (RFC 1951) à décodage canonique de Huffman par comptage des longueurs. */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "png.h"

/* ================================================================== inflate */
typedef struct {
    const uint8_t *in;
    size_t in_len, in_pos;
    uint32_t bits;
    int nbits;
    uint8_t *out;
    size_t out_len, out_pos;
    int error;
} Inflate;

static int getbits(Inflate *s, int n) {
    uint32_t v;
    while (s->nbits < n) {
        if (s->in_pos >= s->in_len) { s->error = 1; return 0; }
        s->bits |= (uint32_t)s->in[s->in_pos++] << s->nbits;
        s->nbits += 8;
    }
    v = s->bits & ((1u << n) - 1);
    s->bits >>= n;
    s->nbits -= n;
    return (int)v;
}

typedef struct { short count[16], symbol[320]; } Huff;

static int huff_build(Huff *h, const uint8_t *len, int n) {
    short offs[16];
    int i, left = 1;
    memset(h->count, 0, sizeof h->count);
    for (i = 0; i < n; i++) h->count[len[i]]++;
    if (h->count[0] == n) return 0;
    for (i = 1; i < 16; i++) { left <<= 1; left -= h->count[i]; if (left < 0) return -1; }
    offs[1] = 0;
    for (i = 1; i < 15; i++) offs[i + 1] = (short)(offs[i] + h->count[i]);
    for (i = 0; i < n; i++) if (len[i]) h->symbol[offs[len[i]]++] = (short)i;
    return left;
}

static int huff_decode(Inflate *s, const Huff *h) {
    int code = 0, first = 0, index = 0, l;
    for (l = 1; l < 16; l++) {
        code |= getbits(s, 1);
        if (s->error) return -1;
        if (code - h->count[l] < first) return h->symbol[index + (code - first)];
        index += h->count[l];
        first += h->count[l];
        first <<= 1;
        code <<= 1;
    }
    s->error = 1;
    return -1;
}

static const short LBASE[29] = {3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 17, 19, 23, 27, 31, 35, 43, 51, 59, 67, 83, 99, 115, 131, 163, 195, 227, 258};
static const short LEXT[29] = {0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3, 3, 3, 4, 4, 4, 4, 5, 5, 5, 5, 0};
static const short DBASE[30] = {1, 2, 3, 4, 5, 7, 9, 13, 17, 25, 33, 49, 65, 97, 129, 193, 257, 385, 513, 769, 1025, 1537, 2049, 3073, 4097, 6145, 8193, 12289, 16385, 24577};
static const short DEXT[30] = {0, 0, 0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9, 10, 10, 11, 11, 12, 12, 13, 13};

static int codes(Inflate *s, const Huff *lit, const Huff *dist) {
    for (;;) {
        int sym = huff_decode(s, lit);
        if (s->error || sym < 0) return -1;
        if (sym < 256) {
            if (s->out_pos >= s->out_len) return -1;
            s->out[s->out_pos++] = (uint8_t)sym;
        } else if (sym == 256) {
            return 0;
        } else {
            int len, d;
            size_t dd;
            sym -= 257;
            if (sym >= 29) return -1;
            len = LBASE[sym] + getbits(s, LEXT[sym]);
            d = huff_decode(s, dist);
            if (s->error || d < 0 || d >= 30) return -1;
            dd = (size_t)(DBASE[d] + getbits(s, DEXT[d]));
            if (s->error || dd > s->out_pos || s->out_pos + (size_t)len > s->out_len) return -1;
            while (len--) { s->out[s->out_pos] = s->out[s->out_pos - dd]; s->out_pos++; }
        }
    }
}

static int block_fixed(Inflate *s) {
    static Huff lit, dist;
    static int built;
    if (!built) {
        uint8_t l[320];
        int i;
        for (i = 0; i < 144; i++) l[i] = 8;
        for (; i < 256; i++) l[i] = 9;
        for (; i < 280; i++) l[i] = 7;
        for (; i < 288; i++) l[i] = 8;
        huff_build(&lit, l, 288);
        for (i = 0; i < 30; i++) l[i] = 5;
        huff_build(&dist, l, 30);
        built = 1;
    }
    return codes(s, &lit, &dist);
}

static int block_dynamic(Inflate *s) {
    static const uint8_t order[19] = {16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15};
    uint8_t lengths[320];
    Huff lencode, lit, dist;
    int nlen = getbits(s, 5) + 257, ndist = getbits(s, 5) + 1, ncode = getbits(s, 4) + 4, i = 0;
    if (s->error || nlen > 286 || ndist > 30) return -1;
    memset(lengths, 0, sizeof lengths);
    for (i = 0; i < ncode; i++) lengths[order[i]] = (uint8_t)getbits(s, 3);
    if (huff_build(&lencode, lengths, 19) != 0) return -1;
    i = 0;
    while (i < nlen + ndist) {
        int sym = huff_decode(s, &lencode), rep, v = 0;
        if (sym < 0) return -1;
        if (sym < 16) { lengths[i++] = (uint8_t)sym; continue; }
        if (sym == 16) { if (!i) return -1; v = lengths[i - 1]; rep = 3 + getbits(s, 2); }
        else if (sym == 17) rep = 3 + getbits(s, 3);
        else rep = 11 + getbits(s, 7);
        if (s->error || i + rep > nlen + ndist) return -1;
        while (rep--) lengths[i++] = (uint8_t)v;
    }
    if (!lengths[256]) return -1;
    if (huff_build(&lit, lengths, nlen) < 0) return -1;
    if (huff_build(&dist, lengths + nlen, ndist) < 0) return -1;
    return codes(s, &lit, &dist);
}

static int inflate_buf(const uint8_t *in, size_t in_len, uint8_t *out, size_t out_len) {
    Inflate s;
    int last;
    memset(&s, 0, sizeof s);
    s.in = in; s.in_len = in_len; s.out = out; s.out_len = out_len;
    do {
        int type;
        last = getbits(&s, 1);
        type = getbits(&s, 2);
        if (s.error) return -1;
        if (type == 0) {
            unsigned len;
            s.bits = 0; s.nbits = 0;                      /* aligné sur l'octet */
            if (s.in_pos + 4 > s.in_len) return -1;
            len = s.in[s.in_pos] | s.in[s.in_pos + 1] << 8;
            s.in_pos += 4;
            if (s.in_pos + len > s.in_len || s.out_pos + len > s.out_len) return -1;
            memcpy(s.out + s.out_pos, s.in + s.in_pos, len);
            s.in_pos += len; s.out_pos += len;
        } else if (type == 1) {
            if (block_fixed(&s)) return -1;
        } else if (type == 2) {
            if (block_dynamic(&s)) return -1;
        } else return -1;
    } while (!last);
    return s.out_pos == out_len ? 0 : -1;
}

/* ================================================================== PNG */
static uint32_t be32(const uint8_t *p) { return (uint32_t)p[0] << 24 | (uint32_t)p[1] << 16 | (uint32_t)p[2] << 8 | p[3]; }

static int paeth(int a, int b, int c) {
    int p = a + b - c, pa = abs(p - a), pb = abs(p - b), pc = abs(p - c);
    return pa <= pb && pa <= pc ? a : pb <= pc ? b : c;
}

uint32_t *png_load(const char *path, int *pw, int *ph, const char **err) {
    FILE *f = fopen(path, "rb");
    uint8_t *file = NULL, *idat = NULL, *raw = NULL, pal[1024];
    uint32_t *img = NULL, w = 0, h = 0;
    size_t len, pos = 8, idat_len = 0;
    int depth = 0, ctype = 0, interlace = 0, chans, bpp, npal = 0, has_trns = 0;
    uint16_t trns_key[3] = {0};
    const char *why = "fichier illisible";
    memset(pal, 255, sizeof pal);
    if (!f) goto done;
    fseek(f, 0, SEEK_END);
    len = (size_t)ftell(f);
    fseek(f, 0, SEEK_SET);
    file = len > 8 && len < (256u << 20) ? (uint8_t *)malloc(len) : NULL;
    if (!file || fread(file, 1, len, f) != len) goto done;
    why = "pas un PNG";
    if (memcmp(file, "\x89PNG\r\n\x1a\n", 8)) goto done;
    idat = (uint8_t *)malloc(len);
    if (!idat) goto done;
    while (pos + 12 <= len) {
        uint32_t clen = be32(file + pos);
        const uint8_t *type = file + pos + 4, *d = file + pos + 8;
        if (clen > len - pos - 12) { why = "bloc tronqué"; goto done; }
        if (!memcmp(type, "IHDR", 4) && clen >= 13) {
            w = be32(d); h = be32(d + 4); depth = d[8]; ctype = d[9]; interlace = d[12];
        } else if (!memcmp(type, "PLTE", 4)) {
            uint32_t i;
            npal = (int)(clen / 3);
            for (i = 0; i < clen / 3 && i < 256; i++) { pal[i * 4] = d[i * 3]; pal[i * 4 + 1] = d[i * 3 + 1]; pal[i * 4 + 2] = d[i * 3 + 2]; }
        } else if (!memcmp(type, "tRNS", 4)) {
            uint32_t i;
            has_trns = 1;
            if (ctype == 3) for (i = 0; i < clen && i < 256; i++) pal[i * 4 + 3] = d[i];
            else if (ctype == 0 && clen >= 2) trns_key[0] = (uint16_t)(d[0] << 8 | d[1]);
            else if (ctype == 2 && clen >= 6) for (i = 0; i < 3; i++) trns_key[i] = (uint16_t)(d[2 * i] << 8 | d[2 * i + 1]);
        } else if (!memcmp(type, "IDAT", 4)) {
            memcpy(idat + idat_len, d, clen);
            idat_len += clen;
        } else if (!memcmp(type, "IEND", 4)) break;
        pos += 12 + clen;
    }
    why = "format PNG non pris en charge (8 ou 16 bits, non entrelacé)";
    if (!w || !h || w > 16384 || h > 16384 || interlace || (depth != 8 && depth != 16)) goto done;
    chans = ctype == 0 ? 1 : ctype == 2 ? 3 : ctype == 3 ? 1 : ctype == 4 ? 2 : ctype == 6 ? 4 : 0;
    if (!chans || (ctype == 3 && (depth != 8 || !npal))) goto done;
    bpp = chans * depth / 8;
    raw = (uint8_t *)malloc((size_t)h * (1 + (size_t)w * bpp));
    img = (uint32_t *)malloc((size_t)w * h * 4);
    why = "mémoire insuffisante";
    if (!raw || !img) goto fail;
    why = "données compressées invalides";
    if (idat_len < 2 || (idat[0] & 15) != 8 || inflate_buf(idat + 2, idat_len - 2, raw, (size_t)h * (1 + (size_t)w * bpp))) goto fail;
    {
        size_t stride = (size_t)w * bpp, y, x;
        uint8_t *prev = NULL;
        why = "filtre de ligne inconnu";
        for (y = 0; y < h; y++) {
            uint8_t *row = raw + y * (stride + 1), ft = row[0], *p = row + 1;
            for (x = 0; x < stride; x++) {
                int a = x >= (size_t)bpp ? p[x - bpp] : 0, b = prev ? prev[x] : 0, c = (prev && x >= (size_t)bpp) ? prev[x - bpp] : 0;
                switch (ft) {
                case 0: break;
                case 1: p[x] = (uint8_t)(p[x] + a); break;
                case 2: p[x] = (uint8_t)(p[x] + b); break;
                case 3: p[x] = (uint8_t)(p[x] + ((a + b) >> 1)); break;
                case 4: p[x] = (uint8_t)(p[x] + paeth(a, b, c)); break;
                default: goto fail;
                }
            }
            prev = p;
            for (x = 0; x < w; x++) {
                const uint8_t *q = p + x * bpp;
                int s = depth / 8;                        /* 16 bits : octet de poids fort */
                uint32_t r, g, bl, al = 255;
                if (ctype == 3) {
                    const uint8_t *e = pal + q[0] * 4;
                    r = e[0]; g = e[1]; bl = e[2]; al = e[3];
                } else if (ctype == 0 || ctype == 4) {
                    r = g = bl = q[0];
                    if (ctype == 4) al = q[s];
                    else if (has_trns && (uint16_t)(s == 2 ? q[0] << 8 | q[1] : q[0]) == trns_key[0]) al = 0;
                } else {
                    r = q[0]; g = q[s]; bl = q[2 * s];
                    if (ctype == 6) al = q[3 * s];
                    else if (has_trns && s == 1 && q[0] == trns_key[0] && q[1] == trns_key[1] && q[2] == trns_key[2]) al = 0;
                }
                img[y * w + x] = al << 24 | r << 16 | g << 8 | bl;
            }
        }
    }
    why = NULL;
    goto done;
fail:
    free(img);
    img = NULL;
done:
    if (f) fclose(f);
    free(file);
    free(idat);
    free(raw);
    if (err) *err = why;
    if (img) { *pw = (int)w; *ph = (int)h; }
    return img;
}
