use super::*;
use tempfile::{TempDir, tempdir};

struct Pair {
    _root: TempDir,
    first: PathBuf,
    laptop: PathBuf,
    remote: PathBuf,
}

fn change(repo: &Path, file: &str, value: &str) -> Result<()> {
    let path = repo.join(file);
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(path, value)?;
    git(repo, &["add", "--", file])?;
    git(repo, &["commit", "-m", "Test change"])?;
    Ok(())
}

impl Pair {
    fn new() -> Result<Self> {
        let root = tempdir()?;
        let first = root.path().join("first");
        let laptop = root.path().join("laptop");
        let remote = root.path().join("shared.git");
        git(
            root.path(),
            &["init", "--bare", "--initial-branch=main", "shared.git"],
        )?;
        for name in ["first", "laptop"] {
            git(root.path(), &["clone", "shared.git", name])?;
            let dir = root.path().join(name);
            git(&dir, &["config", "user.name", "Test"])?;
            git(&dir, &["config", "user.email", "test@example.org"])?;
            git(&dir, &["config", "core.autocrlf", "false"])?;
            git(&dir, &["config", "commit.gpgsign", "false"])?;
        }
        change(&first, "rules.md", "original\n")?;
        git(&first, &["push", "-u", "origin", "HEAD"])?;
        git(&laptop, &["pull", "origin", "main"])?;
        Ok(Self {
            _root: root,
            first,
            laptop,
            remote,
        })
    }

    fn diverge(&self) -> Result<()> {
        change(&self.first, "rules.md", "shared revision\n")?;
        git(&self.first, &["push"])?;
        change(&self.laptop, "rules.md", "laptop revision\n")
    }
}

#[test]
fn preview_cancel_and_publish_real_conflict() -> Result<()> {
    let p = Pair::new()?;
    p.diverge()?;
    let before = git(&p.laptop, &["rev-parse", "HEAD"])?;
    let review = preview(&p.laptop)?;
    assert_eq!(review.files.len(), 1);
    let file = &review.files[0];
    assert_eq!(file.base.as_deref(), Some("original\n"));
    assert_eq!(file.local, "laptop revision\n");
    assert_eq!(file.remote, "shared revision\n");
    assert!(file.combined.is_none());
    drop(review);
    assert_eq!(git(&p.laptop, &["rev-parse", "HEAD"])?, before);
    assert_eq!(
        fs::read_to_string(p.laptop.join("rules.md"))?,
        "laptop revision\n"
    );
    let review = preview(&p.laptop)?;
    assert!(save(&p.laptop, &review, &[]).is_err());
    save(&p.laptop, &review, &["approved version\n".into()])?;
    assert_eq!(
        git(&p.remote, &["show", "main:rules.md"])?,
        "approved version"
    );
    assert_eq!(git(&p.laptop, &["rev-parse", "HEAD^1"])?, review.local);
    assert_eq!(git(&p.laptop, &["rev-parse", "HEAD^2"])?, review.remote);
    assert_eq!(git(&p.laptop, &["status", "--porcelain"])?, "");
    Ok(())
}

#[test]
fn stale_preview_and_failed_push_preserve_work() -> Result<()> {
    let p = Pair::new()?;
    p.diverge()?;
    let review = preview(&p.laptop)?;
    fs::write(p.laptop.join("notes"), "keep this")?;
    let result = ["agreed text".to_owned()];
    assert!(save(&p.laptop, &review, &result).is_err());
    assert_eq!(git(&p.laptop, &["rev-parse", "HEAD"])?, review.local);
    fs::remove_file(p.laptop.join("notes"))?;
    change(&p.first, "remote-only", "new remote commit")?;
    git(&p.first, &["push"])?;
    let error = save(&p.laptop, &review, &result).unwrap_err();
    assert!(error.to_string().contains("saved locally"));
    assert_eq!(git(&p.laptop, &["show", "HEAD:rules.md"])?, "agreed text");
    assert_eq!(
        git(&p.remote, &["rev-parse", "main"])?,
        git(&p.first, &["rev-parse", "HEAD"])?
    );
    let old = preview(&p.laptop)?;
    change(&p.laptop, "extra.md", "unreviewed")?;
    assert!(save(&p.laptop, &old, &[]).is_err());
    Ok(())
}

#[test]
fn independent_additions_are_previewed_together() -> Result<()> {
    let p = Pair::new()?;
    let path = "context/90-rules-public.md";
    let header = "---\nsensitivity: public\n---\n# Rules\n\n";
    change(&p.first, path, &format!("{header}- Upstream\n"))?;
    git(&p.first, &["push"])?;
    change(&p.laptop, path, &format!("{header}- PEERCTX-LAPTOP-01\n"))?;
    let review = preview(&p.laptop)?;
    let combined = review.files[0].combined.clone().unwrap();
    assert_eq!(
        combined,
        format!("{header}- PEERCTX-LAPTOP-01\n- Upstream\n")
    );
    save(&p.laptop, &review, &[combined])?;
    assert!(appended_rules(path, None, "- A\n", "- B\n").is_none());
    change(&p.first, "one.txt", "ok")?;
    git(&p.first, &["pull", "--no-rebase", "--no-edit"])?;
    git(&p.first, &["push"])?;
    change(&p.laptop, "two.txt", "also ok")?;
    let clean = preview(&p.laptop)?;
    assert!(clean.files.is_empty());
    assert!(clean.diff.contains("two.txt"));
    save(&p.laptop, &clean, &[])?;
    assert_eq!(git(&p.remote, &["show", "main:one.txt"])?, "ok");
    Ok(())
}

#[test]
fn delete_edit_conflict_defers_to_git() -> Result<()> {
    let p = Pair::new()?;
    change(&p.first, "rules.md", "changed upstream")?;
    git(&p.first, &["push"])?;
    git(&p.laptop, &["rm", "rules.md"])?;
    git(&p.laptop, &["commit", "-m", "Remove rule"])?;
    assert!(
        preview(&p.laptop)
            .err()
            .unwrap()
            .to_string()
            .contains("with Git")
    );
    assert!(!p.laptop.join("rules.md").exists());
    Ok(())
}
