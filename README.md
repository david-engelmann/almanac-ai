# almanac

almanac is a drift gate for agent discovery catalogs. A publisher's
catalog is the listing agents read before they ever reach the server,
published in the Agentic Resource Discovery format at
/.well-known/ard.json and on the legacy path at
/.well-known/ai-catalog.json. When the catalog and the server
disagree, agents get sent to tools that no longer exist and never
learn about the ones that do. almanac exists to catch that the moment
it happens.

## Run it from a clone

The script below builds the CLI and two small stdio fixture
servers, generates a catalog from the first, checks it clean,
then checks it against a twin whose one tool was renamed in
source. It writes only inside a temporary directory.

```sh
git clone https://github.com/david-engelmann/almanac-ai
cd almanac-ai
sh examples/drift-demo.sh
```

The clean check exits 0 with no findings. The renamed twin fails
the gate. This is the last step of the real output. The whole run
is in [examples/drift-demo.out](examples/drift-demo.out).

```text
$ almanac check --site site --command fixture_server_renamed
{
  "mode": "live",
  "counts": {
    "CRITICAL": 2,
    "INFO": 0,
    "MAJOR": 0,
    "MINOR": 0
  },
  "fail_at": "MAJOR",
  "findings": [
    {
      "severity": "CRITICAL",
      "kind": "announced-tool-missing",
      "entry": "urn:air:example.com:mcp:telorama",
      "detail": "catalog announces tool render_scene, live server does not serve it"
    },
    {
      "severity": "CRITICAL",
      "kind": "unannounced-tool-served",
      "entry": "urn:air:example.com:mcp:telorama",
      "detail": "live server serves tool render_scenes, catalog never announced it"
    }
  ]
}
exit 1
```

## Scope and boundaries

| almanac does | almanac does not |
| --- | --- |
| Generate the ARD catalog at /.well-known/ard.json and the legacy /.well-known/ai-catalog.json from one model | Remove the legacy path on its own |
| Record a baseline of what the server served at generation | Treat a broken gate as a pass. A check that could not run exits 2 |
| Compare catalog, baseline and live surface, and exit 1 at or above the chosen severity | Fetch remote documents on an offline check. Only a run with an HTTP target or --fetch-remote fetches |
| Probe a protected surface live with a credential from the environment | Take a credential from an argument or a file |
| Verify a legacy ai-catalog.json before migrating it | Silently carry or drop an entry that fails verification |

## Related repos

- [telorama](https://github.com/david-engelmann/telorama), the
  stdio MCP server the design gate's cheapest failure test ran
  against (docs/DESIGN.md, section 9).

## Docs

- [docs/WHY-ALMANAC.md](docs/WHY-ALMANAC.md), the problem, the
  mechanism and measured results with the commands that reproduce
  them.
- [docs/DESIGN.md](docs/DESIGN.md), the design record.
- [docs/HTTP-TRANSPORT.md](docs/HTTP-TRANSPORT.md), the Streamable
  HTTP probe and the authenticated path.
- [DECISIONS.md](DECISIONS.md), decisions and named work.
- [docs/FINDINGS.md](docs/FINDINGS.md), every finding kind, its
  severity, and the exit codes.
- [examples/README.md](examples/README.md), the runnable drift,
  skill edit, validate and migrate demos and their output. [docs/README.md](docs/README.md) indexes them.

## What it does

almanac generates a publisher catalog from a project's live server
surface and its skill files, writing the MCP server card as it goes,
and writes both paths from one model so the pair can never quietly
split. That generation run
also records a baseline of what the server served. Every later check
compares the published catalog, the baseline and the live surface,
and fails in CI when they diverge. A renamed tool, a tool the catalog
never announced, a changed input schema, a skill file edited after
generation, a catalog entry whose referenced artifact no longer
matches its recorded digest, each one is a named finding with a
severity, and the check exits nonzero at or above the severity the
publisher sets.

Generation is the on-ramp. The gate is the product.

## Commands

- generate writes the dual path catalog and the baseline from repo
  artifacts and the live surface. A protected surface is generated
  from its server card instead, with the authentication metadata
  recorded alongside, unless a publisher credential is available
  through the environment, in which case the surface is probed
  live and the baseline records what the walk actually served. OpenAPI documents the site serves are
  announced as API entries, and A2A agent cards as agent
  entries, and the baseline records their operations and
  skills so check can compare them fact by fact. A --name
  flag outranks every file source for the host name. The
  publisher's own almanac.toml speaks first among files
  for the host name and for an entry's description, tags,
  and queries, and can suppress an entry from the catalog
  outright with a recorded reason. Where no stronger source names the
  host or describes an entry, the repo's own manifests
  supply the words as the lowest confidence editorial
  source, flagged in the run's notes. The run ends by
  printing a generation report naming the entries it
  announced and which input produced each one, the files
  it wrote, the entries it suppressed with their
  reasons, and every note and warning the run produced.
  A site with no MCP surface is generated REST only,
  from its documents, agent cards, and skill alone,
  with no MCP entry and no server card.
- validate checks a catalog beyond schema, covering URN anchoring,
  exactly one of url or data per entry, representative query
  counts, dual path coherence and trust manifest shape and expiry.
- check is the drift gate for CI, in an offline repo mode and a live
  mode that probes the deployed surface. A protected surface is
  checked against its server card as declared evidence, or probed
  live when a publisher credential is available through the
  environment, and a refused credential is named in the run's
  output rather than silently falling back. A live run, or any run
  with --fetch-remote, also fetches the artifacts, OpenAPI
  documents and agent cards the catalog announces at URLs outside
  the site, so a document hosted on a docs domain is gated where
  it lives. A server card changed only in its display
  fields warns instead of failing its digest, because an
  editorial edit is not a replaced card. A fetching run also
  observes the media type the catalog itself is served with,
  and a type other than application/ard+json warns. It also
  cross checks the MCP endpoints a site's agents.json names
  against the ones the catalog announces, because two public
  claims about one surface should not disagree.
- migrate takes a publisher stranded on the legacy path, verifies
  their ai-catalog.json against the live surface and the site's
  own files instead of copying it, and emits the dual path pair,
  the baseline and the CI wiring for the entries that verify.
  Entries that fail verification are reported, never silently
  carried and never silently dropped.

## Use in CI

The gate ships as a composite GitHub Action in this repository.
A workflow step adopts it in its pinned form.

```yaml
- uses: david-engelmann/almanac-ai@v0.1.0
  with:
    site: .
    fail-at: major
```

The Action installs the pinned CLI and runs check against the
repository it stands in, and the reference resolves once the
first version tag is cut. The site input names the directory
holding the catalog and the baseline and defaults to the
repository root. The fail-at input sets the lowest severity
that fails the job and defaults to major. The target input
names a live surface to probe, and when it stays unset the
check resolves its endpoint from the catalog itself, probing
the endpoint it finds and falling back to the offline repo
mode only when the catalog names none. The
version input pins the CLI the Action installs and defaults
to 0.1.0, and moving it is a deliberate edit rather than a
change the gate absorbs silently. Check exits 0 when the
surface matches the baseline, 1 on drift at or above the
chosen severity, and 2 when the check itself could not run,
so a broken gate never reads as a passing one.

A repository that does not use the Action can build the CLI
from this source and run the same command as a step.

```sh
cargo install --path crates/almanac-cli --locked
almanac check --site . --fail-at major
```

## State

The design gate was confirmed on 2026-11-20 after a cheapest failure
test against a real shipping MCP server, where the clean check
passed with zero findings and six planted breaks were caught at
their expected severities. All four commands are built, with the
stdio and Streamable HTTP probes, the authenticated surface path,
generation from the server card for protected surfaces, trust
manifest verification, and the agents.json cross check. The
composite Action and the release workflow are in this repository.
The design record lives in docs/DESIGN.md and the decision record
in DECISIONS.md. No release exists yet.

## License

Dual licensed under MIT or Apache-2.0, at your option.
