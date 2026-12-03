# almanac docs

| Page | What it covers |
| --- | --- |
| [WHY-ALMANAC.md](WHY-ALMANAC.md) | The problem, why it matters now, the mechanism, and measured results with the commands that reproduce them. |
| [DESIGN.md](DESIGN.md) | The design record: the problem, the format, the gate, and the amendments. |
| [HTTP-TRANSPORT.md](HTTP-TRANSPORT.md) | How the Streamable HTTP probe works and how check treats a protected surface. |
| [FINDINGS.md](FINDINGS.md) | Every finding kind, its severity, and the exit codes. |
| [../DECISIONS.md](../DECISIONS.md) | Decisions and named work, slice by slice. |
| [../examples/README.md](../examples/README.md) | Runnable demos with their captured output. |

## Examples

- [drift-demo.sh](../examples/drift-demo.sh) generates a catalog
  from a stdio fixture server, checks it clean, then checks it
  against a twin with one renamed tool. Output:
  [drift-demo.out](../examples/drift-demo.out).
- [skill-edit-gate.sh](../examples/skill-edit-gate.sh) generates a
  catalog with a skill, checks it offline, edits the published
  SKILL.md and checks again, then regenerates and checks clean.
  Output:
  [skill-edit-gate.out](../examples/skill-edit-gate.out).
- [validate-demo.sh](../examples/validate-demo.sh) generates a
  catalog, validates it clean, then points one entry at another
  domain on the ARD path only and validates again. Output:
  [validate-demo.out](../examples/validate-demo.out).
- [migrate-demo.sh](../examples/migrate-demo.sh) migrates a
  legacy-only site whose ai-catalog.json announces one tool the
  server no longer serves. Migrate exits 1 and names the dead tool,
  writes ard.json without it, plus the baseline, the server card
  and CI wiring, and the live check of the migrated site exits 0.
  Output: [migrate-demo.out](../examples/migrate-demo.out).

All four scripts run from the repository root and write only inside a
temporary directory.
