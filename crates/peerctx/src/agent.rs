use std::fmt;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// A coding agent peerctx writes context for, with the user-level locations
/// that agent reads. Paths follow each vendor's documentation; `peerctx
/// doctor` reports when an agent is missing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Agent {
    Claude,
    Codex,
    Antigravity,
}

impl Agent {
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

    /// The command that shows the agent is installed.
    pub fn command(self) -> &'static str {
        match self {
            Self::Claude => "claude",
            Self::Codex => "codex",
            Self::Antigravity => "antigravity",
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
