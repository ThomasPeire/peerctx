//! Everything peerctx writes on this machine, or in one place of it.

use std::path::Path;

use anyhow::Result;

use crate::config::{Config, Paths};
use crate::content::Content;
use crate::layers::GlobalLayer;
use crate::scopes::{Scopes, Site};
use crate::sync::{self, Action, Change};

pub struct Plan<'a> {
    pub layer: GlobalLayer<'a>,
    pub scopes: Scopes<'a>,
    pub sites: Vec<Site<'a>>,
    pub changes: Vec<Change>,
}

/// The global layer plus every scope on the machine.
pub fn whole<'a>(content: &'a Content, config: &'a Config, paths: &Paths) -> Result<Plan<'a>> {
    whole_including(content, config, paths, None)
}

pub fn whole_including<'a>(
    content: &'a Content,
    config: &'a Config,
    paths: &Paths,
    extra: Option<&Path>,
) -> Result<Plan<'a>> {
    let (layer, scopes) = resolve(content, config, paths)?;
    let owned = sync::owned_files(&paths.state_file)?;
    let mut sites = scopes.all(&owned)?;
    if let Some(dir) = extra
        && let Some(site) = scopes.here(dir)?
        && !sites.iter().any(|s| s.path == site.path)
    {
        sites.push(site);
    }
    let mut outputs = sync::global_outputs(&layer, &paths.home);
    for site in &sites {
        outputs.extend(site.outputs(layer.agents, &paths.home)?);
    }
    let changes = plan_changes(outputs, paths, &owned, None)?;
    Ok(Plan {
        layer,
        scopes,
        sites,
        changes,
    })
}

/// Only the repo or mapped folder that contains `dir`.
pub fn here<'a>(
    content: &'a Content,
    config: &'a Config,
    paths: &Paths,
    dir: &Path,
) -> Result<Plan<'a>> {
    let (layer, scopes) = resolve(content, config, paths)?;
    let sites: Vec<Site> = scopes.here(dir)?.into_iter().collect();
    let mut outputs = Vec::new();
    for site in &sites {
        outputs.extend(site.outputs(layer.agents, &paths.home)?);
    }
    let mut within: Vec<_> = sites.iter().flat_map(Site::candidates).collect();
    let root = match sites.first() {
        Some(site) => Some(site.path.clone()),
        None => crate::git::Repo::containing(dir)?.map(|repo| repo.root),
    };
    if let Some(root) = root
        && root.canonicalize()? != paths.home.canonicalize()?
    {
        within.extend(
            sync::owned_files(&paths.state_file)?
                .into_iter()
                .filter(|p| {
                    crate::agent::Agent::ALL
                        .iter()
                        .any(|a| p.starts_with(root.join(a.workspace_skills())))
                }),
        );
    }
    let changes = plan_changes(outputs, paths, &within, Some(&within))?;
    Ok(Plan {
        layer,
        scopes,
        sites,
        changes,
    })
}

/// A project may replace a managed directory with a link, or start tracking
/// one of our files between syncs. Never write through the link or delete a team file.
fn plan_changes(
    outputs: Vec<sync::Output>,
    paths: &Paths,
    candidates: &[std::path::PathBuf],
    within: Option<&[std::path::PathBuf]>,
) -> Result<Vec<Change>> {
    let home = paths.home.canonicalize()?;
    let mut checked = std::collections::BTreeSet::new();
    for path in outputs.iter().map(|o| &o.path).chain(candidates) {
        let Some(root) = crate::scopes::workspace_skill_root(path) else {
            continue;
        };
        if root == home || root == paths.home {
            continue;
        }
        for ancestor in path.ancestors().take_while(|p| p.starts_with(root)) {
            if checked.insert(ancestor) {
                match std::fs::symlink_metadata(ancestor) {
                    Ok(metadata) => crate::skill::require_regular(ancestor, &metadata)?,
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => (),
                    Err(e) => return Err(e.into()),
                }
            }
        }
    }
    let mut changes = sync::plan(outputs, &paths.state_file, within)?;
    for change in changes.iter_mut().filter(|c| c.action == Action::Remove) {
        if let Some(root) = crate::scopes::workspace_skill_root(&change.path)
            && root != home
            && root != paths.home
            && root.is_dir()
            && let Some(repo) = crate::git::Repo::containing(root)?
            && repo.tracks(change.path.strip_prefix(&repo.root)?)?
        {
            change.action = Action::Release;
        }
    }
    Ok(changes)
}

fn resolve<'a>(
    content: &'a Content,
    config: &'a Config,
    paths: &Paths,
) -> Result<(GlobalLayer<'a>, Scopes<'a>)> {
    let layer = GlobalLayer::resolve(content, &config.machine, &paths.home)?;
    let scopes = Scopes::new(content, content.machine(&config.machine)?, &paths.home)?;
    Ok((layer, scopes))
}
