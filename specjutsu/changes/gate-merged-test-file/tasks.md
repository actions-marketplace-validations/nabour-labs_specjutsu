## 1. Replay the merged test file
Files: crates/sj-core/src/gate/**, crates/sj-cli/tests/**, README.md, site/manual.html, CHANGELOG.md
- [x] 1.1 Merge the base's changes into the replayed test files (GATE-179, GATE-180)
- [x] 1.2 Review fixes: byte-exact merge of test and support files only, conflict fallback pinned (GATE-179, GATE-181, GATE-182)
- [x] 1.3 Merge only regular text files; binary files, links and submodules are not merged (GATE-179, GATE-183)
- [x] 1.4 Replay merged files in working-tree form; pin the binary guard (GATE-183, GATE-184)
- [ ] 1.5 Read a merged file's attributes from the repository top in a subfolder project (GATE-185)
