//! Skills that ship with peerctx and are installed for every agent. A skill
//! with the same name in the content repo replaces the built-in one.

use crate::content::{Skill, SkillFile};

const SKILLS: &[(&str, &[u8])] = &[
    (
        "peerctx-interview",
        include_bytes!("../../../skills/peerctx-interview/SKILL.md"),
    ),
    (
        "peerctx-distill",
        include_bytes!("../../../skills/peerctx-distill/SKILL.md"),
    ),
    (
        "peerctx-scope",
        include_bytes!("../../../skills/peerctx-scope/SKILL.md"),
    ),
    (
        "peerctx-style",
        include_bytes!("../../../skills/peerctx-style/SKILL.md"),
    ),
    (
        "peerctx-learn",
        include_bytes!("../../../skills/peerctx-learn/SKILL.md"),
    ),
];

pub fn skills() -> Vec<Skill> {
    SKILLS
        .iter()
        .map(|(name, skill_md)| Skill {
            source: "built-in".into(),
            pin: Some(format!("peerctx {}", env!("CARGO_PKG_VERSION"))),
            target: crate::skill::Target::Global,
            name: (*name).to_string(),
            files: vec![SkillFile {
                path: "SKILL.md".into(),
                contents: skill_md.to_vec(),
            }],
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::frontmatter;

    #[test]
    fn every_built_in_skill_declares_its_name() {
        for skill in skills() {
            let text = String::from_utf8(skill.files[0].contents.clone()).unwrap();
            let frontmatter = frontmatter::split(&text).frontmatter.expect("frontmatter");
            assert_eq!(
                frontmatter::field(frontmatter, "name"),
                Some(skill.name.as_str())
            );
            assert!(frontmatter::field(frontmatter, "description").is_some());
        }
    }
}
