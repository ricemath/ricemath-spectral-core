Plan: add perl/ dist (6 files), Perl gate steps, AGENTS item. Gate tools required per owner rule 2026-12-04, so a missing tool fails.
Wrote all files; 00-dist.t passes under prove. perlcritic/perltidy not runnable in this sandbox; FFI::Platypus missing so the gate prove step fails here by the required-tools rule.
