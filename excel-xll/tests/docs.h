#ifndef RM_XLL_TEST_DOCS_H
#define RM_XLL_TEST_DOCS_H

/*
 * Check of docs/excel-xll.md. The file is one unit with harness.c (harness.c includes it) and uses
 * its helpers: check, is_err, num_cell, multi_of, bind_symbol and the list g_expected.
 * It calls three UDFs of different modules and one error case, prints the lines, and compares them
 * with the text block after the marker line of the document. It also checks that the document
 * names every registered Excel id.
 */
#define DOCS_PATH "docs/excel-xll.md"
#define DOCS_MARKER "<!-- expected output of the XLL harness example -->"
#define DOCS_LINES 4U
#define DOCS_LINE_CAP 512U
#define DOCS_FILE_CAP 262144U

static char g_docs_text[DOCS_FILE_CAP];

/* Writes the cells of a result with 12 significant digits: "," between columns, ";" between rows. */
static void docs_format(const XLOPER12 *r, char *dst, size_t cap)
{
    size_t len = 0;
    dst[0] = '\0';
    if (is_err(r, xlerrNum)) {
        (void)snprintf(dst, cap, "#NUM!");
        return;
    }
    if (r->xltype == xltypeNum) {
        (void)snprintf(dst, cap, "%.12g", r->val.num);
        return;
    }
    if (r->xltype != xltypeMulti) {
        (void)snprintf(dst, cap, "#VALUE!");
        return;
    }
    for (int row = 0; row < r->val.array.rows; row++) {
        for (int col = 0; col < r->val.array.columns; col++) {
            const XLOPER12 *c = &r->val.array.lparray[(row * r->val.array.columns) + col];
            const char *sep = "";
            if (col > 0) {
                sep = ",";
            } else if (row > 0) {
                sep = ";";
            }
            const int w = snprintf(dst + len, cap - len, "%s%.12g", sep, c->val.num);
            if (w < 0 || (size_t)w >= cap - len) {
                return;
            }
            len += (size_t)w;
        }
    }
}

/* Builds the example lines through the exported UDFs. */
static void docs_example(HMODULE dll, char lines[DOCS_LINES][DOCS_LINE_CAP])
{
    char res[DOCS_LINE_CAP - 80U];
    udf1 f1 = NULL;
    udf2 f2 = NULL;
    XLOPER12 vc[4];
    XLOPER12 cc[3];
    XLOPER12 v;
    XLOPER12 c;
    XLOPER12 n;
    const double val[2] = {3.0, 4.0};
    const double var[3] = {0.25, 0.5, 0.125};
    const double xs[4] = {1.0, 2.0, 3.0, 4.0};
    for (size_t i = 0; i < DOCS_LINES; i++) {
        lines[i][0] = '\0';
    }
    if (bind_symbol(dll, "xll_polar", (void *)&f2) != 0) {
        multi_of(&v, vc, val, 1, 2);
        multi_of(&c, cc, var, 1, 3);
        docs_format(f2(&v, &c), res, sizeof res);
        (void)snprintf(lines[0], DOCS_LINE_CAP, "=SPECTRALCORE.POLAR({3,4},{0.25,0.5,0.125}) -> %s", res);
        const double zero[2] = {0.0, 0.0};
        const double zvar[3] = {0.0, 0.0, 0.0};
        multi_of(&v, vc, zero, 1, 2);
        multi_of(&c, cc, zvar, 1, 3);
        docs_format(f2(&v, &c), res, sizeof res);
        (void)snprintf(lines[3], DOCS_LINE_CAP, "=SPECTRALCORE.POLAR({0,0},{0,0,0}) -> %s", res);
    }
    if (bind_symbol(dll, "xll_next_fast_len", (void *)&f1) != 0) {
        num_cell(&n, 13.0);
        docs_format(f1(&n), res, sizeof res);
        (void)snprintf(lines[1], DOCS_LINE_CAP, "=SPECTRALCORE.NEXT_FAST_LEN(13) -> %s", res);
    }
    f2 = NULL;
    if (bind_symbol(dll, "xll_rfft", (void *)&f2) != 0) {
        XLOPER12 xc[4];
        multi_of(&v, xc, xs, 4, 1);
        num_cell(&n, 0.0);
        docs_format(f2(&v, &n), res, sizeof res);
        (void)snprintf(lines[2], DOCS_LINE_CAP, "=SPECTRALCORE.RFFT({1;2;3;4},0) -> %s", res);
    }
}

static void run_docs(HMODULE dll)
{
    char lines[DOCS_LINES][DOCS_LINE_CAP];
    docs_example(dll, lines);
    FILE *fp = fopen(DOCS_PATH, "rb");
    check(fp != NULL, "docs: " DOCS_PATH " can be read");
    if (fp == NULL) {
        return;
    }
    const size_t got = fread(g_docs_text, 1, sizeof g_docs_text - 1U, fp);
    (void)fclose(fp);
    g_docs_text[got] = '\0';
    for (size_t i = 0; i < sizeof g_expected / sizeof g_expected[0]; i++) {
        const int named = strstr(g_docs_text, g_expected[i].name) != NULL;
        check(named, "docs: the document names every Excel id");
        if (!named) {
            (void)printf("  missing in the document: %s\n", g_expected[i].name);
        }
    }
    const char *at = strstr(g_docs_text, DOCS_MARKER);
    check(at != NULL, "docs: the marker line is in the document");
    if (at == NULL) {
        return;
    }
    at = strchr(at, '\n');
    at = at != NULL ? strstr(at, "```text\n") : NULL;
    check(at != NULL, "docs: a text block follows the marker");
    if (at == NULL) {
        return;
    }
    at += strlen("```text\n");
    for (size_t i = 0; i < DOCS_LINES; i++) {
        const char *end = strchr(at, '\n');
        const size_t len = end != NULL ? (size_t)(end - at) : strlen(at);
        const int same = strlen(lines[i]) == len && strncmp(lines[i], at, len) == 0;
        check(same, "docs: example line equals the document");
        if (!same) {
            (void)printf("  line %u differs\n  document: %.*s\n  XLL:      %s\n", (unsigned)i + 1U, (int)len, at, lines[i]);
        }
        at = end != NULL ? end + 1 : at + len;
    }
    check(strncmp(at, "```", 3) == 0, "docs: the text block has the example lines only");
}

#endif /* RM_XLL_TEST_DOCS_H */
