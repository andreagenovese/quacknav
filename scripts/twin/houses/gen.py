"""Five-room houses for the twin: `casa_libera` (bare rooms, doors only),
`casa_arredata` (furniture, a corridor, narrow gaps, two holes), and a
seven-room `casa_grande` (furnished, two holes, a corridor turning 90
degrees, nothing that blocks: every door 0.9 m or more, every gap beside
furniture or a hole 0.6 m or more); and `casa_ingombra`, casa_arredata
with things put down since its map was made — a bag and a basket in the
corridor, a box narrowing the living room's door, a chair's legs in the
kitchen, a toy on the way to the bedroom — in the scene and not in its
truth (the pilot's bench on the twin, docs/rl-pilot.md: the oracle draws
the map from the truth, so the map does not know them); and `casa_viva`, casa_arredata
with things that move (mocap bodies the twin's body wrapper moves, see
scripts/twin/viewer/movers.py): someone standing in the kitchen's door
who steps away once the duck comes near, someone walking up and down the
corridor, a cat going round the living room; and `casa_porta`, casa_arredata
with someone standing in the office's door, its only way in, who steps
aside once the duck has been near a while; and two of Pollen's own test
rooms, for comparing with their mapper on ground they know: `pollen_vslam`,
microduck_rl's `vslam_room.xml` (develop, 2026-09-08: 11 x 11 m, walls 2 m,
six pillars), and `pollen_salotto`, the `living_room()` of their maploc's
`tests/sim.rs` (4 x 3 m, a table open underneath, a sofa end, a low
cabinet, a 15 cm box), moved so their start (1.0, 0.8) is the twin's
spawn at the origin.

And two houses neither side has tuned on, written 2026-11-14 for the
comparison with Pollen: `casa_nuova_l`, an L-shaped flat of four rooms off
a hall, and `casa_nuova_open`, an open plan (kitchen island, a sofa in the
middle of the room) with a narrow hallway to two bedrooms. No holes:
Pollen's duck on its own has no drop guard, and the comparison is about the
map and the pose.

A box is (name, x0, x1, y0, y1, h); a seventh field makes it a cylinder
of radius (x1 - x0) / 2 ("cyl") or raises its bottom to that height (a
number: a table top, in the scene only, not an obstacle at the duck's
height), or ("rot", yaw) turns it by yaw radians about its centre.

And `casa_storta` (2026-11-26), a house as users have them rather than as
a grid draws them: an outer wall at an angle, a cut corner and a bay
window, a partition that leans, a column and round tables, a sofa, an
armchair, a bed and a bookcase each at its own angle. Every other twin
house is boxes square to one frame, and in their square rooms a narrow
view fits a lookalike as well as the true place (docs/results.md, GF7
and GF8).

Writes, per house: <robot dir>/<name>.xml and scene_<name>.xml (MuJoCo),
<out>/<name>.toml (maploc evaluate truth, cm), <out>/<name>.world.json
(paper twin), <out>/<name>.truth.json (holes and rooms, for scoring drops).

    python3 gen.py <robot dir> <out dir> [house ...]
"""
import json, sys
from pathlib import Path

ROBOT, OUT = Path(sys.argv[1]), Path(sys.argv[2])
T, H = 0.12, 0.50  # wall thickness and height
X0, X1, Y0, Y1 = -4.0, 4.0, -3.0, 3.0


def bounds(x0, x1, y0, y1):
    """The house's outer walls (the default 8 x 6 m unless a house says)."""
    global X0, X1, Y0, Y1
    X0, X1, Y0, Y1 = x0, x1, y0, y1


def wall_x(name, y, xa, xb, doors):
    """A wall along x at y from xa to xb, minus the door intervals."""
    out, x = [], xa
    for d0, d1 in sorted(doors) + [(xb, xb)]:
        if d0 - x > 1e-6:
            out.append((f"{name}_{len(out)}", x, d0, y - T / 2, y + T / 2, H))
        x = d1
    return out


def wall_y(name, x, ya, yb, doors):
    out, y = [], ya
    for d0, d1 in sorted(doors) + [(yb, yb)]:
        if d0 - y > 1e-6:
            out.append((f"{name}_{len(out)}", x - T / 2, x + T / 2, y, d0, H))
        y = d1
    return out


def outer():
    return [("wall_south", X0 - T / 2, X1 + T / 2, Y0 - T / 2, Y0 + T / 2, H),
            ("wall_north", X0 - T / 2, X1 + T / 2, Y1 - T / 2, Y1 + T / 2, H),
            ("wall_west", X0 - T / 2, X0 + T / 2, Y0, Y1, H),
            ("wall_east", X1 - T / 2, X1 + T / 2, Y0, Y1, H)]


def floor_tiles(holes):
    """The floor rectangle minus the holes, as non-overlapping boxes."""
    xs = sorted({X0 - 0.1, X1 + 0.1} | {h[0] for h in holes} | {h[1] for h in holes})
    ys = sorted({Y0 - 0.1, Y1 + 0.1} | {h[2] for h in holes} | {h[3] for h in holes})
    tiles = []
    for i in range(len(xs) - 1):
        for j in range(len(ys) - 1):
            cx, cy = (xs[i] + xs[i + 1]) / 2, (ys[j] + ys[j + 1]) / 2
            if any(h[0] < cx < h[1] and h[2] < cy < h[3] for h in holes):
                continue
            tiles.append((xs[i], xs[i + 1], ys[j], ys[j + 1]))
    return tiles


def house_libera():
    bounds(-4.0, 4.0, -3.0, 3.0)
    boxes = outer()
    boxes += wall_x("wS", -0.8, X0, X1, [(-3.3, -2.5), (0.5, 1.3), (2.4, 3.2)])
    boxes += wall_y("wAB", -1.4, -0.8, Y1, [(0.6, 1.4)])
    boxes += wall_y("wBC", 1.4, -0.8, Y1, [(1.6, 2.4)])
    boxes += wall_y("wDE", 0.3, Y0, -0.8, [(-2.4, -1.6)])
    rooms = {"A": [-4, -1.4, -0.8, 3], "B": [-1.4, 1.4, -0.8, 3], "C": [1.4, 4, -0.8, 3],
             "D": [-4, 0.3, -3, -0.8], "E": [0.3, 4, -3, -0.8]}
    goals = {"A": [-2.7, 1.8], "C": [2.7, 0.6], "D": [-2.0, -2.0], "E": [2.2, -2.0], "home": [0.0, 0.0]}
    return boxes, [], rooms, goals, []


def house_arredata():
    bounds(-4.0, 4.0, -3.0, 3.0)
    boxes = outer()
    # The corridor, y in [-0.5, 0.5], the whole width; the rooms off it.
    boxes += wall_x("wN", 0.5, X0, X1, [(-2.8, -2.0), (1.0, 1.8)])
    boxes += wall_x("wS", -0.5, X0, X1, [(-3.2, -2.4), (-0.9, -0.2), (3.0, 3.6)])
    boxes += wall_y("wKL", -0.3, 0.5, Y1, [(1.9, 2.6)])
    boxes += wall_y("wBO", -1.3, Y0, -0.5, [])
    boxes += wall_y("wOB", 1.4, Y0, -0.5, [])
    furniture = [
        # kitchen
        ("counter", -3.9, -1.5, 2.4, 2.9, 0.45), ("kit_table", -2.2, -1.4, 1.2, 1.8, 0.40),
        ("fridge", -3.9, -3.4, 0.6, 1.2, 0.50),
        # living: the coffee table 0.5 m from the sofa
        ("sofa", 0.6, 2.4, 2.4, 2.9, 0.40), ("coffee_table", 1.0, 2.0, 1.5, 1.9, 0.30),
        ("bookshelf", -0.2, 0.2, 0.6, 1.4, 0.50),
        # bedroom: 0.6 m between the bed and the wardrobe
        ("bed", -3.9, -2.5, -2.9, -1.4, 0.45), ("armadio", -1.9, -1.4, -2.9, -1.8, 0.50),
        # office
        ("desk", -1.2, 0.2, -2.9, -2.4, 0.45), ("shelf", 0.8, 1.3, -2.9, -1.2, 0.50),
        ("chair", -0.5, -0.1, -2.2, -1.8, 0.25),
        # bath
        ("tub", 2.6, 3.9, -2.9, -2.2, 0.35), ("sink", 3.5, 3.9, -1.9, -1.4, 0.45),
        # a low thing in the corridor, well off every door
        ("shoes", -3.6, -3.4, 0.05, 0.25, 0.07),
    ]
    boxes += furniture
    # The stairwell in the corridor, on the way to the bath's door: the
    # passage beside it 0.49 m (house2's is 0.54). A sunken corner in the
    # living room, against its walls.
    holes = [(2.0, 2.6, -0.44, -0.05), (3.0, 3.8, 2.1, 2.94)]
    rooms = {"kitchen": [-4, -0.3, 0.5, 3], "living": [-0.3, 4, 0.5, 3], "corridor": [-4, 4, -0.5, 0.5],
             "bedroom": [-4, -1.3, -3, -0.5], "office": [-1.3, 1.4, -3, -0.5], "bath": [1.4, 4, -3, -0.5]}
    goals = {"kitchen": [-2.9, 1.9], "living": [1.4, 1.2], "bedroom": [-2.1, -1.1],
             "office": [-0.6, -1.3], "bath": [3.3, -1.2], "home": [0.0, 0.0]}
    return boxes, holes, rooms, goals, ["shoes", "chair"]


def house_ingombra():
    """casa_arredata, and what was put down since (scene only)."""
    boxes, holes, rooms, goals, low = house_arredata()
    unmapped = [
        ("bag", "box", -1.6, -1.3, -0.05, 0.25, 0.20),
        ("basket", "box", -0.5, -0.25, -0.35, -0.1, 0.30),
        ("box_door", "box", 1.05, 1.3, 0.62, 0.85, 0.25),
        ("toy", "box", -2.4, -2.25, -0.95, -0.8, 0.12),
    ] + [(f"chair_leg{k}", "cyl", -2.45 + dx, 1.05 + dy, 0.015, 0.45) for k, (dx, dy) in enumerate([(-0.19, -0.19), (0.19, -0.19), (-0.19, 0.19), (0.19, 0.19)])]
    return boxes, holes, rooms, goals, low, unmapped


def house_viva():
    """casa_arredata, and what moves in it (scene and truth's `movers`,
    never the map). Each mover: a name, a kind, its body (radius, height),
    its speed and its places; movers.py says what each kind does."""
    boxes, holes, rooms, goals, low = house_arredata()
    movers = [
        # Someone in the kitchen's door (wN, x -2.8..-2.0): steps into the
        # kitchen's free east side once the duck has been near a while,
        # and back to the door when it is far.
        {"name": "person_door", "kind": "linger", "r": 0.14, "h": 0.9, "speed": 0.4,
         "at": [-2.4, 0.5], "away": [-0.9, 1.0], "linger_s": [3.0, 8.0]},
        # Someone walking the corridor's west half and back, off the
        # stairwell; waits when the duck is in the way.
        {"name": "person_corridor", "kind": "patrol", "r": 0.14, "h": 0.9, "speed": 0.35,
         "path": [[-3.2, 0.15], [1.4, 0.15]], "pause_s": [2.0, 6.0]},
        # A cat going round the living room's free floor.
        {"name": "cat", "kind": "patrol", "r": 0.10, "h": 0.22, "speed": 0.25,
         "path": [[0.45, 1.0], [2.6, 1.15], [2.45, 2.1], [0.5, 2.05]], "pause_s": [2.0, 8.0]},
    ]
    return boxes, holes, rooms, goals, low, [], movers


def house_gente():
    """casa_arredata, and four people walking between its rooms (and
    casa_viva's cat): the house to measure how the duck meets someone in
    a door, in the corridor beside the stairwell, and in a room's middle,
    with the pilot and with the stick (2026-10-26). Each person walks a
    path from a spot in one room to a spot in another, through the doors,
    there and back, pausing at each end; their spots keep 0.5 m off the
    duck's goals. The same `movers` drive the paper twin's (quack-rl's
    `twin:casa_gente`): the simulator reads this file too."""
    boxes, holes, rooms, goals, low = house_arredata()
    movers = [
        # Kitchen to bedroom: the kitchen's door (wN, x -2.8..-2.0), the
        # corridor's west end, the bedroom's door (wS, x -3.2..-2.4).
        {"name": "person_kb", "kind": "patrol", "r": 0.14, "h": 0.9, "speed": 0.4,
         "path": [[-2.5, 1.0], [-2.4, 0.5], [-2.8, 0.0], [-2.8, -0.5], [-2.8, -1.0]], "pause_s": [3.0, 10.0]},
        # Living room to office: the living's door (wN, x 1.0..1.8), west
        # along the corridor, the office's door (wS, x -0.9..-0.2).
        {"name": "person_lo", "kind": "patrol", "r": 0.14, "h": 0.9, "speed": 0.5,
         "path": [[0.6, 1.2], [1.4, 0.5], [1.4, 0.0], [-0.55, 0.0], [-0.55, -0.5], [0.3, -1.5]], "pause_s": [3.0, 10.0]},
        # Bath to the living room, past the stairwell (x 2.0..2.6, y
        # -0.44..-0.05) on its north side: the bath's door (wS, x
        # 3.0..3.6), the corridor at y 0.25, the living's door.
        {"name": "person_bl", "kind": "patrol", "r": 0.14, "h": 0.9, "speed": 0.45,
         "path": [[2.0, -1.5], [3.3, -1.0], [3.3, -0.5], [3.3, 0.25], [1.4, 0.25], [1.4, 0.5], [1.5, 0.9], [2.6, 1.2]], "pause_s": [3.0, 10.0]},
        # Someone walking the corridor's west half and back (casa_viva's).
        {"name": "person_corridor", "kind": "patrol", "r": 0.14, "h": 0.9, "speed": 0.35,
         "path": [[-3.2, 0.15], [1.4, 0.15]], "pause_s": [2.0, 6.0]},
        # A cat going round the living room's free floor (casa_viva's).
        {"name": "cat", "kind": "patrol", "r": 0.10, "h": 0.22, "speed": 0.25,
         "path": [[0.45, 1.0], [2.6, 1.15], [2.45, 2.1], [0.5, 2.05]], "pause_s": [2.0, 8.0]},
    ]
    return boxes, holes, rooms, goals, low, [], movers


def house_porta():
    """casa_arredata, and someone standing in the office's door: 0.7 m, the
    only way in, so a person there (0.28 m left either side) shuts the room.
    Once the duck has been near a while they step into the office, off the
    way, and back to the door when the duck has gone far. What it tests: a
    thing booked in a door that then leaves (the books forgotten on seen
    floor, against waiting for a "no way" stuck). The goals go in and out
    of the office between far rooms, so the person is back in the door for
    every visit."""
    boxes, holes, rooms, goals, low = house_arredata()
    movers = [
        {"name": "person_office", "kind": "linger", "r": 0.14, "h": 0.9, "speed": 0.35,
         "at": [-0.55, -0.5], "away": [0.4, -1.0], "linger_s": [10.0, 20.0],
         # Noticed late, gone late: the duck meets them in the door.
         "near_m": 0.5},
    ]
    goals = {"office": goals["office"], "kitchen": goals["kitchen"], "office_w": [-1.0, -1.0],
             "bath": goals["bath"], "office_e": [0.0, -1.3], "home": goals["home"]}
    return boxes, holes, rooms, goals, low, [], movers


def house_grande():
    """Seven rooms, 9 x 7 m, furnished, two holes, and no passage the duck
    cannot take: the house to test the whole stack on, not its limits
    (2026-09-30). The corridor, 1.2 m wide, runs east from the west wall
    and turns 90 degrees south at x 1.3, down to the south wall: the
    kitchen and a long living room north of it, a bedroom and the bath in
    the corner the turn leaves, the study and a second bedroom opening off
    the south leg. The stairwell stands against the living room's north
    wall and a sunken corner in the second bedroom, well off every door."""
    bounds(-4.5, 4.5, -3.5, 3.5)
    boxes = outer()
    # the corridor: y in [-0.6, 0.6] for x < 1.9, then x in [0.7, 1.9] south
    boxes += wall_x("wN", 0.6, X0, X1, [(-3.4, -2.5), (0.0, 1.2)])
    boxes += wall_x("wS", -0.6, X0, 0.7, [(-3.4, -2.5), (-1.0, -0.1)])
    boxes += wall_y("wCW", 0.7, Y0, -0.6, [])
    boxes += wall_y("wCE", 1.9, Y0, 0.6, [(-1.1, -0.2), (-2.6, -1.7)])
    boxes += wall_x("wSB", -1.3, 1.9, X1, [])
    boxes += wall_y("wKL", -1.5, 0.6, Y1, [(1.8, 2.8)])
    boxes += wall_y("wBB", -1.5, Y0, -0.6, [])
    furniture = [
        # kitchen
        ("counter", -4.4, -2.0, 3.0, 3.44, 0.45), ("kit_table", -3.6, -2.8, 1.6, 2.2, 0.40),
        ("fridge", -4.4, -3.9, 0.7, 1.2, 0.50),
        # living room: the stairwell against the north wall
        ("bookshelf", -1.4, -1.0, 0.7, 1.4, 0.50), ("coffee_table", 1.4, 2.0, 1.4, 1.9, 0.30),
        ("sofa", 2.6, 3.2, 1.6, 3.3, 0.40), ("tv_stand", 4.0, 4.4, 2.0, 3.2, 0.50),
        ("armchair", 3.8, 4.4, 0.75, 1.35, 0.40),
        # study, off the corridor's south leg
        ("desk", 3.4, 4.4, 0.05, 0.5, 0.45), ("shelf", 2.4, 3.0, 0.2, 0.5, 0.50),
        ("chair", 3.7, 4.1, -0.55, -0.15, 0.25),
        # bedroom
        ("bed", -4.4, -3.0, -3.4, -1.8, 0.45), ("armadio", -2.1, -1.6, -3.4, -2.4, 0.50),
        # bath
        ("tub", -1.4, 0.6, -3.4, -2.7, 0.35), ("sink", 0.2, 0.6, -1.6, -1.1, 0.45),
        # second bedroom: the bed along its north wall, 0.65 m from the sunken corner
        ("bed2", 2.8, 4.4, -1.95, -1.4, 0.45),
        # corridor: a low shoe rack at the west end, a plant at the south end
        ("shoes", -4.3, -4.0, -0.1, 0.3, 0.07), ("plant", 1.0, 1.6, -3.4, -3.1, 0.50),
    ]
    boxes += furniture
    holes = [(0.0, 0.9, 2.8, 3.44), (3.6, 4.44, -3.44, -2.6)]
    rooms = {"kitchen": [-4.5, -1.5, 0.6, 3.5], "living": [-1.5, 4.5, 0.6, 3.5],
             "corridor": [-4.5, 1.9, -0.6, 0.6], "corridor_s": [0.7, 1.9, -3.5, -0.6],
             "bedroom": [-4.5, -1.5, -3.5, -0.6], "bath": [-1.5, 0.7, -3.5, -0.6],
             "study": [1.9, 4.5, -1.3, 0.6], "bedroom2": [1.9, 4.5, -3.5, -1.3]}
    goals = {"kitchen": [-2.4, 1.3], "living": [1.0, 2.2], "study": [2.8, -0.4], "bedroom": [-2.5, -1.4],
             "bath": [-0.6, -1.8], "bedroom2": [2.6, -2.8], "corridor_end": [1.3, -2.5], "home": [0.0, 0.0]}
    return boxes, holes, rooms, goals, ["shoes", "chair"]


MATS = """  <asset>
    <texture type="2d" name="floor_wood" builtin="checker" rgb1="0.72 0.58 0.38" rgb2="0.62 0.50 0.30" width="256" height="256"/>
    <material name="floor_main" texture="floor_wood" texrepeat="14 14" reflectance="0.04"/>
    <material name="pit_mat" rgba="0.25 0.20 0.18 1"/>
    <material name="wall_warm" rgba="0.94 0.88 0.80 1" reflectance="0.02"/>
    <material name="furn_mat" rgba="0.55 0.38 0.20 1"/>
    <material name="low_mat" rgba="0.92 0.10 0.10 1"/>
    <material name="mover_mat" rgba="0.20 0.45 0.90 1"/>
  </asset>
"""


def house_pollen_vslam():
    """microduck_rl's vslam_room.xml as it is (walls 2 m, pillars 0.9-1.0 m)."""
    bounds(-5.42, 5.42, -5.42, 5.42)
    boxes = [("wall_n", -5.6, 5.6, 5.42, 5.58, 2.0), ("wall_s", -5.6, 5.6, -5.58, -5.42, 2.0),
             ("wall_e", 5.42, 5.58, -5.6, 5.6, 2.0), ("wall_w", -5.58, -5.42, -5.6, 5.6, 2.0)]
    for n, x, y in [("pil_r", 2.4, 1.8), ("pil_g", -2.1, 2.6), ("pil_b", -2.8, -1.6), ("pil_y", 1.9, -2.7)]:
        boxes.append((n, x - 0.12, x + 0.12, y - 0.12, y + 0.12, 0.9))
    for n, x, y in [("pil_c", 3.4, -0.6), ("pil_m", -0.7, 3.3)]:
        boxes.append((n, x - 0.14, x + 0.14, y - 0.14, y + 0.14, 1.0, "cyl"))
    rooms = {"ne": [0, 5.5, 0, 5.5], "nw": [-5.5, 0, 0, 5.5], "sw": [-5.5, 0, -5.5, 0], "se": [0, 5.5, -5.5, 0]}
    goals = {"ne": [3.8, 3.6], "nw": [-3.9, 4.0], "sw": [-4.0, -3.8], "se": [3.9, -4.0], "home": [0.0, 0.0]}
    return boxes, [], rooms, goals, []


def house_pollen_salotto():
    """maploc's tests/sim.rs living_room(), moved by (-1.0, -0.8)."""
    dx, dy = -1.0, -0.8
    bounds(0 + dx, 4 + dx, 0 + dy, 3 + dy)
    r = lambda n, x0, y0, x1, y1, h, *z: (n, x0 + dx, x1 + dx, y0 + dy, y1 + dy, h, *z)
    t, l = 0.05, 0.04
    boxes = [r("wall_s", -t, -t, 4 + t, 0, 1.0), r("wall_n", -t, 3, 4 + t, 3 + t, 1.0),
             r("wall_w", -t, 0, 0, 3, 1.0), r("wall_e", 4, 0, 4 + t, 3, 1.0)]
    x0, y0, x1, y1 = 2.4, 1.8, 3.4, 2.6
    boxes += [r("leg_sw", x0, y0, x0 + l, y0 + l, 0.7), r("leg_se", x1 - l, y0, x1, y0 + l, 0.7),
              r("leg_nw", x0, y1 - l, x0 + l, y1, 0.7), r("leg_ne", x1 - l, y1 - l, x1, y1, 0.7),
              r("table_top", x0, y0, x1, y1, 0.7, 0.66)]
    boxes += [r("sofa", 0.0, 1.2, 0.5, 1.9, 0.45), r("cabinet", 1.6, 0.0, 2.3, 0.35, 0.5),
              r("box", 1.9, 1.3, 2.1, 1.5, 0.15)]
    rooms = {"living": [dx, 4 + dx, dy, 3 + dy]}
    goals = {"sofa": [0.8 + dx, 1.55 + dy], "table": [2.9 + dx, 1.4 + dy], "corner": [3.6 + dx, 0.5 + dy],
             "window": [1.0 + dx, 2.6 + dy], "home": [0.0, 0.0]}
    return boxes, [], rooms, goals, ["box"]


def house_nuova_l():
    """An L: the hall and living room along the south, a kitchen and two
    bedrooms stacked on the east; the north-west quarter is outside."""
    bounds(-4.5, 4.5, -3.5, 3.5)
    boxes = [("wall_s", -4.56, 4.56, -3.56, -3.44, H), ("wall_e", 4.44, 4.56, -3.5, 3.5, H),
             ("wall_n", 0.44, 4.56, 3.44, 3.56, H), ("wall_w", -4.56, -4.44, -3.5, 0.5, H),
             ("wall_nw", -4.5, 0.5, 0.44, 0.56, H), ("wall_wn", 0.44, 0.56, 0.5, 3.5, H)]
    boxes += wall_y("wHL", -1.0, -3.5, 0.5, [(-1.6, -0.8)])          # hall | living
    boxes += wall_y("wLK", 2.0, -3.5, 0.5, [(-2.9, -2.1)])           # living | kitchen
    boxes += wall_x("wK1", 0.5, 2.0, 4.5, [(2.6, 3.4)])              # kitchen | bed 1
    boxes += wall_x("wB12", 2.0, 0.5, 4.5, [(1.0, 1.8)])             # bed 1 | bed 2
    boxes += wall_y("wHK", 2.0, 0.5, 2.0, [(0.9, 1.7)])              # hall-corridor | bed 1
    boxes += [("console", -4.4, -3.9, -3.4, -2.2, 0.45), ("shoe_rack", -2.4, -1.2, 0.0, 0.4, 0.35),
              ("sofa", -0.6, 1.4, -3.4, -2.6, 0.40), ("tv_unit", -0.9, -0.2, 0.2, 0.44, 0.45),
              ("pouf", 0.2, 0.6, -1.6, -1.2, 0.30),
              ("worktop", 3.8, 4.4, -3.4, -0.6, 0.45), ("kit_table", 2.6, 3.4, -1.6, -0.9, 0.40),
              ("bed1", 3.0, 4.4, 0.6, 1.9, 0.45), ("bed2", 0.6, 1.9, 2.2, 3.4, 0.45),
              ("wardrobe", 3.9, 4.4, 2.2, 3.4, 0.50), ("toybox", 2.3, 2.6, 3.0, 3.3, 0.12)]
    rooms = {"hall": [-4.5, -1.0, -3.5, 0.5], "living": [-1.0, 2.0, -3.5, 0.5], "kitchen": [2.0, 4.5, -3.5, 0.5],
             "corridor": [0.5, 2.0, 0.5, 2.0], "bed1": [2.0, 4.5, 0.5, 2.0], "bed2": [0.5, 4.5, 2.0, 3.5]}
    goals = {"hall": [-3.0, -1.5], "living": [0.4, -0.6], "kitchen": [3.2, -2.4], "bed1": [2.6, 1.3],
             "bed2": [3.0, 2.8], "home": [0.0, 0.0]}
    return boxes, [], rooms, goals, ["toybox", "pouf"]


def wall_seg(name, a, b, doors=()):
    """A wall from a to b at any angle, minus the doors (metres along it from
    a), as boxes turned to it; the ends reach T/2 past a and b so that
    walls meeting at a corner close it."""
    import math
    L = math.hypot(b[0] - a[0], b[1] - a[1])
    ux, uy = (b[0] - a[0]) / L, (b[1] - a[1]) / L
    yaw = math.atan2(uy, ux)
    cuts, s = [], 0.0
    for d0, d1 in sorted(doors) + [(L, L)]:
        if d0 - s > 1e-6:
            cuts.append((s - (T / 2 if s == 0.0 else 0.0), d0 + (T / 2 if d0 == L else 0.0)))
        s = d1
    out = []
    for k, (s0, s1) in enumerate(cuts):
        m = (s0 + s1) / 2
        cx, cy = a[0] + ux * m, a[1] + uy * m
        out.append((f"{name}_{k}", cx - (s1 - s0) / 2, cx + (s1 - s0) / 2, cy - T / 2, cy + T / 2, H, ("rot", yaw)))
    return out


def turned(name, cx, cy, length, width, h, deg):
    import math
    return (name, cx - length / 2, cx + length / 2, cy - width / 2, cy + width / 2, h, ("rot", math.radians(deg)))


def round_(name, cx, cy, r, h):
    return (name, cx - r, cx + r, cy - r, cy + r, h, "cyl")


def house_storta():
    """Three rooms in a shell with no two walls alike: the south wall
    straight, the east one leaning in, the north-east corner cut, a bay
    window on the north-west. A kitchen north-west behind a wall that
    climbs 11 degrees, a bedroom south-west behind a partition leaning 11
    degrees off the vertical, and an open living room with a column, a
    round dining table and a sofa, an armchair and a bookcase each turned
    its own way."""
    bounds(-4.5, 4.5, -3.5, 3.5)
    shell = [(-4.2, -3.3), (3.6, -3.3), (4.3, -0.5), (4.3, 1.6), (2.6, 3.3), (-2.0, 3.3), (-3.3, 3.0), (-4.2, 2.0)]
    boxes = []
    for k in range(len(shell)):
        boxes += wall_seg(f"wO{k}", shell[k], shell[(k + 1) % len(shell)])
    boxes += wall_seg("wKit", (-4.2, 0.3), (-1.2, 0.85), [(1.2, 2.1)])      # kitchen | bedroom, rising
    boxes += wall_seg("wBed", (-2.0, -3.3), (-1.2, 0.85), [(1.0, 1.85)])    # bedroom | living, leaning
    boxes += [
        # kitchen: a counter along the north wall, a round table
        ("counter", -1.9, -0.3, 2.8, 3.2, 0.45), round_("kit_table", -3.0, 1.6, 0.4, 0.40),
        # bedroom: the bed turned 10 degrees, a wardrobe in the corner
        turned("bed", -3.3, -1.3, 1.2, 2.0, 0.45, 10.0), ("armadio", -4.1, -3.0, -3.2, -2.8, 0.50),
        # living: a column, the sofa at 25 degrees, an armchair at -40, a
        # pouf, a round dining table, the bookcase along the cut corner
        round_("column", 0.8, 0.6, 0.15, 0.50), turned("sofa", 1.0, -2.2, 1.8, 0.8, 0.40, 25.0),
        turned("armchair", 3.1, -1.6, 0.7, 0.7, 0.40, -40.0), round_("pouf", 2.0, -1.0, 0.22, 0.30),
        round_("dining", 1.8, 1.9, 0.45, 0.40), turned("bookcase", 3.24, 2.24, 1.2, 0.35, 0.50, -45.0),
        round_("plant", 3.95, 0.9, 0.2, 0.35),
    ]
    rooms = {"kitchen": [-4.2, -1.2, 0.6, 3.3], "bedroom": [-4.2, -1.4, -3.3, 0.5], "living": [-1.2, 4.3, -3.3, 3.3]}
    goals = {"kitchen": [-2.2, 2.1], "bedroom": [-2.05, -1.2], "living": [0.5, -0.6], "east": [3.4, 0.2],
             "dining": [2.6, 1.4], "home": [0.0, 0.0]}
    return boxes, [], rooms, goals, ["pouf"]


def house_nuova_open():
    """An open plan, 7 x 5 m of it, and a 0.8 m hallway north to two bedrooms."""
    bounds(-4.0, 4.0, -3.0, 4.5)
    boxes = outer()
    boxes += wall_x("wOpen", 2.0, X0, X1, [(-0.4, 0.4)])              # open plan | hallway
    boxes += wall_x("wHall", 2.8, X0, X1, [(-2.4, -1.6), (1.6, 2.4)]) # hallway | bedrooms
    boxes += wall_y("wBB", 0.0, 2.8, Y1, [])
    boxes += [("island", 1.2, 2.6, -0.6, 0.2, 0.45), ("counter", 2.4, 3.9, -2.9, -2.3, 0.45),
              ("fridge", 3.3, 3.9, 1.2, 1.9, 0.50), ("sofa", -2.6, -0.8, -0.4, 0.4, 0.40),
              ("coffee_table", -2.2, -1.2, -1.5, -0.9, 0.30), ("bookcase", -3.9, -3.5, -2.5, 0.5, 0.50),
              ("plant", -0.3, 0.1, -2.6, -2.2, 0.35), ("dining", 0.4, 1.6, 1.0, 1.6, 0.40),
              ("bed_w", -3.9, -2.3, 3.0, 4.4, 0.45), ("desk_w", -1.0, -0.1, 3.9, 4.4, 0.45),
              ("bed_e", 2.3, 3.9, 3.0, 4.4, 0.45), ("basket", 0.3, 0.6, 2.95, 3.25, 0.15)]
    rooms = {"open": [-4.0, 4.0, -3.0, 2.0], "hallway": [-4.0, 4.0, 2.0, 2.8],
             "bed_w": [-4.0, 0.0, 2.8, 4.5], "bed_e": [0.0, 4.0, 2.8, 4.5]}
    goals = {"kitchen": [2.0, -1.5], "sofa": [-1.7, -2.3], "dining": [1.0, 0.6], "hallway": [-3.0, 2.4],
             "bed_w": [-1.4, 3.4], "bed_e": [1.2, 3.8], "home": [0.0, 0.0]}
    return boxes, [], rooms, goals, ["basket"]


def write(name, house):
    boxes, holes, rooms, goals, low = house[:5]
    unmapped = house[5] if len(house) > 5 else []
    movers = house[6] if len(house) > 6 else []
    g = []
    for k, (x0, x1, y0, y1) in enumerate(floor_tiles(holes)):
        g.append(f'    <geom name="floor_{k}" type="box" size="{(x1-x0)/2:.3f} {(y1-y0)/2:.3f} 0.005" '
                 f'pos="{(x0+x1)/2:.3f} {(y0+y1)/2:.3f} -0.005" material="floor_main" contype="1" conaffinity="1"/>')
    for k, (x0, x1, y0, y1) in enumerate(holes):
        g.append(f'    <geom name="pit_{k}" type="box" size="{(x1-x0)/2:.3f} {(y1-y0)/2:.3f} 0.005" '
                 f'pos="{(x0+x1)/2:.3f} {(y0+y1)/2:.3f} -0.305" material="pit_mat" contype="1" conaffinity="1"/>')
    for (n, x0, x1, y0, y1, h, *extra) in boxes:
        mat = "wall_warm" if n.startswith("w") else ("low_mat" if n in low else "furn_mat")
        if extra == ["cyl"]:
            g.append(f'    <geom name="{n}" type="cylinder" size="{(x1-x0)/2:.3f} {h/2:.3f}" '
                     f'pos="{(x0+x1)/2:.3f} {(y0+y1)/2:.3f} {h/2:.3f}" material="{mat}" contype="1" conaffinity="1"/>')
            continue
        if extra and isinstance(extra[0], tuple) and extra[0][0] == "rot":
            g.append(f'    <geom name="{n}" type="box" size="{(x1-x0)/2:.3f} {(y1-y0)/2:.3f} {h/2:.3f}" '
                     f'pos="{(x0+x1)/2:.3f} {(y0+y1)/2:.3f} {h/2:.3f}" euler="0 0 {extra[0][1]:.5f}" material="{mat}" contype="1" conaffinity="1"/>')
            continue
        z0 = extra[0] if extra else 0.0
        g.append(f'    <geom name="{n}" type="box" size="{(x1-x0)/2:.3f} {(y1-y0)/2:.3f} {(h-z0)/2:.3f}" '
                 f'pos="{(x0+x1)/2:.3f} {(y0+y1)/2:.3f} {(h+z0)/2:.3f}" material="{mat}" contype="1" conaffinity="1"/>')
    # What the scoring knows: everything standing on the floor (a cylinder as its square).
    # A turned box: its four corners, for the truth's walls and the polygons.
    import math
    def corners(b):
        n, x0, x1, y0, y1, h, (_, yaw) = b
        cx, cy, hx, hy = (x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) / 2, (y1 - y0) / 2
        c, s_ = math.cos(yaw), math.sin(yaw)
        return [(cx + c * px - s_ * py, cy + s_ * px + c * py) for px, py in ((-hx, -hy), (hx, -hy), (hx, hy), (-hx, hy))]
    polys = [(b[0], corners(b), b[5]) for b in boxes if len(b) > 6 and isinstance(b[6], tuple)]
    boxes = [b[:6] for b in boxes if len(b) == 6 or b[6] == "cyl"]
    for u in unmapped:
        if u[1] == "box":
            n, _, x0, x1, y0, y1, h = u
            g.append(f'    <geom name="{n}" type="box" size="{(x1-x0)/2:.3f} {(y1-y0)/2:.3f} {h/2:.3f}" '
                     f'pos="{(x0+x1)/2:.3f} {(y0+y1)/2:.3f} {h/2:.3f}" material="low_mat" contype="1" conaffinity="1"/>')
        else:
            n, _, x, y, r, h = u
            g.append(f'    <geom name="{n}" type="cylinder" size="{r:.3f} {h/2:.3f}" '
                     f'pos="{x:.3f} {y:.3f} {h/2:.3f}" material="low_mat" contype="1" conaffinity="1"/>')
    for m in movers:
        x, y = m["at"] if "at" in m else m["path"][0]
        g.append(f'    <body name="mv_{m["name"]}" mocap="true" pos="{x:.3f} {y:.3f} 0">'
                 f'<geom name="mv_{m["name"]}" type="cylinder" size="{m["r"]:.3f} {m["h"]/2:.3f}" '
                 f'pos="0 0 {m["h"]/2:.3f}" material="mover_mat" contype="1" conaffinity="1"/></body>')
    (ROBOT / f"{name}.xml").write_text(
        f'<!-- {name}: generated by quack-nav scripts/twin/houses/gen.py. -->\n<mujoco model="{name}">\n'
        + MATS + "  <worldbody>\n" + "\n".join(g) + "\n  </worldbody>\n</mujoco>\n")
    scene = (ROBOT / "scene_apartment.xml").read_text().replace('file="apartment.xml"', f'file="{name}.xml"')
    (ROBOT / f"scene_{name}.xml").write_text(scene)
    segs = []
    for (n, x0, x1, y0, y1, h) in boxes:
        if h <= 0.02:
            continue
        a, b, c, d = x0 * 100, x1 * 100, y0 * 100, y1 * 100
        segs += [f"    [{a:.1f}, {c:.1f}, {b:.1f}, {c:.1f}],  # {n} S", f"    [{b:.1f}, {c:.1f}, {b:.1f}, {d:.1f}],  # {n} E",
                 f"    [{b:.1f}, {d:.1f}, {a:.1f}, {d:.1f}],  # {n} N", f"    [{a:.1f}, {d:.1f}, {a:.1f}, {c:.1f}],  # {n} W"]
    for (n, cs, h) in polys:
        for k in range(4):
            (xa, ya), (xb, yb) = cs[k], cs[(k + 1) % 4]
            segs.append(f"    [{xa*100:.1f}, {ya*100:.1f}, {xb*100:.1f}, {yb*100:.1f}],  # {n} {k}")
    (OUT / f"{name}.toml").write_text(
        f"# Ground truth for {name}, cm and degrees, room frame == MuJoCo world frame.\n"
        "walls = [\n" + "\n".join(segs) + "\n]\n\nstart = [0.0, 0.0, 0.0]\nkidnap = [200.0, -200.0, 180.0]\n")
    keys = ["kitchen", "bath", "corridor_n", "corridor_s", "west", "east"]
    # The paper twin's six room names for the five-room houses, as before;
    # a bigger house keeps its own.
    names = keys if len(rooms) <= len(keys) else list(rooms)
    world = {"source": f"{name}, generated", "bounds": [X0 - 0.3, X1 + 0.3, Y0 - 0.3, Y1 + 0.3], "start": [0.0, 0.0, 0.0],
             "holes": [list(h) for h in holes], "rooms": {k: v for k, v in zip(names, rooms.values())},
             "boxes": [[n, x0, x1, y0, y1] for (n, x0, x1, y0, y1, h) in boxes if h > 0.03], "low": low,
             "polys": [[n, [list(c) for c in cs]] for (n, cs, h) in polys if h > 0.03]}
    (OUT / f"{name}.world.json").write_text(json.dumps(world, indent=1))
    (OUT / f"{name}.truth.json").write_text(json.dumps({"holes": holes, "rooms": rooms, "goals": goals,
                                                        "boxes": [[n, x0, x1, y0, y1, h] for (n, x0, x1, y0, y1, h) in boxes],
                                                        "polys": [[n, [list(c) for c in cs], h] for (n, cs, h) in polys],
                                                        "unmapped": [list(u) for u in unmapped], "movers": movers}, indent=1))
    print(name, len(boxes), "boxes,", len(holes), "holes")


OUT.mkdir(parents=True, exist_ok=True)
HOUSES = {"casa_libera": house_libera, "casa_arredata": house_arredata, "casa_grande": house_grande, "casa_ingombra": house_ingombra,
          "casa_viva": house_viva, "casa_porta": house_porta, "casa_gente": house_gente,
          "pollen_vslam": house_pollen_vslam, "pollen_salotto": house_pollen_salotto,
          "casa_nuova_l": house_nuova_l, "casa_nuova_open": house_nuova_open, "casa_storta": house_storta}
for name in sys.argv[3:] or ["casa_libera", "casa_arredata"]:
    write(name, HOUSES[name]())
