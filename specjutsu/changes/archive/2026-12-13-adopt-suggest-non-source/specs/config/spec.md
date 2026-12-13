## ADDED Requirements

### Requirement: Adopt declares infrastructure and build tooling as non_source
`sj adopt` SHALL detect infrastructure and build tools from their files, anywhere in the
repository outside ignored folders, and write a fixed set of `non_source` globs for each
tool it detects:

- SST, detected by a file named `sst.config.ts`: `**/sst.config.ts`, `**/sst-env.d.ts`.
- Terraform, detected by a file ending in `.tf`: `**/*.tf`, `**/.terraform.lock.hcl`.
- AWS CDK, detected by a file named `cdk.json`: `**/cdk.json`, `**/cdk.context.json`.
- Docker, detected by a file named `Dockerfile`, `Dockerfile.<suffix>`,
  `docker-compose*.yml`, `docker-compose*.yaml`, `compose.yml` or `compose.yaml`:
  `**/Dockerfile`, `**/Dockerfile.*`, `**/.dockerignore`, `**/docker-compose*.yml`,
  `**/docker-compose*.yaml`, `**/compose.yml`, `**/compose.yaml`.

Globs SHALL be written in the tool order above, each glob once. With no tool detected,
the config SHALL have no `non_source` key. Detection SHALL skip files ignored by
`.gitignore` in a git repository, hidden files and folders (such as `.devcontainer/`), and
files under `node_modules`, `.venv`, `venv`, `target`, `.git`,
`.terraform`, `cdk.out` and `.sst`. The CDK app's own code SHALL stay source. For each
detected tool adopt SHALL print one note on stderr, in both `--dry-run` and write mode,
naming the tool and its globs.

#### Scenario: CONF-051 SST config and its generated types become non_source
- **WHEN** `sj adopt --dry-run` runs in a repository with a root `package.json` depending on `vitest`, a root `sst.config.ts` and `packages/web/sst-env.d.ts`
- **THEN** the printed config has `non_source = ["**/sst.config.ts", "**/sst-env.d.ts"]`, and the gate's classifier built from it treats `sst.config.ts` and `packages/web/sst-env.d.ts` as non-implementation files

#### Scenario: CONF-052 Terraform files become non_source
- **WHEN** `sj adopt --dry-run` runs in a repository with a root `Cargo.toml` and `infra/main.tf`
- **THEN** the printed config has `non_source = ["**/*.tf", "**/.terraform.lock.hcl"]`

#### Scenario: CONF-053 CDK config is non_source and its app stays source
- **WHEN** `sj adopt --dry-run` runs in a repository with a root `package.json` depending on `vitest`, `infra/cdk.json`, `infra/bin/app.ts` and `infra/lib/api-stack.ts`
- **THEN** the printed config has `non_source = ["**/cdk.json", "**/cdk.context.json"]`, the classifier built from it treats `infra/lib/api-stack.ts` as an implementation file, and adopt prints `note    non_source: CDK app code in infra stays source; add its folders to non_source if it will have no scenarios`

#### Scenario: CONF-054 Docker files become non_source
- **WHEN** `sj adopt --dry-run` runs in a repository with a root `Cargo.toml`, a root `Dockerfile` and `services/api/docker-compose.dev.yml`
- **THEN** the printed config has `non_source = ["**/Dockerfile", "**/Dockerfile.*", "**/.dockerignore", "**/docker-compose*.yml", "**/docker-compose*.yaml", "**/compose.yml", "**/compose.yaml"]`

#### Scenario: CONF-055 Several tools combine in a fixed order and none means no key
- **WHEN** `sj adopt --dry-run` runs in a repository with a root `Cargo.toml`, `compose.yaml`, `infra/b/main.tf`, `infra/a/main.tf` and `sst.config.ts`, and again in a repository with only a root `Cargo.toml`
- **THEN** the first config's `non_source` lists the two SST globs, then the two Terraform globs, then the seven Docker globs, each once; and the second config has no `non_source` key

#### Scenario: CONF-056 Adopt names each tool's globs in a note
- **WHEN** `sj adopt` runs, without `--dry-run`, in a repository with a root `Cargo.toml` and `infra/main.tf`
- **THEN** the written `specjutsu.toml` has `non_source = ["**/*.tf", "**/.terraform.lock.hcl"]` and stderr has the line `note    non_source: Terraform detected: **/*.tf, **/.terraform.lock.hcl (need no scenario; remove any you want specified)`

#### Scenario: CONF-057 Ignored, vendored and tool-output folders do not trigger detection
- **WHEN** `sj adopt --dry-run` runs in a git repository with a root `Cargo.toml`, `infra/main.tf`, a `.gitignore` listing `build/`, and the files `build/Dockerfile`, `node_modules/pkg/sst.config.ts`, `.terraform/modules/vpc/main.tf` and `cdk.out/asset.abc123/Dockerfile`
- **THEN** the printed config has `non_source = ["**/*.tf", "**/.terraform.lock.hcl"]`, with no SST or Docker glob
