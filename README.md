# egui-dmi

`egui-dmi` is an experimental Rust project for letting a large language model
observe and manipulate an [egui](https://github.com/emilk/egui) interface through
a declarative JSON interface called DMI (Declarative Model Interface).

Instead of taking screenshots and moving a mouse, a model sends short JSON
commands. The library answers with the current widget state, applies state
changes, or toggles visibility. A runtime console lets a person or a model
type one JSON command per line while the application is running.

## Project layout

```text
src/ui/            design tokens, seven wrapped widgets, widget id registry
src/dmi/           command parsing, interfaces, state requests, state records,
                   runtime console, override store
demo/dmi_gallery/  full widget gallery with a live id panel and call bench
demo/dmi_matrix/   bare widget stage plus an automated parameter driver
demo/dmi_gate/     visibility, disabled, and closed-popup demonstration
build_docs/        interface reference, plans, blueprints, changelog
docs/              id-system and design-system explanations
```

## Quick start

```sh
cargo test --workspace
cargo run -p dmi-gallery
cargo run -p dmi-matrix
cargo run -p dmi-gate
```

Run the twelve-question test set (two training plus ten scored questions;
logs go to `logs/`, and the model name is requested at startup):

```sh
./tests/test_set.sh
```

The demos start a graphical window and a runtime console. Type one JSON
command per line in the terminal that started the program. Every response is
printed as one JSON line; the terminal has no prompt.
The test set writes every call to a JSONL log under `logs/`.
After all questions finish, it writes `<model-name>_score.md` in the project root.

```json
{"request_type":"OBSERVATION","interface":"list_widgets","target_id":0,"complexity":"standard"}
{"request_type":"OBSERVATION","interface":"check_widget_status","target_id":1,"complexity":"complex"}
{"request_type":"STATE","interface":"change_widget_status","target_id":1,"complexity":"standard","widget_text":"new label"}
{"request_type":"STATE","interface":"switch_widget_visibility","target_id":1,"complexity":"simple"}
```

## Interface summary

- Request types: `STATE` and `OBSERVATION`, uppercase.
- `greet`: self-check on target id 0.
- `list_widgets`: list widgets; simple gives id and name, standard adds type, complex adds parent.
- `check_widget_status`: read state with three detail tiers.
- `change_widget_status`: change state; it waits for the widget's next frame,
  so it must be sent through the runtime console.
- `switch_widget_visibility`: toggle the target's own visible flag; it completes
  in the current frame and also works through the synchronous `call_dmi` entry.

Failure responses grow with the requested tier:

| tier | fields |
| --- | --- |
| `simple` | `result`, `error_code` |
| `standard` | plus `reason` |
| `complex` | plus `suggestion` |

A hidden or disabled widget refuses `change_widget_status` with
`ACTION_FAILED`. `switch_widget_visibility` restores visibility; there is no
DMI interface that restores a disabled widget, so the application must enable
it again.

The complete reference is in [build_docs/interface.md](build_docs/interface.md).

## Testing

```sh
cargo test --workspace
python3 demo/dmi_matrix/drive.py
```

The matrix driver launches `target/debug/dmi-matrix`, enumerates every widget,
and checks every parameter at every detail tier. The current matrix covers
24 targets, 17 parameters, and 3 tiers.

## Documentation

- [build_docs/interface.md](build_docs/interface.md): interfaces, error codes,
  command and response examples.
- [docs/id-system.md](docs/id-system.md): widget id allocation and reuse.
- [docs/design-system.md](docs/design-system.md): design tokens, widgets, and
  the DMI command entry.
- [build_docs/structure.md](build_docs/structure.md): project structure.
- [build_docs/plan](build_docs/plan) and
  [build_docs/blueprint](build_docs/blueprint): task plans and approved designs.
