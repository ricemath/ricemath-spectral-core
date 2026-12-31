#ifndef RM_XLL_TEST_REPLAY_H
#define RM_XLL_TEST_REPLAY_H

/*
 * Replay of the fixture results file through the UDFs of the XLL. The file is one unit with
 * harness.c (harness.c includes it) and uses its helpers: check, bits_equal, is_err, num_cell,
 * multi_of and bind_symbol.
 *
 * Line format (see docs/c-api.md): R, type, function number, name:case, arguments, results, status,
 * detail, separated by tabs; a last line END and the number of R lines. A float is 16 hex digits
 * (its bits), an integer is i and decimal digits, a text is t and hex bytes, a slice is n, its
 * length and its items, and "-" is an empty list.
 */
#define REPLAY_LINE_CAP 65536U
#define REPLAY_TOK_CAP 8192U
#define REPLAY_CELLS 4096U
#define REPLAY_SHOW 10U

typedef XLOPER12 *(*udf5)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);

typedef struct replay_stats {
    unsigned lines;
    unsigned replayed;
    unsigned unregistered;
    unsigned too_big;
    unsigned differences;
} replay_stats;

static char g_rline[REPLAY_LINE_CAP];
static char *g_rargs[REPLAY_TOK_CAP];
static char *g_rres[REPLAY_TOK_CAP];
static double g_rexp[REPLAY_TOK_CAP];
static double g_rnum[REPLAY_TOK_CAP];
static XLOPER12 g_rcells[4][REPLAY_CELLS];
static XLOPER12 g_rarg[6];

/* Splits s at each separator in place; returns the number of items. */
static size_t split_at(char *s, char sep, char **items, size_t cap)
{
    size_t n = 0U;
    items[n++] = s;
    for (; *s != '\0'; s++) {
        if (*s == sep && n < cap) {
            *s = '\0';
            items[n++] = s + 1;
        }
    }
    return n;
}

static int hex_value(char c)
{
    if (c >= '0' && c <= '9') {
        return c - '0';
    }
    if (c >= 'a' && c <= 'f') {
        return c - 'a' + 10;
    }
    return -1;
}

/* 16 hex digits to the double with those bits. Returns 0 for a bad item (also "-"). */
static int parse_bits(const char *s, double *out)
{
    uint64_t u = 0U;
    for (size_t i = 0; i < 16U; i++) {
        const int h = hex_value(s[i]);
        if (h < 0) {
            return 0;
        }
        u = (u << 4U) | (uint64_t)h;
    }
    if (s[16] != '\0') {
        return 0;
    }
    (void)memcpy(out, &u, sizeof *out);
    return 1;
}

static int parse_int(const char *s, size_t *out)
{
    if (s[0] != 'i' && s[0] != 'n') {
        return 0;
    }
    size_t v = 0U;
    size_t i = 1U;
    if (s[i] == '\0') {
        return 0;
    }
    for (; s[i] >= '0' && s[i] <= '9'; i++) {
        v = (v * 10U) + (size_t)(s[i] - '0');
    }
    *out = v;
    return s[i] == '\0';
}

/* The text of a "t" item: hex bytes to characters. */
static int parse_text(const char *s, char *dst, size_t cap)
{
    size_t k = 0U;
    if (s[0] != 't') {
        return 0;
    }
    for (size_t i = 1U; s[i] != '\0' && s[i + 1U] != '\0'; i += 2U) {
        const int hi = hex_value(s[i]);
        const int lo = hex_value(s[i + 1U]);
        if (hi < 0 || lo < 0 || k + 1U >= cap) {
            return 0;
        }
        dst[k++] = (char)((hi * 16) + lo);
    }
    dst[k] = '\0';
    return 1;
}

/* Reads a slice at tok[*pos]: its length, then count items of floats (per = floats per item). */
static int take_floats(char **tok, size_t ntok, size_t *pos, size_t per, double *dst, size_t *items)
{
    size_t n = 0U;
    if (*pos >= ntok || !parse_int(tok[*pos], &n) || tok[*pos][0] != 'n') {
        return 0;
    }
    (*pos)++;
    if (n * per > REPLAY_TOK_CAP || *pos + (n * per) > ntok) {
        return 0;
    }
    for (size_t i = 0; i < n * per; i++) {
        if (!parse_bits(tok[*pos + i], &dst[i])) {
            return 0;
        }
    }
    *pos += n * per;
    *items = n;
    return 1;
}

static int take_sizes(char **tok, size_t ntok, size_t *pos, double *dst, size_t *items)
{
    size_t n = 0U;
    if (*pos >= ntok || !parse_int(tok[*pos], &n) || tok[*pos][0] != 'n') {
        return 0;
    }
    (*pos)++;
    if (n > REPLAY_TOK_CAP || *pos + n > ntok) {
        return 0;
    }
    for (size_t i = 0; i < n; i++) {
        size_t v = 0U;
        if (tok[*pos + i][0] != 'i' || !parse_int(tok[*pos + i], &v)) {
            return 0;
        }
        dst[i] = (double)v;
    }
    *pos += n;
    *items = n;
    return 1;
}

static int kind_index(const char *name)
{
    static const char *const names[] = {"dct1", "dct2", "dct3", "dct4", "dst1", "dst2", "dst3", "dst4"};
    for (int i = 0; i < 8; i++) {
        if (strcmp(name, names[i]) == 0) {
            return i;
        }
    }
    return -1;
}

/* The axis kind of a mixed transform: none 0, fft 1, a real kind 3 plus its index. */
static int axis_index(const char *name)
{
    if (strcmp(name, "none") == 0) {
        return 0;
    }
    if (strcmp(name, "fft") == 0) {
        return 1;
    }
    const int k = kind_index(name);
    return k < 0 ? -1 : 3 + k;
}

static void make_range(XLOPER12 *m, XLOPER12 *cells, const double *v, size_t rows, size_t cols)
{
    multi_of(m, cells, v, (int)rows, (int)cols);
}

static void report(replay_stats *st, const char *label, const char *why)
{
    st->differences++;
    if (st->differences <= REPLAY_SHOW) {
        (void)printf("DIFF: %s: %s\n", label, why);
    }
}

/* Compares a result with the expected bits: rows x cols numbers (skipping none). */
static int same_numbers(const XLOPER12 *r, const double *want, size_t count)
{
    if (r == NULL || r->xltype != xltypeMulti || (size_t)r->val.array.rows * (size_t)r->val.array.columns != count) {
        return 0;
    }
    for (size_t i = 0; i < count; i++) {
        const XLOPER12 *c = &r->val.array.lparray[i];
        if (c->xltype != xltypeNum || !bits_equal(c->val.num, want[i])) {
            return 0;
        }
    }
    return 1;
}

typedef struct replay_ctx {
    HMODULE dll;
    replay_stats *stats;
    const char *label;
    size_t nargs;
    size_t nres;
    int status;
} replay_ctx;

/* Looks the UDF up and stores its pointer in *dst; a name that is not registered counts and gives 0. */
static int find_udf(const replay_ctx *c, const char *name, void *dst)
{
    FARPROC p = GetProcAddress(c->dll, name);
    if (p == NULL) {
        c->stats->unregistered++;
        return 0;
    }
    (void)memcpy(dst, (const void *)&p, sizeof p);
    return 1;
}

/* Checks the result of a row: a status other than 0 gives the mapped error. */
static void finish_row(const replay_ctx *c, const XLOPER12 *r, const double *want, size_t count)
{
    c->stats->replayed++;
    if (c->status != 0) {
        const int32_t code = c->status == 1 ? xlerrNum : xlerrValue;
        if (!is_err(r, code)) {
            report(c->stats, c->label, "expected the mapped error");
        }
        return;
    }
    if (!same_numbers(r, want, count)) {
        report(c->stats, c->label, "bits differ");
    }
}

static int parse_results(const replay_ctx *c, size_t *count)
{
    size_t n = 0U;
    if (c->status != 0 || (c->nres == 1U && strcmp(g_rres[0], "-") == 0)) {
        *count = 0U;
        return 1;
    }
    for (; n < c->nres; n++) {
        if (!parse_bits(g_rres[n], &g_rexp[n])) {
            return 0;
        }
    }
    *count = n;
    return 1;
}

static void replay_polar(const replay_ctx *c)
{
    double v[5];
    for (size_t i = 0; i < 5U; i++) {
        if (c->nargs != 5U || !parse_bits(g_rargs[i], &v[i])) {
            report(c->stats, c->label, "cannot read arguments");
            return;
        }
    }
    udf2 f = NULL;
    if (find_udf(c, "xll_polar", (void *)&f) == 0) {
        return;
    }
    size_t nres = 0U;
    if (!parse_results(c, &nres)) {
        report(c->stats, c->label, "cannot read results");
        return;
    }
    make_range(&g_rarg[0], g_rcells[0], v, 1U, 2U);
    make_range(&g_rarg[1], g_rcells[1], &v[2], 1U, 3U);
    finish_row(c, f(&g_rarg[0], &g_rarg[1]), g_rexp, nres);
}

/* The complex rows of a fixture: x as a n x 2 range. */
static int complex_arg(const replay_ctx *c, size_t *pos, XLOPER12 *dst, XLOPER12 *cells, size_t *n)
{
    if (!take_floats(g_rargs, c->nargs, pos, 2U, g_rnum, n) || *n == 0U || 2U * *n > REPLAY_CELLS) {
        return 0;
    }
    make_range(dst, cells, g_rnum, *n, 2U);
    return 1;
}

static int text_arg(const replay_ctx *c, size_t pos, char *dst, size_t cap)
{
    return pos < c->nargs && parse_text(g_rargs[pos], dst, cap);
}

static int too_big(const replay_ctx *c, size_t n)
{
    if (n > 1024U) {
        c->stats->too_big++;
        return 1;
    }
    return 0;
}

static double norm_number(const char *name)
{
    if (strcmp(name, "backward") == 0) {
        return 0.0;
    }
    return strcmp(name, "ortho") == 0 ? 1.0 : 2.0;
}

static void replay_dft(const replay_ctx *c)
{
    char way[16];
    char norm[16];
    size_t n = 0U;
    size_t pos = 2U;
    if (!text_arg(c, 0U, way, sizeof way) || !text_arg(c, 1U, norm, sizeof norm) ||
        !complex_arg(c, &pos, &g_rarg[0], g_rcells[0], &n)) {
        report(c->stats, c->label, "cannot read arguments");
        return;
    }
    if (too_big(c, n)) {
        return;
    }
    udf3 f = NULL;
    if (find_udf(c, "xll_fft", (void *)&f) == 0) {
        return;
    }
    size_t nres = 0U;
    if (!parse_results(c, &nres)) {
        report(c->stats, c->label, "cannot read results");
        return;
    }
    num_cell(&g_rarg[1], strcmp(way, "forward") == 0 ? 0.0 : 1.0);
    num_cell(&g_rarg[2], norm_number(norm));
    finish_row(c, f(&g_rarg[0], &g_rarg[1], &g_rarg[2]), g_rexp, nres);
}

/* The uncertainty rows: x is 1 + 0i for each sample; the results are the variances. */
static void replay_dft_u(const replay_ctx *c)
{
    char way[16];
    size_t n = 0U;
    size_t pos = 1U;
    if (!text_arg(c, 0U, way, sizeof way) || !complex_arg(c, &pos, &g_rarg[1], g_rcells[1], &n)) {
        report(c->stats, c->label, "cannot read arguments");
        return;
    }
    if (too_big(c, n)) {
        return;
    }
    udf4 f = NULL;
    if (find_udf(c, "xll_fft_u", (void *)&f) == 0) {
        return;
    }
    size_t nres = 0U;
    if (!parse_results(c, &nres)) {
        report(c->stats, c->label, "cannot read results");
        return;
    }
    for (size_t i = 0; i < n; i++) {
        g_rnum[2U * i] = 1.0;
        g_rnum[(2U * i) + 1U] = 0.0;
    }
    make_range(&g_rarg[0], g_rcells[0], g_rnum, n, 2U);
    const int inverse = strcmp(way, "forward") != 0;
    num_cell(&g_rarg[2], inverse ? 1.0 : 0.0);
    num_cell(&g_rarg[3], 0.0);
    const XLOPER12 *r = f(&g_rarg[0], &g_rarg[1], &g_rarg[2], &g_rarg[3]);
    c->stats->replayed++;
    if (c->status != 0) {
        if (!is_err(r, c->status == 1 ? xlerrNum : xlerrValue)) {
            report(c->stats, c->label, "expected the mapped error");
        }
        return;
    }
    const double factor = (double)n;
    const double back = inverse ? factor * factor : 1.0;
    int ok = r->xltype == xltypeMulti && (size_t)r->val.array.rows == n && r->val.array.columns == 5 && nres == 3U * n;
    for (size_t i = 0; ok && i < n; i++) {
        for (size_t k = 0; k < 3U; k++) {
            const double got = r->val.array.lparray[(5U * i) + 2U + k].val.num;
            ok = ok && bits_equal(got * back, g_rexp[(3U * i) + k]);
        }
    }
    if (!ok) {
        report(c->stats, c->label, "variance bits differ");
    }
}

static void replay_rfft(const replay_ctx *c)
{
    size_t n = 0U;
    size_t pos = 0U;
    if (!take_floats(g_rargs, c->nargs, &pos, 1U, g_rnum, &n) || n == 0U) {
        report(c->stats, c->label, "cannot read arguments");
        return;
    }
    if (too_big(c, n)) {
        return;
    }
    udf2 f = NULL;
    size_t nres = 0U;
    if (find_udf(c, "xll_rfft", (void *)&f) == 0) {
        return;
    }
    if (!parse_results(c, &nres)) {
        report(c->stats, c->label, "cannot read results");
        return;
    }
    make_range(&g_rarg[0], g_rcells[0], g_rnum, n, 1U);
    num_cell(&g_rarg[1], 0.0);
    finish_row(c, f(&g_rarg[0], &g_rarg[1]), g_rexp, nres);
}

static void replay_real(const replay_ctx *c)
{
    char name[16];
    size_t n = 0U;
    size_t pos = 1U;
    if (!text_arg(c, 0U, name, sizeof name) || kind_index(name) < 0 ||
        !take_floats(g_rargs, c->nargs, &pos, 1U, g_rnum, &n) || n == 0U) {
        report(c->stats, c->label, "cannot read arguments");
        return;
    }
    if (too_big(c, n)) {
        return;
    }
    udf3 f = NULL;
    size_t nres = 0U;
    if (find_udf(c, "xll_real_transform", (void *)&f) == 0) {
        return;
    }
    if (!parse_results(c, &nres)) {
        report(c->stats, c->label, "cannot read results");
        return;
    }
    make_range(&g_rarg[0], g_rcells[0], g_rnum, n, 1U);
    num_cell(&g_rarg[1], (double)kind_index(name));
    num_cell(&g_rarg[2], 0.0);
    finish_row(c, f(&g_rarg[0], &g_rarg[1], &g_rarg[2]), g_rexp, nres);
}

/* The axis kind names of a mixed row: n, the count, then one text for each axis. */
static int take_kind_names(const replay_ctx *c, size_t *pos, double *dst, size_t *count)
{
    char name[16];
    size_t cnt = 0U;
    if (*pos >= c->nargs || g_rargs[*pos][0] != 'n' || !parse_int(g_rargs[*pos], &cnt) || cnt > 32U ||
        *pos + 1U + cnt > c->nargs) {
        return 0;
    }
    for (size_t i = 0; i < cnt; i++) {
        if (!parse_text(g_rargs[*pos + 1U + i], name, sizeof name) || axis_index(name) < 0) {
            return 0;
        }
        dst[i] = (double)axis_index(name);
    }
    *pos += 1U + cnt;
    *count = cnt;
    return 1;
}

/* fftn (axes are whole numbers) and the mixed transform (axes are kind names). */
static void replay_axes(const replay_ctx *c, int mixed)
{
    static double axes[64];
    static double shape[64];
    size_t ns = 0U;
    size_t na = 0U;
    size_t n = 0U;
    size_t pos = 0U;
    int ok = take_sizes(g_rargs, c->nargs, &pos, shape, &ns) && ns > 0U && ns <= 32U;
    if (ok && mixed == 0) {
        ok = take_sizes(g_rargs, c->nargs, &pos, axes, &na) && na <= 32U;
    } else if (ok) {
        ok = take_kind_names(c, &pos, axes, &na);
    }
    if (!ok || !complex_arg(c, &pos, &g_rarg[0], g_rcells[0], &n)) {
        report(c->stats, c->label, "cannot read arguments");
        return;
    }
    if (too_big(c, n)) {
        return;
    }
    udf5 f5 = NULL;
    udf4 f4 = NULL;
    void *slot = mixed != 0 ? (void *)&f4 : (void *)&f5;
    if (find_udf(c, mixed != 0 ? "xll_transform_axes" : "xll_fftn", slot) == 0) {
        return;
    }
    size_t nres = 0U;
    if (!parse_results(c, &nres)) {
        report(c->stats, c->label, "cannot read results");
        return;
    }
    make_range(&g_rarg[1], g_rcells[1], shape, 1U, ns);
    make_range(&g_rarg[2], g_rcells[2], axes, 1U, na);
    num_cell(&g_rarg[3], 0.0);
    num_cell(&g_rarg[4], 0.0);
    if (mixed != 0) {
        finish_row(c, f4(&g_rarg[0], &g_rarg[1], &g_rarg[2], &g_rarg[3]), g_rexp, nres);
    } else {
        finish_row(c, f5(&g_rarg[0], &g_rarg[1], &g_rarg[2], &g_rarg[3], &g_rarg[4]), g_rexp, nres);
    }
}

static void replay_freq(const replay_ctx *c, int real)
{
    size_t n = 0U;
    double spacing = 0.0;
    if (c->nargs != 2U || !parse_int(g_rargs[0], &n) || !parse_bits(g_rargs[1], &spacing)) {
        report(c->stats, c->label, "cannot read arguments");
        return;
    }
    udf2 f = NULL;
    size_t nres = 0U;
    if (find_udf(c, real != 0 ? "xll_rfftfreq" : "xll_fftfreq", (void *)&f) == 0) {
        return;
    }
    if (!parse_results(c, &nres)) {
        report(c->stats, c->label, "cannot read results");
        return;
    }
    num_cell(&g_rarg[0], (double)n);
    num_cell(&g_rarg[1], spacing);
    finish_row(c, f(&g_rarg[0], &g_rarg[1]), g_rexp, nres);
}

/* The rule for integers above 2^53: the UDF gives #NUM! and the replay skips these rows. */
static void replay_next_fast_len(const replay_ctx *c)
{
    size_t n = 0U;
    size_t want = 0U;
    if (c->nargs != 1U || !parse_int(g_rargs[0], &n) || (c->status == 0 && (c->nres != 1U || !parse_int(g_rres[0], &want)))) {
        report(c->stats, c->label, "cannot read the row");
        return;
    }
    if ((double)n > 9007199254740992.0) {
        c->stats->too_big++;
        return;
    }
    udf1 f = NULL;
    if (find_udf(c, "xll_next_fast_len", (void *)&f) == 0) {
        return;
    }
    num_cell(&g_rarg[0], (double)n);
    const XLOPER12 *r = f(&g_rarg[0]);
    c->stats->replayed++;
    if (c->status != 0) {
        if (!is_err(r, c->status == 1 ? xlerrNum : xlerrValue)) {
            report(c->stats, c->label, "expected the mapped error");
        }
    } else if (r->xltype != xltypeNum || !bits_equal(r->val.num, (double)want)) {
        report(c->stats, c->label, "length differs");
    }
}

static void replay_line(const replay_ctx *c, const char *name)
{
    if (strcmp(name, "polar") == 0) {
        replay_polar(c);
    } else if (strcmp(name, "dft") == 0) {
        replay_dft(c);
    } else if (strcmp(name, "dft_u") == 0) {
        replay_dft_u(c);
    } else if (strcmp(name, "rfft") == 0) {
        replay_rfft(c);
    } else if (strcmp(name, "real_transform") == 0) {
        replay_real(c);
    } else if (strcmp(name, "fftn") == 0) {
        replay_axes(c, 0);
    } else if (strcmp(name, "mixed") == 0) {
        replay_axes(c, 1);
    } else if (strcmp(name, "fftfreq") == 0) {
        replay_freq(c, 0);
    } else if (strcmp(name, "rfftfreq") == 0) {
        replay_freq(c, 1);
    } else if (strcmp(name, "next_fast_len") == 0) {
        replay_next_fast_len(c);
    } else {
        c->stats->unregistered++;
    }
}

/* Replays a results file. A missing file or a missing END line fails. */
static void run_replay(HMODULE dll, const char *path)
{
    replay_stats st = {0U, 0U, 0U, 0U, 0U};
    unsigned declared = 0U;
    int saw_end = 0;
    FILE *f = fopen(path, "r");
    check(f != NULL, "replay: the results file exists");
    if (f == NULL) {
        return;
    }
    while (fgets(g_rline, (int)sizeof g_rline, f) != NULL) {
        char *fields[8];
        const size_t len = strlen(g_rline);
        if (len > 0U && g_rline[len - 1U] == '\n') {
            g_rline[len - 1U] = '\0';
        }
        const size_t nf = split_at(g_rline, '\t', fields, 8U);
        if (strcmp(fields[0], "END") == 0 && nf == 2U) {
            declared = (unsigned)strtoul(fields[1], NULL, 10);
            saw_end = 1;
            continue;
        }
        if (strcmp(fields[0], "R") != 0 || nf != 8U) {
            continue;
        }
        st.lines++;
        replay_ctx c;
        c.dll = dll;
        c.stats = &st;
        c.label = fields[3];
        c.status = (int)strtol(fields[6], NULL, 10);
        c.nargs = split_at(fields[4], ',', g_rargs, REPLAY_TOK_CAP);
        c.nres = split_at(fields[5], ',', g_rres, REPLAY_TOK_CAP);
        const char *colon = strchr(fields[3], ':');
        char name[32];
        const size_t nl = colon != NULL ? (size_t)(colon - fields[3]) : 0U;
        if (nl == 0U || nl >= sizeof name) {
            report(&st, fields[3], "bad name");
            continue;
        }
        (void)memcpy(name, fields[3], nl);
        name[nl] = '\0';
        replay_line(&c, name);
    }
    (void)fclose(f);
    check(saw_end != 0 && declared == st.lines, "replay: END line matches the R lines");
    check(st.differences == 0U, "replay: every replayed row has the same bits or the mapped error");
    (void)printf("replay: %u lines, %u replayed, %u not registered, %u skipped (size or 2^53), %u differences\n",
                 st.lines, st.replayed, st.unregistered, st.too_big, st.differences);
}

#endif /* RM_XLL_TEST_REPLAY_H */
