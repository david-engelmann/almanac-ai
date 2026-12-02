# Findings reference

Every divergence almanac reports is a finding with a kind, a
severity, an optional catalog entry, and a detail line. This page
lists every finding kind the shipped code can emit, read from
crates/almanac-core/src. A kind listed with two severities is
raised at either one, depending on what diverged.

## Severities and exit codes

| Severity | Meaning |
| --- | --- |
| CRITICAL | Always fails. The catalog and what it describes no longer agree, for example an announced tool the server no longer serves. |
| MAJOR | Fails the run at the default fail severity. A check run with `--fail-at critical` reports it without failing. |
| MINOR | Reported. Fails a check run only at `--fail-at minor`. |

check exits 1 when any finding is at or above the fail severity,
which is MAJOR unless `--fail-at minor` or `--fail-at critical`
names another, and exits 0 otherwise. validate applies the same
rule with the fail severity fixed at MAJOR. A run that could not
complete, such as an unknown flag or a site with no catalog to
read, exits 2.

The report's counts object also carries an INFO key, which no
current finding kind is emitted at, so it always reads 0.

## Finding kinds

The module column names the file in crates/almanac-core/src that
raises the kind: validate.rs for catalog and trust manifest
checks, drift.rs for comparisons between the published catalog,
the baseline and the live surface.

| Kind | Severity | Module |
| --- | --- | --- |
| a2a-capabilities-changed | MAJOR | drift.rs |
| a2a-card-unreadable | CRITICAL | drift.rs |
| a2a-description-changed | MINOR | drift.rs |
| a2a-interfaces-changed | MAJOR | drift.rs |
| a2a-modes-changed | MAJOR | drift.rs |
| a2a-skill-changed | MAJOR | drift.rs |
| a2a-skill-description-changed | MINOR | drift.rs |
| a2a-skill-removed | MAJOR | drift.rs |
| a2a-skill-unannounced | CRITICAL | drift.rs |
| agents-json-mismatch | MINOR | drift.rs |
| agents-json-unreadable | MINOR | drift.rs |
| announced-tool-missing | CRITICAL | drift.rs |
| authentication-changed | MAJOR | drift.rs |
| capabilities-changed | MAJOR | drift.rs |
| card-divergence | CRITICAL, MAJOR | drift.rs |
| catalog-baseline-divergence | CRITICAL | drift.rs |
| catalog-media-type | MINOR | drift.rs |
| catalog-served-differs | MAJOR | drift.rs |
| declared-display-changed | MINOR | drift.rs |
| digest-format | MAJOR | validate.rs |
| digest-mismatch | CRITICAL | drift.rs |
| digest-missing | MINOR | validate.rs |
| entry-incomplete | MAJOR, MINOR | validate.rs |
| entry-shape | CRITICAL | drift.rs, validate.rs |
| legacy-only-catalog | MAJOR | drift.rs |
| openapi-components-changed | MAJOR | drift.rs |
| openapi-document-unreadable | CRITICAL | drift.rs |
| openapi-operation-changed | MAJOR | drift.rs |
| openapi-operation-description-changed | MINOR | drift.rs |
| openapi-operation-removed | MAJOR | drift.rs |
| openapi-operation-unannounced | CRITICAL | drift.rs |
| openapi-required-parameter-added | MAJOR | drift.rs |
| openapi-required-parameter-dropped | MINOR | drift.rs |
| openapi-servers-changed | MAJOR | drift.rs |
| path-divergence | CRITICAL, MAJOR | drift.rs, validate.rs |
| probe-failure | CRITICAL | drift.rs |
| prompt-arguments-changed | MAJOR | drift.rs |
| prompt-description-changed | MINOR | drift.rs |
| prompt-set-changed | MAJOR | drift.rs |
| representative-queries | MINOR | validate.rs |
| resource-contents-changed | MAJOR | drift.rs |
| resource-metadata-changed | MINOR | drift.rs |
| resource-mime-changed | MAJOR | drift.rs |
| resource-read-failed | MAJOR | drift.rs |
| resource-set-changed | MAJOR | drift.rs |
| resource-template-metadata-changed | MINOR | drift.rs |
| resource-template-mime-changed | MAJOR | drift.rs |
| resource-template-set-changed | MAJOR | drift.rs |
| server-unreachable | CRITICAL | drift.rs |
| server-version-changed | MAJOR | drift.rs |
| skill-content-changed | MAJOR | drift.rs |
| suppression-expired | MAJOR | drift.rs |
| tool-description-changed | MINOR | drift.rs |
| tool-output-schema-changed | MAJOR | drift.rs |
| tool-schema-changed | MAJOR | drift.rs |
| trust-manifest-attestation-mismatch | CRITICAL | validate.rs |
| trust-manifest-attestation-unbound | CRITICAL | validate.rs |
| trust-manifest-attestation-unverified | MINOR | validate.rs |
| trust-manifest-cross-origin-unbound | CRITICAL | drift.rs |
| trust-manifest-expired | MAJOR | validate.rs |
| trust-manifest-expiring | MINOR | validate.rs |
| trust-manifest-identity-unbound | CRITICAL | validate.rs |
| trust-manifest-identity-unverified | MINOR | validate.rs |
| trust-manifest-removed | CRITICAL | drift.rs |
| trust-manifest-shape | MAJOR, MINOR | validate.rs |
| trust-manifest-signature-invalid | CRITICAL | validate.rs |
| trust-manifest-signature-unattempted | MINOR | validate.rs |
| trust-manifest-signature-unverified | MINOR | validate.rs |
| trust-manifest-subject-mismatch | CRITICAL | validate.rs |
| unannounced-skill-served | CRITICAL | drift.rs |
| unannounced-tool-served | CRITICAL | drift.rs |
| urn-not-anchored | CRITICAL | drift.rs, validate.rs |
