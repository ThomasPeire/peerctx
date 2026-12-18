use std::env;
use std::fmt;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// A coding agent peerctx writes context for, with the user-level locations
/// that agent reads. Paths follow each vendor's documentation; `peerctx
/// doctor` reports when an agent is missing.
#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Deserialize,
    serde::Serialize,
    clap::ValueEnum,
)]
#[serde(rename_all = "lowercase")]
pub enum Agent {
    Claude,
    Codex,
    Antigravity,
}

impl Agent {
    pub const ALL: [Self; 3] = [Self::Claude, Self::Codex, Self::Antigravity];

    /// Whether the agent's command is on the `PATH`.
    pub fn is_installed(self) -> bool {
        let Some(path) = env::var_os("PATH") else {
            return false;
        };
        env::split_paths(&path).any(|dir| {
            self.commands().iter().any(|name| {
                let command = dir.join(name);
                command.is_file()
                    || command.with_extension("exe").is_file()
                    || command.with_extension("cmd").is_file()
            })
        })
    }

    /// The global instructions file, always loaded by the agent.
    pub fn instructions_file(self, home: &Path) -> PathBuf {
        match self {
            Self::Claude => home.join(".claude/CLAUDE.md"),
            Self::Codex => home.join(".codex/AGENTS.md"),
            // Not GEMINI.md: Gemini CLI uses that file as well.
            Self::Antigravity => home.join(".gemini/AGENTS.md"),
        }
    }

    /// The directory with user-level skills (`<name>/SKILL.md`).
    pub fn skills_dir(self, home: &Path) -> PathBuf {
        match self {
            Self::Claude => home.join(".claude/skills"),
            Self::Codex => home.join(".agents/skills"),
            Self::Antigravity => home.join(".gemini/config/skills"),
        }
    }

    /// Workspace skill discovery shared by Codex and Antigravity.
    pub fn workspace_skills(self) -> &'static str {
        match self {
            Self::Claude => ".claude/skills",
            Self::Codex | Self::Antigravity => ".agents/skills",
        }
    }

    /// Command names used by the CLI or editor.
    pub fn commands(self) -> &'static [&'static str] {
        match self {
            Self::Claude => &["claude"],
            Self::Codex => &["codex"],
            Self::Antigravity => &["agy", "antigravity"],
        }
    }
}

impl fmt::Display for Agent {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::Antigravity => "antigravity",
        };
        f.write_str(name)
    }
}
