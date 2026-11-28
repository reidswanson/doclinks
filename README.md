# doclinks

Checks that links from Markdown pages to lines of code still point at the lines they were written for.

A page that explains code can link to the lines that do what it says:

```markdown
[`waits`](../src/table.rs#L239-L254)
```

Such a link goes stale whenever the code above it moves, and nothing notices.
`doclinks` reads every such link of a repository's pages and reports the ones that no longer point at the item they name.

- [The specification](docs/spec.md): how a link is written, what is checked, and the command.
- [The docs](docs/README.md): the rest, for working on `doclinks` itself.

## Using it

Version 0.1.0 is being moved here from `zimo-scorer`; this section is written when it is tagged.

## Licence

MIT or Apache-2.0, at your choice ([LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE)).

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.
