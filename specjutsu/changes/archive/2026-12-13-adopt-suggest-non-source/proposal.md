## Why

A user's pull request added only `sst.config.ts` and the `sst-env.d.ts` files SST
generates, and `sj gate` failed it with `unspecified change`. The project could have
listed those files in a top-level `non_source = [...]`, but nothing told them so, and
`sj adopt` always writes an empty `non_source` even when it can see the tool in the
repository. Infrastructure and container files are the most common files that are not
product code yet fall through the gate's built-in non-source list.

`sj adopt` already reads manifests and config files to detect test runners and helper
folders without running any tool. It can detect infrastructure and build tooling the same
way and write sensible `non_source` globs for it, with a note per tool so the user sees what
was excluded and can remove anything they do want specified. The fix hint and the
`excluded N files by non_source` line are a separate change (`gate-explain-unspecified`).

## What Changes

- `sj adopt` detects SST (`sst.config.ts`), Terraform (`*.tf`), AWS CDK (`cdk.json`) and
  Docker (`Dockerfile`, `Dockerfile.*`, `docker-compose*.yml|yaml`, `compose.yml|yaml`)
  anywhere in the repository, skipping the folders it already skips plus `.terraform`,
  `cdk.out` and `.sst`, as well as hidden folders, and honouring `.gitignore` in a git
  repository.
- For each detected tool it writes a fixed set of globs to `non_source` in the generated
  `specjutsu.toml`, in a fixed tool order, each glob once. With no tool detected the key is
  left out, as today.
- For AWS CDK only `cdk.json` and `cdk.context.json` are excluded: the CDK app is
  TypeScript or Python with its own tests, so it stays source, and adopt says so in a note.
- Adopt prints one stderr note per detected tool naming its globs, in both `--dry-run` and
  write mode. `--dry-run` shows the globs in the printed config and writes nothing.
- README: the `sj adopt` and `non_source` sections describe the detection.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `config`: a new requirement, "Adopt declares infrastructure and build tooling as
  non_source" (CONF-051..057).

## Impact

- `crates/sj-core/src/adopt.rs`: a detection pass over the repository and the
  `non_source` field of the detected config; notes per tool.
- `crates/sj-cli/src/main.rs`: no change expected; notes already go to stderr in both modes.
- No new dependencies; no change to the gate or to `Classifier`.
- README `sj adopt` and `non_source` sections; CHANGELOG.
