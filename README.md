# i3cm-members

The members module of i3cm, namespace `members:`. It manages the members of an
association: a member is a person with a membership (entry, exit, fee class), may
belong to several departments, and departments have heads. The board is a committee
with its own documents.

Access rules follow the domain: the board sees the board documents, and a department
head sees the members of the departments they lead.

This repository will hold the declarative part of the module (types, aspects, views,
texts) and, later, its code (`ops/`, a WebAssembly component).

## Layout

- `i3cm/module.ts` — module manifest
- `i3cm/types/` — types
- `i3cm/aspects/` — aspects
- `i3cm/i18n/{de,en}.ftl` — texts
- `i3cm/ui/<namespace>.html` — UI templates
- `ops/` — module code (later)

## License

Apache License 2.0, see [LICENSE](LICENSE).
