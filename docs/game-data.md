# Game data

Static gameplay definitions live in `assets/data/` as RON documents.
Rust owns the rules and validation; RON owns values that should be easy to
extend or balance without editing gameplay logic.

## Loading

Use `crate::data::load_ron::<T>(file)` to deserialize a document from
`assets/data/`. The loader:

- accepts only relative paths inside the data directory;
- uses the bounded, symlink-aware file reader shared with settings and saves;
- returns a descriptive error containing the path and RON parser error.

Definitions that are needed synchronously by existing gameplay systems can
wrap the loader in a `OnceLock`, so each document is parsed only once.

## Recipes

`recipes.ron` contains tuples in the order
`(input block, input quantity, output block, output quantity)`. The recipe
catalog validates positive quantities and stackable input/output blocks before
it is exposed to crafting and the workshop UI.

When adding a recipe, update `assets/data/recipes.ron` and the recipe tests.
Do not add recipe-specific branching to the inventory or crafting systems.
