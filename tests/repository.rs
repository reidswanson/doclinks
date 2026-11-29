//! This repository's own pages, checked inside `cargo test`, which is how a stale link fails CI
//! (docs/spec.md, "Running it").

use std::path::{Path, PathBuf};

use doclinks::{Options, check_tree, markdown_files};

/// The repository's top, which is the crate's.
const ROOT: &str = env!("CARGO_MANIFEST_DIR");

#[test]
fn the_repository_has_no_bad_link() {
    let root = Path::new(ROOT);
    let files = markdown_files(root).expect("the repository's Markdown files can be listed");
    // One page at the top, one deep, and one in a hidden directory that `.gitignore` excludes
    // and then takes back. No count is asserted, since pages come and go.
    for page in ["README.md", "docs/spec.md", ".claude/README.md"] {
        assert!(
            files.contains(&PathBuf::from(page)),
            "the walk finds {page}; it found {files:?}"
        );
    }
    // The settings of the root, as the command reads them and as a project's own test does.
    let options = Options::load(root).expect("the settings can be read");
    let report = check_tree(root, &options).expect("the repository's pages can be checked");
    assert!(report.problems.is_empty(), "{report}");
}
