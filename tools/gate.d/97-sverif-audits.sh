# Regression tests and live corpus checks for the three remaining audits.
step "Independent check: wording, spec bounds and binding factors"
node --test tests/sverif/audits.mjs tests/sverif/complete_audits.mjs
node tools/sverif/audit.mjs documents
node tools/sverif/audit.mjs limits
node tools/sverif/audit.mjs bindings
