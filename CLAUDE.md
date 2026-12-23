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
- **Black-box tests:** the tests of these standalone features are in
  `{module}/docs/tests/feature_only/{feature_name}/`, for example
  [typed_records.md](rust_serial_file/docs/tests/feature_only/struct_file/typed_records.md).
  Update them, and have them approved, before changing the behavior of a
  feature.
- **Former format:** documents completed before December 2026 were converted
  from `doc/requirements/`, which no longer exists.

## Code

Load `myaitools:rust` or `myaitools:python` before writing, changing, or
reviewing code in that language.
