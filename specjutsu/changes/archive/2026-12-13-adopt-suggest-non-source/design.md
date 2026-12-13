## Context

`sj adopt` (`crates/sj-core/src/adopt.rs`) walks the repository once for `package.json` and
`pyproject.toml`, builds packages and suites, and always sets `non_source: Vec::new()`.
`Config::to_toml` already leaves the key out when the list is empty. The gate's
`Classifier` puts `non_source` globs in its `never` set, which wins over a package's
`sources`, so a glob written there takes the file out of the unspecified-change rule.

The built-in rule (`is_impl_file`) excludes docs, media, manifests, lockfiles, CI and agent
folders, but not infrastructure or container files. A project with a root package whose
`sources` is `**` (any JS or Python root package) therefore has every `.tf`, `Dockerfile` and
`sst.config.ts` counted as implementation.

## Goals / Non-Goals

**Goals:**

- Adopt writes `non_source` globs for SST, Terraform, AWS CDK and Docker when it sees them.
- The user sees, per tool, what was excluded and can remove globs they want specified.
- Detection reads file names only and never runs a tool (as the rest of adopt).

**Non-Goals:**

- A `[gate].exclude` key or any change to the gate's classification (decided against).
- The fix hint and `excluded N files by non_source` line (`gate-explain-unspecified`).
- Keeping a hand-edited `non_source` on `sj adopt --force`: `--force` replaces the whole
  file today and still does.
- Other tools (Pulumi, Serverless, Helm, Kubernetes manifests, GitHub Actions are already
  covered by `.github`). Each can be added later as one more row in the same table.

## Decisions

**Write the globs directly, with a note per tool.** Adopt already writes guesses the user
reviews (suites, `setup`, `support`) and prints a note for each `support` glob (CONF-041).
Writing `non_source` the same way gives a config that passes the user's first infra-only PR.
Rejected: printing them only as suggestions, which leaves the reported failure in place for
everyone who doesn't read stderr; and a TOML comment block, which `to_toml` has no support
for and which a `--force` re-run would drop anyway.

**Repository-wide `**/` globs, not paths where the files were found.** A `.tf` file or a
`Dockerfile` is never product code wherever it sits, SST writes `sst-env.d.ts` into every
package, and a later folder (a second Terraform module, a new service's Dockerfile) should
not fail the gate. `**/name` also matches at the root, so `**/sst.config.ts` covers the
root config. Rejected: `infra/**`-style folder globs, which would also exclude any
application code that lives next to the infra files.

**A fixed glob set per tool, independent of which file triggered it.** Detecting Docker by a
`compose.yaml` still writes `**/Dockerfile` etc. This keeps output predictable and testable
and covers the files a project adds next. Rejected: writing only globs for kinds found,
which makes the second Dockerfile variant fail the gate.

**AWS CDK excludes only `cdk.json` and `cdk.context.json`.** The CDK app (`bin/`, `lib/`) is
ordinary TypeScript or Python with logic, commonly tested with `aws-cdk-lib/assertions`, and
its folder layout is set by the `app` command in `cdk.json`, which adopt would have to parse
and guess from. Excluding it silently would hide real code from the gate. Adopt prints a note
naming the `cdk.json` folder instead, so the user can add the app folders if they choose.
Rejected: excluding `<dir>/bin/**` and `<dir>/lib/**`, and parsing `cdk.json`'s `app`.
`cdk.out/` is build output and normally ignored; it is skipped during detection and not
listed.

**SST's `sst.config.ts` is excluded although it is code.** It is one declarative entry file
that SST evaluates, and `sst-env.d.ts` is generated. This is the case the user reported.

**Detection reuses adopt's walker.** One `ignore::WalkBuilder` pass (honouring `.gitignore`)
with `SKIP_DIRS` extended for detection by `.terraform`, `cdk.out` and `.sst`, whose contents
are downloaded modules or build output. The manifest scan can share the same pass. Tools are
held in a const table `(name, detect, globs)` in the order SST, Terraform, CDK, Docker; the
output order follows the table. Each tool is checked once (`any` over the files) and no two
rows share a glob, so each glob appears once by construction, with no dedupe step; a new row
must keep its globs disjoint from the others. CONF-055 therefore needs no code of its own: its
test is red on base, where adopt writes no `non_source`, and green on the table.

**Note format.** `non_source: <Tool> detected: <glob>, <glob> (need no scenario; remove any
you want specified)`, one per tool, after the existing notes, plus the CDK note. It matches
the `support:` note's shape and goes to stderr through the existing `note` prefix.

## Risks / Trade-offs

- [A project writes real logic in `sst.config.ts`] → the note names it; the user removes the
  glob. The gate still checks tests for everything else.
- [`**/Dockerfile.*` matches an unrelated file such as `Dockerfile.md`] → docs are already
  non-source; any other match is container build input anyway.
- [Walking the whole tree costs time in large repositories] → the walk already happens for
  manifests; detection adds a file-name check per entry, not a second walk.
- [More tools are requested] → one table row and one scenario each.
