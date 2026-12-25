#!/usr/bin/env python3
"""Craft the XNet recipes the package carries, in a real crafting table.

Called by `tools/e2e.sh` with the open game's control socket. The harness's
crafting table exposes the 3x3 grid as slots 100-108 (row-major) and the result
as 200 (`ctl screen`). For each recipe this:

1. resets the table and clears the inventory;
2. gives exactly the pattern's ingredients;
3. places them with right-clicks (one item per slot);
4. asserts the result's **id and count**;
5. shift-clicks the result into the inventory and asserts it arrived;
6. asserts the grid is empty and the distinctive ingredients were consumed.

The controller's recipe needs `rftoolsbase:machine_frame`, which the parent
package ships (upstream declares it a mandatory dependency too): `tools/e2e.sh`
loads the parent's content half as a second `--dev-mod`, so here the controller
crafts x1 `xnet:controller` with every ingredient consumed to zero, parsed
exact. The differentials are the same pattern with a stone centre and with a
stick centre, which must craft nothing. With `SELFTEST=controller` the
controller leg is inverted: it demands that nothing crafts, so the observed
`xnet:controller x1` result makes it FAIL naming that result, proving the
assertion can fail.

    python3 tools/craft_check.py SOCK CTL X Y Z
"""
import json
import os
import subprocess
import sys

RESULT = 200
SELFTEST = os.environ.get("SELFTEST", "0")
# 1 when tools/e2e.sh loaded the parent rftoolsbase content as a second
# --dev-mod. The hosted single-repo workspace has no sibling ports, so the
# controller recipe leg (which needs rftoolsbase:machine_frame) runs only when
# the parent is there; every other recipe is self-contained.
PARENT_OK = os.environ.get("PARENT_OK", "1") == "1"


def main() -> int:
    sock, ctl, x, y, z = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4], sys.argv[5]

    def run(*args):
        out = subprocess.run([ctl, "--socket", sock, *args], text=True, capture_output=True)
        try:
            return json.loads(out.stdout)
        except json.JSONDecodeError:
            raise SystemExit(f"ctl {' '.join(args)}: {out.stdout}{out.stderr}")

    def wait(ticks=4):
        run("wait", str(ticks))

    def slots():
        screen = run("screen")
        if "slots" not in screen:
            raise SystemExit(f"no menu is open: {screen}")
        return screen["slots"]

    def find(item):
        for slot in slots():
            if slot.get("item") == item:
                return slot["slot"]
        raise SystemExit(f"missing ingredient {item} in the inventory")

    def result():
        stack = [s for s in slots() if s["slot"] == RESULT]
        if not stack or not stack[0].get("item"):
            return None
        return stack[0]

    def grid_is_empty():
        return all(not s.get("item") for s in slots() if 100 <= s["slot"] <= 108)

    def count(item):
        return run("inventory").get("counts", {}).get(item, 0)

    def place(item, targets):
        # One pickup per target: a max-stack-1 ingredient cannot fill two slots
        # from one held stack, while a stack of four can.
        for target in targets:
            slot = find(item)
            run("click-slot", str(slot))
            wait(1)
            run("click-slot", str(target), "right")
            wait(1)
            run("click-slot", str(slot))
            wait(1)

    def setup(ingredients):
        try:
            run("close")
        except SystemExit:
            pass
        wait(4)
        # Replace the table so its block entity, and therefore the grid, is fresh.
        run("setblock", x, y, z, "minecraft:air")
        run("setblock", x, y, z, "minecraft:crafting_table")
        wait(2)
        run("command", f"tp @s {float(x) - 0.5} {y} {float(z) + 0.5}")
        wait(3)
        run("command", "clear @s")
        for item, n in ingredients:
            run("give", item, str(n))
        wait(3)
        # The table's menu can take a few ticks to open on a loaded hosted
        # runner (measured: one run read `screen: playing` right after the
        # interact and the whole P phase failed). Re-try the interact until
        # the menu answers instead of reading once.
        screen = {}
        for _ in range(20):
            run("interact", x, y, z)
            for _ in range(5):
                wait(2)
                screen = run("screen")
                if "slots" in screen:
                    return
        raise SystemExit(f"no menu is open after 20 interacts: {screen}")

    failures = []

    def check(label, ingredients, placements, want_item, want_count, consumed):
        # The parent's machine_frame is a second-package ingredient: without
        # the parent content loaded (PARENT_OK, see tools/e2e.sh) the recipe
        # cannot even be set up, so the leg is skipped and says so instead of
        # failing on a give of an unknown item.
        if not PARENT_OK and any(item == "rftoolsbase:machine_frame" for item, _ in ingredients):
            print(f"  {label}: skipped (no parent rftoolsbase content in this game)")
            return
        setup(ingredients)
        for item, targets in placements:
            place(item, targets)
        got = result()
        print(f"  {label} -> {json.dumps(got)}")
        if not got or got.get("item") != want_item or got.get("count") != want_count:
            grid = [s for s in slots() if 100 <= s["slot"] <= 108]
            print(f"    grid: {json.dumps(grid)}")
            failures.append(f"{label}: expected {want_count} {want_item}, got {got}")
            return
        run("click-slot", str(RESULT), "shift")
        wait(4)
        made = count(want_item)
        if made < want_count:
            failures.append(f"{label}: the crafted stack reached the inventory as {made}")
        if not grid_is_empty():
            failures.append(f"{label}: the grid still holds ingredients after the craft")
        for item in consumed:
            left = count(item)
            if left != 0:
                failures.append(f"{label}: {item} was not consumed ({left} left)")
        run("command", "clear @s")
        wait(2)

    def empty_control(label, ingredients, placements):
        setup(ingredients)
        for item, targets in placements:
            place(item, targets)
        got = result()
        print(f"  {label} -> {json.dumps(got)}")
        if got is not None:
            failures.append(f"{label}: the control crafted {got['item']} x{got['count']}")

    # netcable_blue: s 1 s / r g r / s r s -> 16
    check(
        "16 cables: 4 string + blue dye + gold nugget + 3 redstone",
        [
            ("minecraft:string", 4),
            ("minecraft:blue_dye", 1),
            ("minecraft:gold_nugget", 1),
            ("minecraft:redstone", 3),
        ],
        [
            ("minecraft:string", [100, 102, 106, 108]),
            ("minecraft:blue_dye", [101]),
            ("minecraft:gold_nugget", [104]),
            ("minecraft:redstone", [103, 105, 107]),
        ],
        "xnet:netcable_blue",
        16,
        ["minecraft:string", "minecraft:gold_nugget"],
    )

    # connector_blue: 1 C 1 / r g r / 1 r 1 -> 1
    check(
        "connector: 4 blue dye + chest + gold ingot + 3 redstone",
        [
            ("minecraft:blue_dye", 4),
            ("minecraft:chest", 1),
            ("minecraft:gold_ingot", 1),
            ("minecraft:redstone", 3),
        ],
        [
            ("minecraft:blue_dye", [100, 102, 106, 108]),
            ("minecraft:chest", [101]),
            ("minecraft:gold_ingot", [104]),
            ("minecraft:redstone", [103, 105, 107]),
        ],
        "xnet:connector_blue",
        1,
        ["minecraft:chest", "minecraft:gold_ingot"],
    )

    # The chest slot names the `c:chests` tag, so its other members match too and
    # a block outside it does not: that is the tag, not one hard-coded item.
    check(
        "connector with a trapped chest (the same c:chests tag)",
        [
            ("minecraft:blue_dye", 4),
            ("minecraft:trapped_chest", 1),
            ("minecraft:gold_ingot", 1),
            ("minecraft:redstone", 3),
        ],
        [
            ("minecraft:blue_dye", [100, 102, 106, 108]),
            ("minecraft:trapped_chest", [101]),
            ("minecraft:gold_ingot", [104]),
            ("minecraft:redstone", [103, 105, 107]),
        ],
        "xnet:connector_blue",
        1,
        ["minecraft:trapped_chest"],
    )
    empty_control(
        "connector with stone instead of a chest -> nothing",
        [
            ("minecraft:blue_dye", 4),
            ("minecraft:stone", 1),
            ("minecraft:gold_ingot", 1),
            ("minecraft:redstone", 3),
        ],
        [
            ("minecraft:blue_dye", [100, 102, 106, 108]),
            ("minecraft:stone", [101]),
            ("minecraft:gold_ingot", [104]),
            ("minecraft:redstone", [103, 105, 107]),
        ],
    )
    # `c:dyes/blue` is the blue dye, not any dye; purple dye crafts no cable
    # (the red-, yellow- and green-dye patterns craft their own cables, and
    # black dye crafts routing, so none of those is a control any more).
    empty_control(
        "cable with purple dye -> nothing",
        [
            ("minecraft:string", 4),
            ("minecraft:purple_dye", 1),
            ("minecraft:gold_nugget", 1),
            ("minecraft:redstone", 3),
        ],
        [
            ("minecraft:string", [100, 102, 106, 108]),
            ("minecraft:purple_dye", [101]),
            ("minecraft:gold_nugget", [104]),
            ("minecraft:redstone", [103, 105, 107]),
        ],
    )

    # The red pair mirrors blue with the red dye (`c:dyes/red`).
    check(
        "16 red cables: 4 string + red dye + gold nugget + 3 redstone",
        [
            ("minecraft:string", 4),
            ("minecraft:red_dye", 1),
            ("minecraft:gold_nugget", 1),
            ("minecraft:redstone", 3),
        ],
        [
            ("minecraft:string", [100, 102, 106, 108]),
            ("minecraft:red_dye", [101]),
            ("minecraft:gold_nugget", [104]),
            ("minecraft:redstone", [103, 105, 107]),
        ],
        "xnet:netcable_red",
        16,
        ["minecraft:string", "minecraft:red_dye", "minecraft:gold_nugget", "minecraft:redstone"],
    )
    check(
        "red connector: 4 red dye + chest + gold ingot + 3 redstone",
        [
            ("minecraft:red_dye", 4),
            ("minecraft:chest", 1),
            ("minecraft:gold_ingot", 1),
            ("minecraft:redstone", 3),
        ],
        [
            ("minecraft:red_dye", [100, 102, 106, 108]),
            ("minecraft:chest", [101]),
            ("minecraft:gold_ingot", [104]),
            ("minecraft:redstone", [103, 105, 107]),
        ],
        "xnet:connector_red",
        1,
        ["minecraft:red_dye", "minecraft:chest", "minecraft:gold_ingot", "minecraft:redstone"],
    )

    # The yellow and green pairs mirror blue/red with their dye tags.
    for colour, dye in [("yellow", "minecraft:yellow_dye"), ("green", "minecraft:green_dye")]:
        check(
            f"16 {colour} cables: 4 string + {colour} dye + gold nugget + 3 redstone",
            [
                ("minecraft:string", 4),
                (dye, 1),
                ("minecraft:gold_nugget", 1),
                ("minecraft:redstone", 3),
            ],
            [
                ("minecraft:string", [100, 102, 106, 108]),
                (dye, [101]),
                ("minecraft:gold_nugget", [104]),
                ("minecraft:redstone", [103, 105, 107]),
            ],
            f"xnet:netcable_{colour}",
            16,
            ["minecraft:string", dye, "minecraft:gold_nugget", "minecraft:redstone"],
        )
        check(
            f"{colour} connector: 4 {colour} dye + chest + gold ingot + 3 redstone",
            [
                (dye, 4),
                ("minecraft:chest", 1),
                ("minecraft:gold_ingot", 1),
                ("minecraft:redstone", 3),
            ],
            [
                (dye, [100, 102, 106, 108]),
                ("minecraft:chest", [101]),
                ("minecraft:gold_ingot", [104]),
                ("minecraft:redstone", [103, 105, 107]),
            ],
            f"xnet:connector_{colour}",
            1,
            [dye, "minecraft:chest", "minecraft:gold_ingot", "minecraft:redstone"],
        )

    # Routing: black dye crafts 32 cables; the routing connector upgrades
    # any connector (`#xnet:connectors`) between gold nuggets and redstone.
    check(
        "32 routing cables: 4 string + black dye + gold nugget + 3 redstone",
        [
            ("minecraft:string", 4),
            ("minecraft:black_dye", 1),
            ("minecraft:gold_nugget", 1),
            ("minecraft:redstone", 3),
        ],
        [
            ("minecraft:string", [100, 102, 106, 108]),
            ("minecraft:black_dye", [101]),
            ("minecraft:gold_nugget", [104]),
            ("minecraft:redstone", [103, 105, 107]),
        ],
        "xnet:netcable_routing",
        32,
        ["minecraft:string", "minecraft:black_dye", "minecraft:gold_nugget", "minecraft:redstone"],
    )
    check(
        "routing connector: 6 redstone + 2 gold nuggets + a blue connector",
        [
            ("minecraft:redstone", 6),
            ("minecraft:gold_nugget", 2),
            ("xnet:connector_blue", 1),
        ],
        [
            ("minecraft:redstone", [100, 101, 102, 106, 107, 108]),
            ("minecraft:gold_nugget", [103, 105]),
            ("xnet:connector_blue", [104]),
        ],
        "xnet:connector_routing",
        1,
        ["minecraft:redstone", "minecraft:gold_nugget", "xnet:connector_blue"],
    )

    # router: ICI/rFr/ioi — powered rails, comparator, frame, redstone,
    # iron ingots and an ender pearl (the jar's router recipe).
    check(
        "router: 2 powered rails + comparator + frame + 2 redstone + 2 iron + ender pearl",
        [
            ("minecraft:powered_rail", 2),
            ("minecraft:comparator", 1),
            ("rftoolsbase:machine_frame", 1),
            ("minecraft:redstone", 2),
            ("minecraft:iron_ingot", 2),
            ("minecraft:ender_pearl", 1),
        ],
        [
            ("minecraft:powered_rail", [100, 102]),
            ("minecraft:comparator", [101]),
            ("minecraft:redstone", [103, 105]),
            ("rftoolsbase:machine_frame", [104]),
            ("minecraft:iron_ingot", [106, 108]),
            ("minecraft:ender_pearl", [107]),
        ],
        "xnet:router",
        1,
        [
            "minecraft:powered_rail",
            "minecraft:comparator",
            "rftoolsbase:machine_frame",
            "minecraft:redstone",
            "minecraft:iron_ingot",
            "minecraft:ender_pearl",
        ],
    )

    # wireless family: wireless_router oCo/rFr/oro; antenna IiI/IiI/" i "
    # (iron bars + iron ingots); antenna_base " i "/" i "/"iIi" (iron ingots
    # + iron block); antenna_dish III/IoI/" i " (trapdoors + pearl + iron).
    check(
        "wireless router: 4 ender pearls + comparator + frame + 3 redstone",
        [
            ("minecraft:ender_pearl", 4),
            ("minecraft:comparator", 1),
            ("rftoolsbase:machine_frame", 1),
            ("minecraft:redstone", 3),
        ],
        [
            ("minecraft:ender_pearl", [100, 102, 106, 108]),
            ("minecraft:comparator", [101]),
            ("minecraft:redstone", [103, 105, 107]),
            ("rftoolsbase:machine_frame", [104]),
        ],
        "xnet:wireless_router",
        1,
        ["minecraft:ender_pearl", "minecraft:comparator", "rftoolsbase:machine_frame", "minecraft:redstone"],
    )
    check(
        "antenna: 4 iron bars + 3 iron ingots",
        [
            ("minecraft:iron_bars", 4),
            ("minecraft:iron_ingot", 3),
        ],
        [
            ("minecraft:iron_bars", [100, 102, 103, 105]),
            ("minecraft:iron_ingot", [101, 104, 107]),
        ],
        "xnet:antenna",
        1,
        ["minecraft:iron_bars", "minecraft:iron_ingot"],
    )
    check(
        "antenna base: 4 iron ingots + iron block",
        [
            ("minecraft:iron_ingot", 4),
            ("minecraft:iron_block", 1),
        ],
        [
            ("minecraft:iron_ingot", [101, 104, 106, 108]),
            ("minecraft:iron_block", [107]),
        ],
        "xnet:antenna_base",
        1,
        ["minecraft:iron_ingot", "minecraft:iron_block"],
    )
    check(
        "antenna dish: 5 iron trapdoors + ender pearl + iron ingot",
        [
            ("minecraft:iron_trapdoor", 5),
            ("minecraft:ender_pearl", 1),
            ("minecraft:iron_ingot", 1),
        ],
        [
            ("minecraft:iron_trapdoor", [100, 101, 102, 103, 105]),
            ("minecraft:ender_pearl", [104]),
            ("minecraft:iron_ingot", [107]),
        ],
        "xnet:antenna_dish",
        1,
        ["minecraft:iron_trapdoor", "minecraft:ender_pearl", "minecraft:iron_ingot"],
    )

    # facade: pwp/wGw/pwp x16 (paper, wool, glass); proxy: rrr/rFr/rrr;
    # proxy upd: shapeless proxy + redstone torch.
    check(
        "16 facades: 4 paper + 4 white wool + glass",
        [
            ("minecraft:paper", 4),
            ("minecraft:white_wool", 4),
            ("minecraft:glass", 1),
        ],
        [
            ("minecraft:paper", [100, 102, 106, 108]),
            ("minecraft:white_wool", [101, 103, 105, 107]),
            ("minecraft:glass", [104]),
        ],
        "xnet:facade",
        16,
        ["minecraft:paper", "minecraft:white_wool", "minecraft:glass"],
    )
    check(
        "redstone proxy: 8 redstone + frame",
        [
            ("minecraft:redstone", 8),
            ("rftoolsbase:machine_frame", 1),
        ],
        [
            ("minecraft:redstone", [100, 101, 102, 103, 105, 106, 107, 108]),
            ("rftoolsbase:machine_frame", [104]),
        ],
        "xnet:redstone_proxy",
        1,
        ["minecraft:redstone", "rftoolsbase:machine_frame"],
    )
    check(
        "redstone proxy upd: proxy + redstone torch (shapeless)",
        [
            ("xnet:redstone_proxy", 1),
            ("minecraft:redstone_torch", 1),
        ],
        [
            ("xnet:redstone_proxy", [100]),
            ("minecraft:redstone_torch", [101]),
        ],
        "xnet:redstone_proxy_upd",
        1,
        ["xnet:redstone_proxy", "minecraft:redstone_torch"],
    )

    # advanced_connector_blue: C o / d r (a normal connector upgraded with a
    # diamond and an ender pearl). The differential swaps the connector for
    # stone and must craft nothing.
    check(
        "advanced connector: connector + ender pearl + diamond + redstone",
        [
            ("xnet:connector_blue", 1),
            ("minecraft:ender_pearl", 1),
            ("minecraft:diamond", 1),
            ("minecraft:redstone", 1),
        ],
        [
            ("xnet:connector_blue", [100]),
            ("minecraft:ender_pearl", [101]),
            ("minecraft:diamond", [103]),
            ("minecraft:redstone", [104]),
        ],
        "xnet:advanced_connector_blue",
        1,
        ["xnet:connector_blue", "minecraft:ender_pearl", "minecraft:diamond", "minecraft:redstone"],
    )
    # The advanced colours upgrade their own normal connector the same way.
    for colour in ["red", "yellow", "green", "routing"]:
        check(
            f"advanced {colour} connector: {colour} connector + ender pearl + diamond + redstone",
            [
                (f"xnet:connector_{colour}", 1),
                ("minecraft:ender_pearl", 1),
                ("minecraft:diamond", 1),
                ("minecraft:redstone", 1),
            ],
            [
                (f"xnet:connector_{colour}", [100]),
                ("minecraft:ender_pearl", [101]),
                ("minecraft:diamond", [103]),
                ("minecraft:redstone", [104]),
            ],
            f"xnet:advanced_connector_{colour}",
            1,
            [f"xnet:connector_{colour}", "minecraft:ender_pearl", "minecraft:diamond", "minecraft:redstone"],
        )
    empty_control(
        "advanced connector with stone instead of a connector -> nothing",
        [
            ("minecraft:stone", 1),
            ("minecraft:ender_pearl", 1),
            ("minecraft:diamond", 1),
            ("minecraft:redstone", 1),
        ],
        [
            ("minecraft:stone", [100]),
            ("minecraft:ender_pearl", [101]),
            ("minecraft:diamond", [103]),
            ("minecraft:redstone", [104]),
        ],
    )

    # The controller recipe (ICI/rFr/igi) centres on rftoolsbase:machine_frame,
    # which the parent package carries and `tools/e2e.sh` loads as a second
    # --dev-mod: in this two-package game it crafts x1 with every ingredient
    # consumed to zero, parsed exact.
    controller_ingredients = [
        ("minecraft:repeater", 2),
        ("minecraft:comparator", 1),
        ("minecraft:redstone", 2),
        ("minecraft:iron_ingot", 2),
        ("minecraft:gold_ingot", 1),
    ]
    controller_placements = [
        ("minecraft:repeater", [100, 102]),
        ("minecraft:comparator", [101]),
        ("minecraft:redstone", [103, 105]),
        ("minecraft:iron_ingot", [106, 108]),
        ("minecraft:gold_ingot", [107]),
    ]
    if PARENT_OK:
        if SELFTEST == "controller":
            # Inverted: demand that nothing crafts, so the real result fails the
            # check by name. SELFTEST's own pass (nothing crafted) appends nothing.
            setup(controller_ingredients + [("rftoolsbase:machine_frame", 1)])
            for item, targets in controller_placements + [("rftoolsbase:machine_frame", [104])]:
                place(item, targets)
            got = result()
            print(f"  SELFTEST=controller -> {json.dumps(got)}")
            if got is not None:
                failures.append(
                    f"SELFTEST: the controller crafted {got.get('item')} x{got.get('count')} "
                    "where the inverted check demanded nothing, so the check is alive"
                )
            run("command", "clear @s")
            wait(2)
        else:
            check(
                "controller: 2 repeaters + comparator + 2 redstone + rftoolsbase:machine_frame "
                "+ 2 iron ingots + gold ingot",
                controller_ingredients + [("rftoolsbase:machine_frame", 1)],
                controller_placements + [("rftoolsbase:machine_frame", [104])],
                "xnet:controller",
                1,
                [
                    "minecraft:repeater",
                    "minecraft:comparator",
                    "minecraft:redstone",
                    "rftoolsbase:machine_frame",
                    "minecraft:iron_ingot",
                    "minecraft:gold_ingot",
                ],
            )

        # Differentials: a stone (or a stick) where the frame belongs crafts nothing.
        for centre in ("minecraft:stone", "minecraft:stick"):
            empty_control(
                f"controller with {centre} instead of rftoolsbase:machine_frame -> nothing",
                controller_ingredients + [(centre, 1)],
                controller_placements + [(centre, [104])],
            )
    else:
        print(
            "  controller recipe skipped: no rftoolsbase content in this game "
            "(the parent package is not provisioned)"
        )

    if failures:
        for failure in failures:
            print(f"FAIL: {failure}", file=sys.stderr)
        return 1
    if PARENT_OK:
        print("  every carried recipe crafts as declared, the controller included (two-package game)")
    else:
        print("  every self-contained carried recipe crafts as declared (the ones needing the parent package were skipped)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
