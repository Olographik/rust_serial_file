# Workspace instructions

This workspace is a collection of libraries shared with other projects. Each
top-level folder (for example `rust_serial_file/`, `rust_python_file/`,
`serialized_struct/`, `serialized_struct_derive/`, `sqlite_bench/`, `utils/`)
is an independent module. Keep public APIs stable and documented, since
downstream projects depend on them.

## Plans and design documents

Plans, designs, and requirements follow the document conventions of the
`myaitools` plugin. Use its skills, including in plan mode:

| Work | Skill |
|---|---|
| Large feature or new version, split into several features | `myaitools:road-map` |
| One feature, component, design, or refactor | `myaitools:feature` |
| Verification through the public interface only | `myaitools:black-box-test` |
| Check that documents, links, and code agree | `myaitools:docs-sync` |

- **Location:** documents are in the `docs/` folder of the module they concern,
  for example
  [rust_serial_file/docs/features/single/struct_file.md](rust_serial_file/docs/features/single/struct_file.md).
  A road-map that spans several modules is in `docs/road_maps/` at the
  repository root. If the work spans several modules, write one feature
  document per module.
- **Approval:** do not start implementing until the feature document, its
  road-map if any, and its black-box tests are written and approved.
- **Author:** use `Olographik` as the author of the documents.
- **Former format:** the documents in `docs/features/single/` that were
  completed before December 2026 were converted from `doc/requirements/`, which
  no longer exists. They have no black-box test. Write one, and have it
  approved, before changing the behavior of one of these features.
- **Do not use** the `requirements-plan` skill in `.claude/skills/` or the
  template in `skills/template/`. The skills above replace them.

## Code

Load `myaitools:rust` or `myaitools:python` before writing, changing, or
reviewing code in that language.
