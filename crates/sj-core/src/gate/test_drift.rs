//! Test drift: a scenario's tests as its last `test(<ID>)` commit left them, run on head's code.
//! Red-on-base in reverse, so a test weakened after its red commit fails (GATE-124/125/129).

use super::*;

/// Fail `gate` for each test of `targets` that fails, or no longer compiles or loads (GATE-128),
/// on head's code as the scenario's last `test(<ID>)` commit had it. Nothing runs for a scenario
/// whose test and support files are unchanged since that commit (GATE-130), or that no `test(…)`
/// commit names (GATE-131).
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
    list_edits(gate, &git, root, config, mb, &scenarios, targets)?;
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
        let replayed: BTreeSet<&str> = jobs
            .iter()
            .map(|j| j.0.as_str())
            .chain(
                suite_jobs
                    .iter()
                    .flat_map(|s| s.jobs.iter().map(|j| j.0.as_str())),
            )
            .collect();
        let (results, _) = run_in_checkout(
            &git,
            root,
            config,
            "HEAD",
            CheckoutNames {
                target: "sj-drift",
                place: "on the test commit's tests",
                check: "test-drift",
                crash: Red::Assert,
            },
            |wt| {
                copy_working_tree(&git, root, wt)?;
                let mut args = vec!["checkout", commit.as_str(), "--"];
                args.extend(overlay.iter().map(String::as_str));
                Git::new(wt).run(&args).map(|_| ())
            },
            &jobs,
            &suite_jobs,
        )
        .with_context(|| {
            let ids: Vec<&str> = replayed.iter().copied().collect();
            format!("test-drift can't be checked for {}", ids.join(", "))
        })?;
        let short = &commit[..7];
        for ((id, name), red) in results {
            let (kind, what, hint) = match red {
                Red::Assert => (
                    "test-weakened",
                    "fails on",
                    format!(
                        "restore the test and its support files from {short} and fix the code; \
                         if the test itself was wrong, commit the change as `test({id}): red`"
                    ),
                ),
                Red::Compile => (
                    "test-changed",
                    "doesn't compile or load on",
                    format!("commit the updated test as `test({id}): …`"),
                ),
                _ => continue,
            };
            let failure = format!(
                "{kind} {} (as of {short} it {what} head's code)",
                label(&id, &name)
            );
            gate.fixes.insert(
                failure.clone(),
                Fix {
                    hint,
                    allow: String::new(),
                },
            );
            gate.failures.push(failure);
            // Not proven, so no proof is recorded for it.
            gate.proven.retain(|p| p.id != id);
            for row in gate.rows.iter_mut().filter(|r| r.id == id) {
                row.evidence = kind.to_string();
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

/// Warn for each `test(<ID>)` commit in `mb..HEAD` that comes after a `feat(<ID>)` commit and
/// changes a test the scenario already had (GATE-132). Adding a test is no edit (GATE-133).
fn list_edits(
    gate: &mut GateReport,
    git: &Git,
    root: &Path,
    config: &Config,
    mb: &str,
    scenarios: &[spec::Scenario],
    targets: &[String],
) -> Result<()> {
    let log = git.run(&[
        "log",
        "--reverse",
        "--topo-order",
        "--format=%H %s",
        &format!("{mb}..HEAD"),
    ])?;
    let ids_of = |subject: &str, kind: &str| -> Vec<String> {
        subject
            .strip_prefix(kind)
            .and_then(|rest| rest.strip_prefix('('))
            .and_then(|rest| rest.split_once(')'))
            .map(|(ids, _)| expand_ids(ids))
            .unwrap_or_default()
    };
    let mut coded: BTreeSet<String> = BTreeSet::new();
    for line in log.lines() {
        let Some((sha, subject)) = line.split_once(' ') else {
            continue;
        };
        coded.extend(ids_of(subject, "feat"));
        let ids: Vec<String> = ids_of(subject, "test")
            .into_iter()
            .filter(|id| targets.contains(id) && coded.contains(id))
            .collect();
        if ids.is_empty() {
            continue;
        }
        let parent = format!("{sha}^");
        let diff = git.run(&[
            "diff",
            "--name-only",
            "--no-renames",
            "--relative",
            "-z",
            &parent,
            sha,
        ])?;
        let keys_at = |rev: &str| -> Result<BTreeMap<String, BTreeSet<String>>> {
            let mut paths = git.ls_tree(rev)?;
            paths.retain(|p| diff.split('\0').any(|d| d == p));
            let mut contents: BTreeMap<String, String> = BTreeMap::new();
            let tests = testscan::scan_listed(root, config, &paths, |p| {
                let text = git.show(rev, p)?;
                contents.insert(p.to_string(), text.clone());
                Ok(text)
            })?;
            let mut out: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
            for m in trace::build_report(scenarios, &tests).mapped {
                for t in &m.tests {
                    if let (Some(full), Some(text)) =
                        (scanned(&tests, t), contents.get(&test_key(t).0))
                    {
                        out.entry(m.id.clone())
                            .or_default()
                            .insert(crate::audit::untouched_key(full, text));
                    }
                }
            }
            Ok(out)
        };
        let (before, after) = (keys_at(&parent)?, keys_at(sha)?);
        let none = BTreeSet::new();
        for id in ids {
            let had = before.get(&id).unwrap_or(&none);
            if !had.is_subset(after.get(&id).unwrap_or(&none)) {
                let short = sha.get(..7).unwrap_or(sha);
                gate.warnings.push(format!(
                    "test-edited {id} after its code, in {short} {subject}"
                ));
            }
        }
    }
    Ok(())
}

/// Make the checkout of `HEAD` at `wt` match the working tree, which is the code the gate
/// tests at head. No link in the checkout is followed, so nothing is written or removed
/// outside it (GATE-134).
fn copy_working_tree(git: &Git, root: &Path, wt: &Path) -> Result<()> {
    for f in git.changed_files("HEAD")? {
        let rel = Path::new(&f);
        // The root build directory holds this run's own output.
        if rel.starts_with("target") {
            continue;
        }
        let from = root.join(rel);
        // A path below a link in the working tree is not itself in the working tree.
        let source = if below_real_dirs(root, rel) {
            std::fs::symlink_metadata(&from).ok()
        } else {
            None
        };
        let to = wt.join(rel);
        let Some(source) = source else {
            if below_real_dirs(wt, rel) && std::fs::symlink_metadata(&to).is_ok_and(|m| !m.is_dir())
            {
                std::fs::remove_file(&to)?;
            }
            continue;
        };
        if source.is_dir() {
            continue;
        }
        let mut dir = wt.to_path_buf();
        for part in rel.parent().into_iter().flat_map(Path::components) {
            dir.push(part);
            match std::fs::symlink_metadata(&dir) {
                Ok(m) if m.is_dir() => continue,
                Ok(_) => remove_entry(&dir)?,
                Err(_) => {}
            }
            std::fs::create_dir(&dir)?;
        }
        remove_entry(&to)?;
        if source.is_symlink() {
            make_link(&from, &to)?;
        } else {
            // Written rather than copied: a copy can keep the old mtime, and Cargo would then
            // take an earlier build in the shared target dir for this code.
            std::fs::write(&to, std::fs::read(&from)?)?;
            std::fs::set_permissions(&to, source.permissions())?;
        }
    }
    Ok(())
}

/// The project's folder `prefix` of `checkout`, with a real directory in place of each part
/// of it the checked-out revision has as a link: through a link, everything done there would
/// act outside the checkout (GATE-134).
pub(super) fn project_dir(checkout: &Path, prefix: &str) -> Result<PathBuf> {
    let mut dir = checkout.to_path_buf();
    for part in Path::new(prefix).components() {
        dir.push(part);
        if std::fs::symlink_metadata(&dir).is_ok_and(|m| m.is_symlink()) {
            remove_entry(&dir)?;
            std::fs::create_dir(&dir)?;
        }
    }
    Ok(checkout.join(prefix))
}

/// Whether every folder between `base` and `base/rel` is a directory and not a link to one.
fn below_real_dirs(base: &Path, rel: &Path) -> bool {
    let mut dir = base.to_path_buf();
    rel.parent()
        .into_iter()
        .flat_map(Path::components)
        .all(|part| {
            dir.push(part);
            std::fs::symlink_metadata(&dir).is_ok_and(|m| m.is_dir())
        })
}

/// Remove what is at `path`, if anything, without following a link.
fn remove_entry(path: &Path) -> Result<()> {
    let Ok(m) = std::fs::symlink_metadata(path) else {
        return Ok(());
    };
    if m.is_dir() {
        std::fs::remove_dir_all(path)?;
    } else if std::fs::remove_file(path).is_err() {
        // On Windows a link to a directory is removed as a directory.
        std::fs::remove_dir(path)?;
    }
    Ok(())
}

#[cfg(unix)]
fn make_link(from: &Path, to: &Path) -> Result<()> {
    Ok(std::os::unix::fs::symlink(std::fs::read_link(from)?, to)?)
}

#[cfg(windows)]
fn make_link(from: &Path, to: &Path) -> Result<()> {
    let dest = std::fs::read_link(from)?;
    if from.is_dir() {
        std::os::windows::fs::symlink_dir(dest, to)?;
    } else {
        std::os::windows::fs::symlink_file(dest, to)?;
    }
    Ok(())
}
