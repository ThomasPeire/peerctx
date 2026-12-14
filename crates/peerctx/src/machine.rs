//! Everything peerctx writes on this machine, or in one place of it.

use std::path::Path;

use anyhow::Result;

use crate::config::{Config, Paths};
use crate::content::Content;
use crate::layers::GlobalLayer;
use crate::scopes::{Scopes, Site};
use crate::sync::{self, Change};

pub struct Plan<'a> {
    pub layer: GlobalLayer<'a>,
    pub scopes: Scopes<'a>,
    pub sites: Vec<Site<'a>>,
    pub changes: Vec<Change>,
}

/// The global layer plus every scope on the machine.
pub fn whole<'a>(content: &'a Content, config: &'a Config, paths: &Paths) -> Result<Plan<'a>> {
    let (layer, scopes) = resolve(content, config, paths)?;
    let sites = scopes.all(&sync::owned_files(&paths.state_file)?)?;
    let mut outputs = sync::global_outputs(&layer, &paths.home);
    for site in &sites {
        outputs.extend(site.outputs(layer.agents));
    }
    let changes = sync::plan(outputs, &paths.state_file, None)?;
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
    let outputs = sites
        .iter()
        .flat_map(|site| site.outputs(layer.agents))
        .collect();
    let within: Vec<_> = sites.iter().flat_map(Site::candidates).collect();
    let changes = sync::plan(outputs, &paths.state_file, Some(&within))?;
    Ok(Plan {
        layer,
        scopes,
        sites,
        changes,
    })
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
