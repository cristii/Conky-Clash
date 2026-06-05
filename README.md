# ClonkyClash 3D Bare Bones

Minimal local physics prototype for ClonkyClash 3D, built with Rust, Bevy, and Avian 3D.

This is the first playable target, not a polished game. It uses primitive cuboids, simple hinge joints, keyboard-driven joint motors, a logical sumo ring, shove impulses, weak torso balance assist, score tracking, and debug logs.

## Tech Stack

- Rust 2021
- Bevy 0.18
- Avian 3D 0.6

## Run

```sh
cargo run
```

The app expects a working desktop display for the normal windowed run.

For display-less validation or CI:

```sh
CLONKY_HEADLESS=1 CLONKY_EXIT_AFTER_SECS=3 cargo run
```

`CLONKY_HEADLESS=1` skips window creation. `CLONKY_EXIT_AFTER_SECS` is an optional validation hook that exits after the given number of seconds.

## Controls

Player 1:

- `Q`: left hip forward
- `W`: right hip forward
- `A`: left hip back
- `S`: right hip back
- `Space`: shove

Player 2:

- `O`: left hip forward
- `P`: right hip forward
- `K`: left hip back
- `L`: right hip back
- `Enter`: shove

## Validation

```sh
cargo fmt
cargo check
cargo run
```

If the current shell has an invalid `DISPLAY`, use the headless validation command above.

## Current Prototype Features

- Flat static arena and visible logical ring disc
- Two dynamic primitive physics puppets
- Torso, left thigh, left calf, right thigh, right calf per puppet
- Revolute hip and knee joints
- Hip motor intent buffering from keyboard input
- Shove impulse per player
- Weak torso balance torque
- Torso-based ring-out detection
- Score increment and round reset
- Fixed camera, point light, minimal HUD
- Console debug logs for spawn, ring distance, score, and active motors

## Known Issues

- Joint anchors are still primitive and need tuning.
- Movement feel is rough and intentionally bare-bones.
- Knees currently use a small hold torque, but only hips are directly player-driven.
- No arms, menus, audio, AI, online play, art pass, or polished HUD yet.

## Recommended Next Step

Tune the puppet joint frames, limb spacing, and hip motor torque until alternating inputs produce a readable stumble/step cycle before adding more limbs or presentation work.
