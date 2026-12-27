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

`spells.ron` contains each spell's localization key, mana cost, unlock level and
UI color. `races.ron` contains each race's localization key, base health/mana pools,
per-level gains, skin tones and hair colors, alongside the shared eye and outfit
palettes. `gear_layers.ron` defines the armor layer labels, material costs, rope
requirements and protection values. `tools.ron` defines tool-head mappings,
localization keys and durability limits.

All three catalogs are loaded once, checked for complete and unique enum
coverage, and cached for the rest of the session. When adding a spell, race or
armor layer, update its RON definition and the corresponding tests. Keep
behavioral rules in Rust; move balance values and presentation metadata to RON.
