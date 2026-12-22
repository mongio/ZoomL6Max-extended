# Pad per scena development

Start with the [patch authoring guide](../../../docs/development/creating-a-patch.md). Record the stock model and revision, hook or effect contract, and the scenario that checks the intended behavior.

Run from the repository root with an unpacked stock package for the chosen model and a fresh output directory.

```sh
cargo l6patch firmware STOCK_DIR firmware-pad-per-scena-test --patch pad-per-scena
```
