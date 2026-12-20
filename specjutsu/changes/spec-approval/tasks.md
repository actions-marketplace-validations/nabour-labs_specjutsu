# Tasks

## 1. sj spec approve
Files: crates/sj-core/src/authoring/**, crates/sj-core/src/spec.rs, crates/sj-core/src/gate.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [x] 1.1 Approval file: hash, lines, write and print (SPEC-110, SPEC-111, SPEC-112)
- [x] 1.2 Refuse an invalid change or one with open questions (SPEC-113, SPEC-115, SPEC-116)
- [x] 1.3 Re-approval lists the differences via gate::classify (SPEC-114)

## 2. sj verify, sj status, sj next
Files: crates/sj-core/src/agent_loop/**, crates/sj-core/src/authoring/**, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [x] 2.1 Verify: spec-changed and unapproved by mode, with fix lines and JSON (LOOP-205..208)
- [x] 2.2 Skip small and bug changes (LOOP-209)
- [x] 2.3 Unreadable approval line (LOOP-210)
- [x] 2.4 Status line and JSON field (LOOP-211)
- [x] 2.5 Next warning line (LOOP-212)

## 3. Gate
Files: crates/sj-core/src/gate.rs, crates/sj-core/src/gate/**, crates/sj-core/src/authoring/approval.rs, crates/sj-core/src/authoring/mod.rs, crates/sj-core/src/agent_loop/verify.rs, crates/sj-cli/src/main.rs, crates/sj-cli/tests/**
- [x] 3.1 Open changes at head checked like verify (GATE-190, GATE-192)
- [x] 3.2 Changes archived on the branch; approve finds them (GATE-191, SPEC-117)
- [x] 3.3 Re-approval info line against base (GATE-193)

## 4. Edit hook
Files: crates/sj-core/src/hook.rs, crates/sj-cli/tests/**
- [x] 4.1 Warn on editing an approved delta spec (ADAPT-122)
- [x] 4.2 Hold source edits while the specs differ from the approval (ADAPT-123)

## 5. sj ids rebase
Files: crates/sj-core/src/ids.rs, crates/sj-core/src/ids/**, crates/sj-core/src/authoring/**, crates/sj-cli/tests/**
- [x] 5.1 Rename the renumbered scenario's approval line (IDS-060)

## 6. Skills and agent blocks
Files: crates/sj-adapters/assets/**, crates/sj-adapters/tests/**, skills/**, .claude/**, .agents/**, adapters/**, CLAUDE.md, AGENTS.md
- [x] 6.1 sj-propose and sj-clarify ask, then approve on the user's yes (SKILL-101, SKILL-102)
- [x] 6.2 sj-apply stops on unapproved or changed specs (SKILL-103)
- [x] 6.3 CLAUDE.md and AGENTS.md blocks: approve in the lifecycle, within 1,200 bytes (SKILL-104)

## 7. Docs
Files: README.md, site/manual.html, site/index.html, CHANGELOG.md, CONTRIBUTING.md
- [x] 7.1 README and site/manual.html: `sj spec approve`, the approval file, the verify/gate kinds and mode table, the lifecycle step (no-scenario: docs)
- [x] 7.2 site/index.html lifecycle and CHANGELOG entry; CONTRIBUTING if it lists the lifecycle (no-scenario: docs)

## 8. Final-review fixes
Files: crates/sj-core/src/authoring/**, crates/sj-core/src/agent_loop/**, crates/sj-core/src/hook.rs, crates/sj-core/src/gate.rs, crates/sj-cli/tests/**
- [x] 8.1 A withdrawn removal is a difference (LOOP-213)
- [x] 8.2 An unreadable approval holds source edits (ADAPT-124)
