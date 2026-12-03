# Examples

Each script runs from the repository root. It builds the CLI and the stdio fixture servers, works only inside a temporary directory, and has the output captured from a real run committed beside it.

- [drift-demo.sh](drift-demo.sh) generates a catalog from a stdio fixture server, checks it clean, then checks it against a twin with one renamed tool. Output is in [drift-demo.out](drift-demo.out).
- [skill-edit-gate.sh](skill-edit-gate.sh) generates a catalog that announces a server and a skill, checks it offline, edits the published SKILL.md and checks again, then regenerates and checks clean. Output is in [skill-edit-gate.out](skill-edit-gate.out).
- [validate-demo.sh](validate-demo.sh) generates a catalog, validates it clean, then points one entry at another domain on the ARD path only and validates again. Output is in [validate-demo.out](validate-demo.out).
- [migrate-demo.sh](migrate-demo.sh) migrates a legacy only site whose ai-catalog.json announces one tool the server no longer serves. Output is in [migrate-demo.out](migrate-demo.out).

```sh
sh examples/drift-demo.sh
sh examples/skill-edit-gate.sh
sh examples/validate-demo.sh
sh examples/migrate-demo.sh
```
