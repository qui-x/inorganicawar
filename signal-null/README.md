# SIGNAL//NULL — Atomic Evolution

Rust + Macroquad experimental side-scroller. Kept in its own subdirectory so the existing Inorganic War application remains untouched.

## Prototype controls
- Desktop: A/D or arrows to move, Space/Up to jump, Tab to cycle model states, Z for pulse feedback.
- Touch: left half moves, right half jumps, top-right cycles the atomic model.
- Landscape-first presentation.

## Current scope
This first scaffold includes side-scrolling movement, jumping, collectible signal fragments, an energy HUD, five atomic-model visual states and Ember/Supernova colors. The model states are visual prototypes; historically distinct mechanics are planned for the next iterations.

## Run
```sh
cd signal-null
cargo run --release
```

## Android
The GitHub Actions workflow builds an Android APK with Macroquad's cargo-quad-apk tool and uploads it as an artifact. A successful compile still needs validation on a physical Android device.
