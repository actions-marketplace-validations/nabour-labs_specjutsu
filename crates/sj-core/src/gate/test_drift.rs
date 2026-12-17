//! Test drift: a scenario's tests as its last `test(<ID>)` commit left them, run on head's code.
//! Red-on-base in reverse, so a test weakened after its red commit fails (GATE-124/125/129).

use super::*;

/// Fail `gate` for each test of `targets` that fails on head's code as the scenario's last
/// `test(<ID>)` commit had it. Nothing runs for a scenario whose test and support files are
/// unchanged since that commit (GATE-130), or that no `test(…)` commit names (GATE-131).
pub(super) fn check(
    gate: &mut GateReport,
    root: &Path,
    config: &Config,
    mb: &str,
    spec_root: &Path,
    targets: &[String],
) -> Result<()> {
    let git = Git::new(root);
    let commits = last_test_commits(&git, mb, targets)?;
    if commits.is_empty() {
        return Ok(());
    }
    let scenarios = spec::load_scenarios(&root.join(spec_root))?;
    let mut support = Vec::new();
    for p in &config.packages {
        for s in &p.suites {
            support.extend(s.support.iter().cloned());
        }
    }
    let support = globset(&support)?;

    let before = gate.failures.len();
    for (commit, ids) in &commits {
        let paths = git.ls_tree(commit)?;
        let tests = testscan::scan_listed(root, config, &paths, |p| git.show(commit, p))?;
        let changed: BTreeSet<String> = git.changed_files(commit)?.into_iter().collect();
        let holds_tests: BTreeSet<String> = tests
            .iter()
            .map(|t| t.file.to_string_lossy().replace('\\', "/"))
            .collect();
        let changed_support: Vec<&String> = paths
            .iter()
            .filter(|f| changed.contains(*f) && !holds_tests.contains(*f))
            .filter(|f| is_test_support(f) || support.is_match(f.as_str()))
            .collect();

        let mut overlay: BTreeSet<String> = BTreeSet::new();
        let mut cargo_jobs: Vec<(String, String, String)> = Vec::new();
        let mut by_suite: BTreeMap<(usize, usize), Vec<(String, testscan::TestFn)>> =
            BTreeMap::new();
        for m in trace::build_report(&scenarios, &tests).mapped {
            if !ids.contains(&m.id) {
                continue;
            }
            let files: BTreeSet<String> = m.tests.iter().map(|t| test_key(t).0).collect();
            if changed_support.is_empty() && files.is_disjoint(&changed) {
                continue;
            }
            for t in &m.tests {
                let file = test_key(t).0;
                let Some(at) = suite_of(config, t.package.as_deref(), t.suite) else {
                    continue;
                };
                if config.packages[at.0].suites[at.1].red_on_base == RedOnBase::Skip {
                    continue;
                }
                if is_cargo(t) {
                    // An inline test can't be restored without the code around it.
                    if !is_test_file(&file) {
                        continue;
                    }
                    cargo_jobs.push((m.id.clone(), t.name.clone(), file.clone()));
                } else if let Some(full) = scanned(&tests, t) {
                    by_suite
                        .entry(at)
                        .or_default()
                        .push((m.id.clone(), full.clone()));
                }
                overlay.insert(file);
            }
        }
        if overlay.is_empty() {
            continue;
        }
        overlay.extend(changed_support.into_iter().cloned());

        let suite_jobs: Vec<SuiteJob> = by_suite
            .into_iter()
            .map(|(at, jobs)| SuiteJob {
                at,
                traced: tests
                    .iter()
                    .filter(|t| suite_of(config, t.package.as_deref(), t.suite) == Some(at))
                    .cloned()
                    .collect(),
                jobs,
            })
            .collect();
        let jobs: Vec<&(String, String, String)> = cargo_jobs.iter().collect();
        let run = run_in_checkout(
            &git,
            root,
            config,
            "HEAD",
            "sj-drift",
            |wt| {
                copy_working_tree(&git, root, wt)?;
                let mut args = vec!["checkout", commit.as_str(), "--"];
                args.extend(overlay.iter().map(String::as_str));
                Git::new(wt).run(&args).map(|_| ())
            },
            &jobs,
            &suite_jobs,
        );
        let results = match run {
            Ok((results, _)) => results,
            Err(e) => {
                gate.warnings.push(format!("test-drift not checked: {e:#}"));
                continue;
            }
        };
        let short = &commit[..7];
        for ((id, name), red) in results {
            if red != Red::Assert {
                continue;
            }
            let failure = format!(
                "test-weakened {} (as of {short} it fails on head's code)",
                label(&id, &name)
            );
            gate.fixes.insert(
                failure.clone(),
                Fix {
                    hint: format!(
                        "restore the test and its support files from {short} and fix the code; \
                         if the test itself was wrong, commit the change as `test({id}): red`"
                    ),
                    allow: String::new(),
                },
            );
            gate.failures.push(failure);
            // Not proven, so no proof is recorded for it.
            gate.proven.retain(|p| p.id != id);
            for row in gate.rows.iter_mut().filter(|r| r.id == id) {
                row.evidence = "test-weakened".to_string();
                row.failed = true;
            }
        }
    }
    if gate.failures.len() > before {
        gate.pass = false;
        gate.summary = format!("gate: fail — {}", plural(gate.failures.len(), "problem"));
    }
    Ok(())
}

/// The last commit after `mb` whose `test(<IDs>)` subject names each of `targets`, with the IDs
/// it is the last one for.
fn last_test_commits(
    git: &Git,
    mb: &str,
    targets: &[String],
) -> Result<BTreeMap<String, BTreeSet<String>>> {
    let log = git.run(&[
        "log",
        "--reverse",
        "--topo-order",
        "--format=%H %s",
        &format!("{mb}..HEAD"),
    ])?;
    let mut last: BTreeMap<String, &str> = BTreeMap::new();
    for line in log.lines() {
        let Some((sha, subject)) = line.split_once(' ') else {
            continue;
        };
        let Some((ids, _)) = subject
            .strip_prefix("test(")
            .and_then(|rest| rest.split_once(')'))
        else {
            continue;
        };
        for id in expand_ids(ids) {
            if targets.contains(&id) {
                last.insert(id, sha);
            }
        }
    }
    let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for (id, sha) in last {
        out.entry(sha.to_string()).or_default().insert(id);
    }
    Ok(out)
}

/// Make the checkout of `HEAD` at `wt` match the working tree, which is the code the gate
/// tests at head.
fn copy_working_tree(git: &Git, root: &Path, wt: &Path) -> Result<()> {
    for f in git.changed_files("HEAD")? {
        if f.split('/').any(|p| p == "target") {
            continue;
        }
        let (from, to) = (root.join(&f), wt.join(&f));
        if from.is_file() {
            if let Some(parent) = to.parent() {
                std::fs::create_dir_all(parent)?;
            }
            // Written rather than copied: a copy can keep the old mtime, and Cargo would then
            // take an earlier build in the shared target dir for this code.
            std::fs::write(&to, std::fs::read(&from)?)?;
            std::fs::set_permissions(&to, std::fs::metadata(&from)?.permissions())?;
        } else if to.is_file() {
            std::fs::remove_file(&to)?;
        }
    }
    Ok(())
}
