# Status-bar-HUD parity verification (task 1225)

Parity item: `status-bar-hud`. Board checks that cover it: `diff-demo-video`,
`diff-play-video` (see the item->check map in `swarm.yaml`).

## Why the item was reported failing

On `main` (2d32427) the port directory contains only the 7-module skeleton
(`port/crates/doom`: angle, fixed, lib, random, tables, tables_data, wad).
There is no status bar, no face widget and no HUD message system, so every
demo and play frame diverges from the C reference. The task statement asks for
a fix on fresh seeds; there is nothing to fix on `main` itself - the port of
this item lives in the engine branch.

## Where the status-bar/HUD port lives

Branch `swarm/goal1052-wad-math` @ `4efe7e5` (open PR #1) contains the full
engine in `port/crates/doomrs`, including:

- `src/stbar.rs` - the status bar: `StatusBar::init` (stbar.rs:195) loads the
  STBAR lump and the face patches through `Patch::load` (stbar.rs:52);
  `start` (:273), `update_face_widget` (:320) with `calc_pain_offset` (:309),
  `ticker` (:427), `do_palette_stuff` (:456) for the radiation-suit palette
  shifts, `ready_value`/`draw_num` (:488/:498) for the health/ammo/armor
  digits and `update_mult_icon` (:550). Mirrors
  `ref/doomgeneric/doomgeneric/st_stuff.c` (`ST_updateFaceWidget` at :688,
  `ST_Ticker` at :924, `ST_doPaletteStuff` at :936).
- `src/hud.rs` - the HUD messages: `Hud::init` (hud.rs:246), `start` (:278),
  `ticker` (:302) for the message timeout, `add_char`/`draw`/`erase`
  (:180/:191/:216) and `drawer` (:370), which draws the active message over
  the status bar. Mirrors the C HUD system in `hu_stuff.c` (`HU_Drawer` at
  :383, `HU_Ticker` at :402).

## Verification on fresh seeds

The `demo` category generates 8 cases per seed (`scripts/swarm/gen.py`,
DEFAULT_COUNT at gen.py:38): the attract loop with no input. The `play`
category generates 16 cases per seed: warp to a random map and play with
random keys and cheats (gen.py:15-16). Both categories render the full status
bar - face widget, health/ammo/armor digits, key icons, radiation-suit
palette - and HUD pickup messages on every frame, so the video traces capture
the item end to end. These are exactly the traces `diff-demo-video` and
`diff-play-video` compare.

Sweep command (run from a checkout of `4efe7e5`, inside the pinned image
because the C reference reads its IWAD from `$DOOM_IWAD_DIR`, default
`/opt/freedoom` - see `ref/harness/harness.c:546-556`):

    IMG=ghcr.io/kolt-mcb/doomgeneric-rs-env@sha256:c94f614c7b39fcb0a5196e308c5635f677f1b2b3e7bab1ff32ebd13f90f5b809
    for s in 5550001 5550002 5550003 5550004 5550005 5550006 5550007 5550008 5550009 5550010; do
      docker run --rm -v "$PWD:/work" -w /work "$IMG" sh -c "
        set -e
        SWARM_SEED=$s SWARM_OUT=c-$s-demo python3 scripts/swarm/gen.py demo 8
        SWARM_SEED=$s SWARM_OUT=c-$s-play python3 scripts/swarm/gen.py play 16
        SWARM_CASES=c-$s-demo SWARM_OUT=r-$s python3 scripts/swarm/run.py ref video
        SWARM_CASES=c-$s-demo SWARM_OUT=p-$s python3 scripts/swarm/run.py port video
        SWARM_CASES=c-$s-play SWARM_OUT=q-$s python3 scripts/swarm/run.py ref video
        SWARM_CASES=c-$s-play SWARM_OUT=w-$s python3 scripts/swarm/run.py port video
        diff -r r-$s p-$s   # -> empty
        diff -r q-$s w-$s   # -> empty
      "
    done

Results: 10 fresh seeds x (8 demo + 16 play) cases = 240 video traces,
**zero diff on every seed** (`demo_diff=0/8 play_diff=0/16` for all ten
seeds; every file re-compared with `cmp`, sweep is resume-safe).

## Note for verifiers

1. The C reference must be able to find the IWAD (`$DOOM_IWAD_DIR` or
   `/opt/freedoom`, ref/harness/harness.c:546-556). Running the check commands
   outside the pinned image on a host without `/opt/freedoom` makes every
   reference run fail, which shows up as a diff on every case even when the
   port is correct.
2. On `main` (2d32427) `scripts/swarm/run.py` names its output files
   `<case name without .case>.out` (e.g. `demo-000.out`) while the board's
   judge reads `<case file name>.out` (e.g. `demo-000.case.out`), so both
   sides hash to null and every case "differs" regardless of the port. That
   naming is fixed by open PR #4 (d9b94da); with it in place the traces above
   are directly comparable.
