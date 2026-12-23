Plan: add rfftn/irfftn/DCT5-8/DST5-8/Hartley/MDCT/WHT (+_u) to fortran, cobol, java, ada; check what exists first.
Fortran: gen raw interfaces from header via script, add wrappers+DCT5-8 consts+test; then java; cobol already has calls (check tests/docs); ada check.
fortran test written but gfortran run is not permitted here: unverified. next: java
java verified (tests, coverage, javadoc). next: cobol, ada, docs, changelog
docs next: cobol/fortran/java README, functions.md, CHANGELOG, then ada
