//! Test drift: a scenario's tests as its last `test(<ID>)` commit left them, run on head's code.
//! Red-on-base in reverse, so a test weakened after its red commit fails (GATE-150/151/155).

use super::*;

/// Fail `gate` for each test of `targets` that fails, or no longer compiles or loads (GATE-154),
/// on head's code as the scenario's last `test(<ID>)` commit had it. Nothing runs for a scenario
/// whose test and support files are unchanged since that commit (GATE-156), or that no `test(…)`
/// commit names (GATE-157).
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
    let is_support = |f: &str| is_test_support(f) || support.is_match(f);
    list_edits(
        gate,
        &git,
        root,
        config,
        mb,
        &scenarios,
        targets,
        &is_support,
    )?;
    let off_base: BTreeSet<String> = git.changed_files(mb)?.into_iter().collect();

    let before = gate.failures.len();
    for (commit, ids) in &commits {
        let paths = git.ls_tree(commit)?;
        let tests = testscan::scan_listed(root, config, &paths, |p| git.show(commit, p))?;
        // A file that is as the base has it, and that none of the branch's own commits touched
        // since the test commit, was changed by the base (GATE-163).
        let touched = git.run(&[
            "log",
            "--no-merges",
            "--format=",
            "--name-only",
            "--no-renames",
            "--relative",
            "-z",
            &format!("{commit}..HEAD"),
            &format!("^{mb}"),
        ])?;
        let touched: BTreeSet<&str> = touched.split('\0').map(|p| p.trim_matches('\n')).collect();
        let changed: BTreeSet<String> = git
            .changed_files(commit)?
            .into_iter()
            .filter(|f| off_base.contains(f) || touched.contains(f.as_str()))
            .collect();
        let holds_tests: BTreeSet<String> = tests
            .iter()
            .map(|t| t.file.to_string_lossy().replace('\\', "/"))
            .collect();
        let changed_support: Vec<&String> = paths
            .iter()
            .filter(|f| changed.contains(*f) && !holds_tests.contains(*f))
            .filter(|f| is_support(f))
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
            if changed_support.is_empty() {
                // Another scenario's test added beside these is no reason to run them (GATE-165).
                let mut same = true;
                for f in files.intersection(&changed) {
                    let now = std::fs::read_to_string(root.join(f)).ok();
                    same = match now {
                        Some(now) => {
                            let then = git.show(commit, f)?;
                            file_for(root, config, &scenarios, &m.id, f, then)?
                                == file_for(root, config, &scenarios, &m.id, f, now)?
                        }
                        None => false,
                    };
                    if !same {
                        break;
                    }
                }
                if same {
                    continue;
                }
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
                    if cargo_target(root, &file).is_none() {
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
        let (results, _, _) = run_in_checkout(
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
                    format!(
                        "commit the updated test as `test({id}): …`; if it is already committed, \
                         `git commit --allow-empty` with that subject works"
                    ),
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

/// What `content`, as the file `path`, holds for scenario `id`: the keys of its tests, and the
/// lines outside every test, where helpers live.
fn file_for(
    root: &Path,
    config: &Config,
    scenarios: &[spec::Scenario],
    id: &str,
    path: &str,
    content: String,
) -> Result<(BTreeSet<String>, Vec<String>)> {
    let tests = testscan::scan_listed(root, config, &[path.to_string()], |_| Ok(content.clone()))?;
    let lines: Vec<&str> = content.lines().collect();
    let mut outside = vec![true; lines.len()];
    for t in &tests {
        let start = t.line.saturating_sub(1).min(lines.len());
        let end = t.end_line.max(t.line).min(lines.len());
        let above = crate::audit::attributes_above(&lines, start).len();
        outside[start.saturating_sub(above)..end].fill(false);
    }
    let rest = lines
        .iter()
        .zip(outside)
        .filter(|(l, out)| *out && !l.trim().is_empty())
        .map(|(l, _)| l.to_string())
        .collect();
    let mut keys = BTreeSet::new();
    for m in trace::build_report(scenarios, &tests).mapped {
        if m.id != id {
            continue;
        }
        for t in &m.tests {
            if let Some(full) = scanned(&tests, t) {
                keys.insert(crate::audit::untouched_key(full, &content));
            }
        }
    }
    Ok((keys, rest))
}

/// Warn for each `test(<ID>)` commit in `mb..HEAD` that comes after a `feat(<ID>)` commit and
/// finds a test the scenario already had, or a support file, changed since the previous
/// `test(<ID>)` commit, naming the commit that changed it (GATE-158/162/164). Adding a test is
/// no edit (GATE-159).
#[allow(clippy::too_many_arguments)]
fn list_edits(
    gate: &mut GateReport,
    git: &Git,
    root: &Path,
    config: &Config,
    mb: &str,
    scenarios: &[spec::Scenario],
    targets: &[String],
    is_support: &dyn Fn(&str) -> bool,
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
    // Whether `to` no longer has a test of `id`, or a support file, as `from` has it.
    let edits = |id: &str, from: &str, to: &str| -> Result<bool> {
        let diff = git.run(&[
            "diff",
            "--name-only",
            "--no-renames",
            "--relative",
            "-z",
            from,
            to,
        ])?;
        let diff: BTreeSet<&str> = diff.split('\0').filter(|p| !p.is_empty()).collect();
        let keys_at = |rev: &str| -> Result<(BTreeSet<String>, BTreeSet<String>)> {
            let mut paths = git.ls_tree(rev)?;
            paths.retain(|p| diff.contains(p.as_str()));
            let mut contents: BTreeMap<String, String> = BTreeMap::new();
            let tests = testscan::scan_listed(root, config, &paths, |p| {
                let text = git.show(rev, p)?;
                contents.insert(p.to_string(), text.clone());
                Ok(text)
            })?;
            let mut keys = BTreeSet::new();
            for m in trace::build_report(scenarios, &tests).mapped {
                if m.id != id {
                    continue;
                }
                for t in &m.tests {
                    if let (Some(full), Some(text)) =
                        (scanned(&tests, t), contents.get(&test_key(t).0))
                    {
                        keys.insert(crate::audit::untouched_key(full, text));
                    }
                }
            }
            let holds: BTreeSet<String> = tests
                .iter()
                .map(|t| t.file.to_string_lossy().replace('\\', "/"))
                .collect();
            let support = paths
                .into_iter()
                .filter(|p| is_support(p) && !holds.contains(p))
                .collect();
            Ok((keys, support))
        };
        let ((had, support), (has, _)) = (keys_at(from)?, keys_at(to)?);
        // A support file in the diff that `from` has was changed or deleted.
        Ok(!had.is_subset(&has) || !support.is_empty())
    };
    let subjects: BTreeMap<&str, &str> = log.lines().filter_map(|l| l.split_once(' ')).collect();
    let mut coded: BTreeSet<String> = BTreeSet::new();
    let mut previous: BTreeMap<String, &str> = BTreeMap::new();
    for line in log.lines() {
        let Some((sha, subject)) = line.split_once(' ') else {
            continue;
        };
        coded.extend(ids_of(subject, "feat"));
        for id in ids_of(subject, "test") {
            if !targets.contains(&id) {
                continue;
            }
            let before = previous.insert(id.clone(), sha);
            if !coded.contains(&id) {
                continue;
            }
            let commits = match before {
                Some(before) => {
                    if !edits(&id, before, sha)? {
                        continue;
                    }
                    git.run(&[
                        "rev-list",
                        "--reverse",
                        "--topo-order",
                        "--no-merges",
                        sha,
                        &format!("^{before}"),
                        &format!("^{mb}"),
                    ])?
                }
                None => sha.to_string(),
            };
            for c in commits.lines() {
                if edits(&id, &format!("{c}^"), c)? {
                    let short = c.get(..7).unwrap_or(c);
                    let subject = subjects.get(c).copied().unwrap_or_default();
                    let warning = format!("test-edited {id} after its code, in {short} {subject}");
                    if !gate.warnings.contains(&warning) {
                        gate.warnings.push(warning);
                    }
                    break;
                }
            }
        }
    }
    Ok(())
}

/// Make the checkout of `HEAD` at `wt` match the working tree, which is the code the gate
/// tests at head. No link in the checkout is followed, so nothing is written or removed
/// outside it (GATE-160).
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
/// act outside the checkout (GATE-160).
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
