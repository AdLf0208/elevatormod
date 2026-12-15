#!/usr/bin/env python3
"""Generate the directional arrow model variants for the 16 elevators.

Upstream appends the standalone `elevatorid:arrow` model (one horizontal quad
just above the block, south by default) rotated by the block's facing when
`directional && show_arrow` (neoforge ElevatorBakedModel.java:69-79). At this
pin the same drawing is a blockstate variant: the cube model plus the arrow
quad element rotated by the same quarter turns as `arrival::arrow_quad`.

Run from the campaign root:  python3 ports/elevatorid/tools/gen_arrow_models.py
--check  verifies the committed files match regeneration byte for byte.
"""
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DYES = ["white", "orange", "magenta", "light_blue", "yellow", "lime", "pink",
        "gray", "light_gray", "cyan", "purple", "blue", "brown", "green",
        "red", "black"]
# Facing -> (from_xz, to_xz, texture rotation) in texels/degrees, from
# arrival::arrow_quad / arrival::arrow_texture_rotation.
QUADS = {
    "south": ([5.0, 10.0], [11.0, 16.0], 270),
    "west": ([10.0, 5.0], [16.0, 11.0], 0),
    "north": ([5.0, 0.0], [11.0, 6.0], 90),
    "east": ([0.0, 5.0], [6.0, 11.0], 180),
}


def model(dye, facing):
    (x1, z1), (x2, z2), rotation = QUADS[facing]
    faces = {side: {"texture": "#all", "uv": [0, 0, 16, 16]}
             for side in ("down", "up", "north", "south", "west", "east")}
    arrow_faces = {"up": {"texture": "#arrow", "rotation": rotation, "uv": [0, 0, 16, 16]}}
    doc = {
        "textures": {"all": f"elevatorid:block/elevator_{dye}",
                     "arrow": "elevatorid:block/arrow"},
        "elements": [
            {"from": [0, 0, 0], "to": [16, 16, 16], "faces": faces},
            {"from": [x1, 16.1, z1], "to": [x2, 16.1, z2], "faces": arrow_faces},
        ],
    }
    return (json.dumps(doc, indent=2) + "\n").encode()


def targets():
    for dye in DYES:
        for facing in QUADS:
            path = ROOT / f"assets/elevatorid/models/block/elevator_{dye}_arrow_{facing}.json"
            yield path, model(dye, facing)


def main():
    check = "--check" in sys.argv
    bad = 0
    for path, want in targets():
        if check:
            if not path.exists() or path.read_bytes() != want:
                print(f"drift: {path.relative_to(ROOT)}")
                bad += 1
        else:
            path.write_bytes(want)
    if check:
        print(f"{bad} drifted" if bad else "all arrow models byte-identical")
        return 1 if bad else 0
    print(f"wrote {len(DYES) * len(QUADS)} arrow models")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
