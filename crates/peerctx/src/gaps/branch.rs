//! An orphan branch with one immutable question per key. A JSON null replaces
//! the question when closed. Git plumbing keeps HEAD, index and checkout intact.
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};

use super::{Gap, Gaps, Question, Store};
use crate::{date, publication, sync};

const BRANCH: &str = "peerctx-gaps";
const REF: &str = "refs/heads/peerctx-gaps";
const FORMAT: &str = "peerctx-gaps-v1";

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Sharing {
    remote: String,
    destination: String,
    tip: Option<String>,
    last_sync: Option<String>,
    pub(super) pending: bool,
    failed: bool,
}

pub(super) fn status(gaps: &Gaps) {
    let Some(s) = &gaps.sharing else {
        println!("Gap sync: disabled ({} open locally)", gaps.open.len());
        return;
    };
    println!(
        "Gap sync: {BRANCH} on {}, {} open, last success: {}{}{}",
        s.remote,
        gaps.open.len(),
        s.last_sync.as_deref().unwrap_or("never"),
        if s.pending {
            ", local changes pending"
        } else {
            ""
        },
        if s.failed {
            ", last attempt failed; retry with `peerctx gap sync run`"
        } else {
            ""
        }
    );
}

// Bind consent to both the named upstream and its actual destination. Never
// save a URL (it may contain credentials) or fan out to extra push URLs.
fn destination(root: &Path) -> Result<(String, String)> {
    let upstream =
        publication::upstream(root).context("gap sync needs a tracked content branch")?;
    ensure!(
        upstream.branch != BRANCH,
        "the content branch cannot be {BRANCH}"
    );
    let remote = upstream.remote;
    let fetch = git(root, &["remote", "get-url", "--all", &remote], None)?;
    let push = git(
        root,
        &["remote", "get-url", "--push", "--all", &remote],
        None,
    )?;
    ensure!(
        fetch.lines().count() == 1 && fetch == push,
        "gap sync requires one matching fetch and push URL"
    );
    Ok((remote, sync::sha256(fetch.as_bytes())))
}

pub(super) fn enable(store: &mut Store) -> Result<()> {
    let (remote, destination) = destination(store.root)?;
    store.data.sharing = Some(Sharing {
        remote,
        destination,
        tip: None,
        last_sync: None,
        pending: true,
        failed: false,
    });
    store.save()?;
    status(&store.data);
    println!(
        "Autosync will share existing and future questions and reasons in Git history. Run `peerctx gap sync run` to exchange them now."
    );
    Ok(())
}

pub(super) fn exchange(store: &mut Store) -> Result<()> {
    let mut sharing = store
        .data
        .sharing
        .take()
        .context("gap sync is disabled; use `peerctx gap sync enable` to share questions")?;
    let result = reconcile(store.root, &mut store.data, &sharing);
    sharing.failed = result.is_err();
    if let Ok(tip) = &result {
        sharing.last_sync = Some(date::now());
        sharing.tip = tip.clone();
        sharing.pending = false;
    }
    store.data.sharing = Some(sharing);
    store.save()?;
    result.context("gap sync failed; local gaps retained")?;
    status(&store.data);
    Ok(())
}

fn reconcile(root: &Path, gaps: &mut Gaps, sharing: &Sharing) -> Result<Option<String>> {
    let (remote, fingerprint) = destination(root)?;
    ensure!(
        remote == sharing.remote && fingerprint == sharing.destination,
        "upstream changed; verify the destination before enabling gap sync again"
    );
    for _ in 0..3 {
        let base = tip(root, &remote)?;
        if !sharing.pending && base == sharing.tip {
            return Ok(base);
        }
        ensure!(
            base.is_some() || sharing.tip.is_none(),
            "shared gaps branch was deleted; review it before enabling gap sync again"
        );
        let mut tree = match &base {
            Some(commit) => read_tree(root, &remote, commit)?,
            None => BTreeMap::new(),
        };
        if !merge(root, gaps, &mut tree)? {
            return Ok(base);
        }
        let commit = write_commit(root, &tree, base.as_deref())?;
        // The only parent is the exact remote tip we merged. A competing
        // writer changes the lease, so re-read its records and retry.
        ensure!(
            destination(root)? == (remote.clone(), fingerprint.clone()),
            "upstream changed during gap sync"
        );
        let push = git(
            root,
            &[
                "push",
                "--no-follow-tags",
                "--recurse-submodules=no",
                &format!("--force-with-lease={REF}:{}", base.as_deref().unwrap_or("")),
                "--",
                &remote,
                &format!("{commit}:{REF}"),
            ],
            None,
        );
        if push.is_ok() {
            return Ok(Some(commit));
        }
        if tip(root, &remote)? == base {
            push.context("check write access to the peerctx-gaps branch")?;
        }
    }
    bail!("other machines are still publishing gaps; retry shortly")
}

fn merge(root: &Path, gaps: &mut Gaps, tree: &mut BTreeMap<String, Entry>) -> Result<bool> {
    // Validate the entire incoming set before applying any closures.
    for (key, entry) in tree.iter() {
        if let (Some(local), Some(question)) = (gaps.open.get(key), &entry.question) {
            ensure!(
                local.details == *question,
                "shared question changed under the same key"
            );
        }
    }
    for (key, entry) in tree.iter() {
        if let Some(question) = &entry.question {
            if !gaps.open.contains_key(key) && !gaps.closed.contains(key) {
                let id = gaps.next_id()?;
                gaps.open.insert(
                    key.clone(),
                    Gap {
                        id,
                        details: question.clone(),
                    },
                );
            }
        } else {
            gaps.open.remove(key);
            gaps.closed.insert(key.clone());
        }
    }
    let mut changed = false;
    for (key, gap) in &gaps.open {
        if !tree.contains_key(key) {
            tree.insert(key.clone(), Entry::new(root, Some(gap.details.clone()))?);
            changed = true;
        }
    }
    for key in &gaps.closed {
        if !tree.get(key).is_some_and(|e| e.question.is_none()) {
            tree.insert(key.clone(), Entry::new(root, None)?);
            changed = true;
        }
    }
    Ok(changed)
}

fn tip(root: &Path, remote: &str) -> Result<Option<String>> {
    let out = git(root, &["ls-remote", "--heads", "--", remote, REF], None)?;
    if out.is_empty() {
        return Ok(None);
    }
    let (hash, name) = out.split_once('\t').context("invalid branch listing")?;
    ensure!(name == REF && valid_hash(hash), "invalid gap branch tip");
    Ok(Some(hash.into()))
}

fn valid_hash(s: &str) -> bool {
    matches!(s.len(), 40 | 64) && s.bytes().all(|c| c.is_ascii_hexdigit())
}

struct Entry {
    oid: String,
    question: Option<Question>,
}

impl Entry {
    fn new(root: &Path, question: Option<Question>) -> Result<Self> {
        let oid = blob(root, &serde_json::to_vec(&question)?)?;
        Ok(Self { oid, question })
    }
}

fn read_tree(root: &Path, remote: &str, commit: &str) -> Result<BTreeMap<String, Entry>> {
    if git(root, &["cat-file", "-e", commit], None).is_err() {
        git(
            root,
            &[
                "fetch",
                "--no-tags",
                "--no-write-fetch-head",
                "--no-recurse-submodules",
                "--refmap=",
                "--",
                remote,
                commit,
            ],
            None,
        )?;
    }
    let listing = git(root, &["ls-tree", "-z", commit], None)?;
    let mut tree = BTreeMap::new();
    let mut marker = false;
    for line in listing.split_terminator('\0') {
        let (oid, path) = line
            .strip_prefix("100644 blob ")
            .and_then(|s| s.split_once('\t'))
            .context("unexpected entry on peerctx-gaps branch")?;
        ensure!(valid_hash(oid), "invalid gap blob");
        if path == FORMAT {
            marker = git(root, &["cat-file", "blob", oid], None)? == FORMAT;
            continue;
        }
        let key = path
            .strip_suffix(".json")
            .context("unexpected file on peerctx-gaps branch")?;
        ensure!(key.len() == 64 && valid_hash(key), "invalid gap key");
        let text = git(root, &["cat-file", "blob", oid], None)?;
        let question = serde_json::from_str(&text).context("invalid shared question")?;
        tree.insert(
            key.to_owned(),
            Entry {
                oid: oid.to_owned(),
                question,
            },
        );
    }
    ensure!(
        marker,
        "unrecognized peerctx-gaps branch; refusing to publish"
    );
    Ok(tree)
}

fn blob(root: &Path, contents: &[u8]) -> Result<String> {
    git(root, &["hash-object", "-w", "--stdin"], Some(contents))
}

fn write_commit(
    root: &Path,
    tree: &BTreeMap<String, Entry>,
    parent: Option<&str>,
) -> Result<String> {
    let mut listing = format!("100644 blob {}\t{FORMAT}\n", blob(root, FORMAT.as_bytes())?);
    for (key, entry) in tree {
        ensure!(key.len() == 64 && valid_hash(key), "invalid local gap key");
        listing.push_str(&format!("100644 blob {}\t{key}.json\n", entry.oid));
    }
    let tree = git(root, &["mktree"], Some(listing.as_bytes()))?;
    let mut args = vec!["commit-tree", &tree, "-m", "Synchroniseer interviewvragen"];
    if let Some(parent) = parent {
        args.extend(["-p", parent]);
    }
    git(root, &args, None)
}

/// Never include Git output in errors. URLs and gap contents are private.
fn git(root: &Path, args: &[&str], input: Option<&[u8]>) -> Result<String> {
    let mut child = Command::new("git")
        .arg("--no-replace-objects")
        .arg("-C")
        .arg(root)
        .args(args)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GCM_INTERACTIVE", "never")
        .env("GIT_AUTHOR_NAME", "peerctx")
        .env("GIT_COMMITTER_NAME", "peerctx")
        .env("GIT_AUTHOR_EMAIL", "peerctx@localhost")
        .env("GIT_COMMITTER_EMAIL", "peerctx@localhost")
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(bytes) = input {
        child.stdin.take().unwrap().write_all(bytes)?;
    }
    let output = child.wait_with_output()?;
    ensure!(
        output.status.success(),
        "git {} failed for {BRANCH}",
        args[0]
    );
    Ok(String::from_utf8(output.stdout)?.trim_end().to_owned())
}
