# doclinks

Checks that links from Markdown pages to lines of code still point at the lines they were written for.

A page that explains code can link to the lines that do what it says:

```markdown
[`waits`](../src/table.rs#L239-L254 "9c41e07a 1b22c3d4")
```

Such a link goes stale when the code moves, and its prose goes stale when the code changes.
A link carries a record of the text it pointed at; `doclinks` reports each link that has drifted from it, puts back the ones that only moved, and lists the ones whose code has changed since.

- [The specification](docs/spec.md): how a link is written, what is checked, and the command.
- [The docs](docs/README.md): the rest, for working on `doclinks` itself.

## Using it

A Rust project checks its pages in its own tests, with `doclinks` as a dev-dependency:

```toml
[dev-dependencies]
doclinks = { git = "https://github.com/reidswanson/doclinks", tag = "v0.2.0" }
```

And a test such as this one:

```rust
//! This repository's own pages, checked inside `cargo test`.

use std::path::Path;

#[test]
fn the_repository_has_no_bad_link() {
    // The repository's top: the crate's directory, or as many `/..` above it as the crate is deep.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let options = doclinks::Options::load(root).expect("the settings can be read");
    let report = doclinks::check_tree(root, &options).expect("the pages can be checked");
    assert!(report.problems.is_empty(), "{report}");
}
```

Any project installs the command, for `--fix`, `--record` and `--strict`, and for CI where there is no Rust test:

```sh
cargo install --git https://github.com/reidswanson/doclinks --tag v0.2.0 --locked
```

[When to run each](docs/spec.md#when-to-run-each) says which command is for what.

## AI disclosure

Most of this project's code, tests and documentation were written by AI models, from specifications and reviews directed by a human.
Much of what the project accepts and what it produces has been reviewed with care.
Large parts of the code and tests behind that have not been read line by line by a person.
Use it at your own risk; the licence's disclaimer of warranty applies.

## Licence

MIT or Apache-2.0, at your choice ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)).

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
