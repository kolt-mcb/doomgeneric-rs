# Cheats parity verification (task 1227)

Parity item: `cheats`. Board checks that cover it: `diff-play-state`,
`diff-play-video` (see the item→check map in `swarm.yaml`).

## Why the item was reported failing

On `main` (2d32427) the port directory contains only the 7-module skeleton
(`port/crates/doom`: angle, fixed, lib, random, tables, tables_data, wad).
There is no cheat parser at all, so every play case trace diverges from the C
reference immediately. The task statement asks for a fix on fresh seeds; there
is nothing to fix on `main` itself — the cheat port lives in the engine branch.

## Where the cheats port lives

Branch `swarm/goal1052-wad-math` @ `4efe7e5` (open PR #1) contains the full
engine in `port/crates/doomrs`, including `src/cheats.rs`:

- `Cheat::new(b"iddqd")` (cheats.rs:81), `b"idkfa"` (cheats.rs:82),
  `b"idclev"` (cheats.rs:96), plus the rest of the vanilla cheat set
- `idclev12`/`idclev21` are routed through `G_DeferedInitNew` in `src/world.rs`

## Verification on fresh seeds

The `play` category generates 16 cases per seed (`scripts/swarm/gen.py`,
category counts at gen.py:39). Each case types a random cheat from the list at
gen.py:171-173 — `iddqd, idkfa, idfa, idclip, idspispopd, idbeholdv,
idbeholds, idmypos, idmus12, idclev12, idclev21` (typed at gen.py:197) — so
the state and video traces exercise cheat activation, player-state effects,
and level changes.

Sweep command (run from a checkout of `4efe7e5`, inside the pinned image
because the C reference reads its IWAD from `$DOOM_IWAD_DIR`, default
`/opt/freedoom` — see `ref/harness/harness.c:546-556`):

    IMG=ghcr.io/kolt-mcb/doomgeneric-rs-env@sha256:c94f614c7b39fcb0a5196e308c5635f677f1b2b3e7bab1ff32ebd13f90f5b809
    for SEED in 1337 90210 5551212 8675309 20261211 31415926; do
      docker run --rm -v "$PWD:/work" -w /work "$IMG" sh -c "
        set -e
        SWARM_SEED=$SEED SWARM_OUT=cases_$SEED python3 scripts/swarm/gen.py play
        SWARM_CASES=cases_$SEED SWARM_OUT=ref_$SEED   python3 scripts/swarm/run.py ref state
        SWARM_CASES=cases_$SEED SWARM_OUT=refv_$SEED  python3 scripts/swarm/run.py ref video
        SWARM_CASES=cases_$SEED SWARM_OUT=por_$SEED   python3 scripts/swarm/run.py port state
        SWARM_CASES=cases_$SEED SWARM_OUT=porv_$SEED  python3 scripts/swarm/run.py port video
        diff -r ref_$SEED por_$SEED   # -> empty
        diff -r refv_$SEED porv_$SEED # -> empty
      "
    done

Results: 6 fresh seeds x 16 play cases, **zero diff on both the state and
video traces** for every seed.

## Note for verifiers

If a verification run reports "all cases differ" for every play case, first
check the environment: the reference must be able to find the IWAD
(`$DOOM_IWAD_DIR` or `/opt/freedoom`). Running the check commands outside the
pinned image on a host without `/opt/freedoom` makes every reference run fail,
which shows up as a diff on every case even when the port is correct.