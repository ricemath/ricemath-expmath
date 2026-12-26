//! Repository test (left out of the crate package): README and guide links point to files of the repository.

const REPO_LINKS: &str = "https://github.com/ricemath/ricemath-expmath/blob/main/";

#[test]
fn readme_and_guide_links_resolve() -> Result<(), Box<dyn core::error::Error>> {
    // Given README and guides, when local links are followed, then every target exists in the repo.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).canonicalize()?;
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page)?;
        let parent = page.parent().ok_or("page has no parent")?;
        for suffix in text.split("](").skip(1) {
            let (link, _) = suffix.split_once(')').ok_or("unclosed Markdown link")?;
            let local = link.strip_prefix(REPO_LINKS);
            if local.is_none() && link.starts_with("https://") {
                continue;
            }
            assert!(
                local.is_some() || link.starts_with('#') || !page.ends_with("README.md"),
                "relative link in {}: {link}",
                page.display()
            );
            let target = local
                .unwrap_or(link)
                .split('#')
                .next()
                .ok_or("missing link path")?;
            let resolved = if target.is_empty() {
                page.clone()
            } else if local.is_some() {
                root.join(target)
            } else {
                parent.join(target)
            };
            let resolved = resolved.canonicalize()?;
            assert!(resolved.starts_with(&root), "link escapes repo: {link}");
        }
    }
    Ok(())
}
