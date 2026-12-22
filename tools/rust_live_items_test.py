from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))

import rust_live_items as live


def tooltip(*lines):
    body = "<br>".join(lines)
    return {"name": "Test Item", "tooltip": f"<table><tr><td>{body}</td></tr></table>"}


def row(stats, **extra):
    return {
        "id": 1,
        "name": "Test Item",
        "type": "ItemTypeFinger",
        "scaling_options": {"0": {"stats": {str(k): v for k, v in stats.items()}, "ilvl": 60}},
        **extra,
    }


class ReadTooltipTest(unittest.TestCase):
    def test_tigerbane_preserves_the_beast_bonus_beside_flat_attack_power(self):
        stated = live.read_tooltip(tooltip("Equip: +10 Attack Power.", "Equip: +9 Attack Power against Beasts."))
        self.assertEqual(stated["stats"][17], 10)
        self.assertEqual(live.bonus_row(1465, "Tigerbane", stated)["melee_attack_power_versus"], {"MobTypeBeast": 9})

    def test_winter_hats_lose_their_cloth_armor_only_on_the_cosmetic_tooltip(self):
        cosmetic = live.read_tooltip(tooltip("Item Level 1", "Head"))
        cloth = live.read_tooltip(tooltip("Item Level 1", "Head", "Cloth", "2 Armor"))
        for item_id in (21524, 21525):
            hat = row({30: 2, 31: 0}, id=item_id, type="ItemTypeHead", armor_type="ArmorTypeCloth")
            hat["scaling_options"]["0"]["ilvl"] = 1
            current, _ = live.refreshed_row(hat, cosmetic)
            self.assertIsNotNone(current)
            self.assertEqual(current["type"], "ItemTypeHead")
            self.assertNotIn("armor_type", current)
            self.assertNotIn("stats", current["scaling_options"]["0"])
            self.assertEqual(hat["armor_type"], "ArmorTypeCloth")
            self.assertFalse(live.changes(hat, cloth))
            self.assertFalse(live.changes(dict(hat, id=1), cosmetic))

    def test_premier_crit_requires_the_id_level_and_line(self):
        piece = row({21: 14}, id=272500)
        line = "Equip: Improves your chance to get a critical strike by 1.1%."
        current = live.read_tooltip(tooltip("Item Level 70", line))
        self.assertEqual(live.changes(piece, current)["stats"][21], 15)
        for other, stated in [
            (row({21: 14}, id=1), current),
            (piece, live.read_tooltip(tooltip("Item Level 65", line))),
            (piece, live.read_tooltip(tooltip("Item Level 70", line.replace("1.1%", "1.0%")))),
        ]:
            self.assertNotIn(21, live.changes(other, stated).get("stats", {}))

    def test_reads_base_stats_resistances_and_equip_lines(self):
        stated = live.read_tooltip(
            tooltip(
                "Item Level 61",
                "+10 Agility",
                "+7 to All Resistances",
                "+5 Ranged Attack Power",
                "+3 Holy Resistance",
                "Equip: +12 Attack Power.",
                "Equip: Improves your chance to hit by 1.0%.",
                "(2) Set : +4 All Resistances.",
            )
        )
        self.assertEqual(stated["ilvl"], 61)
        self.assertEqual(
            stated["stats"],
            {1: 10, 35: 7, 36: 7, 37: 7, 38: 7, 39: 7, 18: 5, 17: 12, 20: 10},
        )

    def test_reads_the_use_cooldown(self):
        stated = live.read_tooltip(
            tooltip("Item Level 65", "Use: Increases Spirit by 72 for 15 sec. (6 Min Cooldown)")
        )
        self.assertEqual(stated["use_cooldowns"], [360000])
        stated = live.read_tooltip(tooltip("Item Level 65", "Use: Restores 375 mana. (30 Sec Cooldown)"))
        self.assertEqual(stated["use_cooldowns"], [30000])

    def test_no_tooltip_is_none(self):
        self.assertIsNone(live.read_tooltip({"missing": True}))
        self.assertIsNone(live.read_tooltip({"error": "Entity not found"}))

    def test_one_stat_on_two_equip_lines_is_unreadable(self):
        # Handguards of Savagery (22343) on 17 November 2026: Wowhead listed the Classic equip
        # line beside the Forever one, and summing them gave the live row 74 attack power.
        with self.assertRaises(live.client.Unreadable):
            live.read_tooltip(
                tooltip("Item Level 63", "Equip: +36 Attack Power.", "Equip: +38 Attack Power.")
            )
        with self.assertRaises(live.client.Unreadable):
            live.read_tooltip(
                tooltip("Item Level 62", "Equip: Increased Defense +7.", "Equip: Increased Defense +7.")
            )

    def test_different_stats_on_separate_equip_lines_are_read(self):
        stated = live.read_tooltip(
            tooltip("Item Level 63", "Equip: +36 Attack Power.", "Equip: Increased Defense +7.")
        )
        self.assertEqual(stated["stats"], {17: 36, 25: 7})

    def test_unknown_stat_line_is_unreadable(self):
        with self.assertRaises(live.client.Unreadable):
            live.read_tooltip(tooltip("Item Level 10", "+3 Luck"))


class ChangesTest(unittest.TestCase):
    def test_talisman_keeps_health_regeneration_and_loses_the_removed_use(self):
        reference = row({36: 20}, id=18406, item_effects=[{"buff_id": 1287808, "on_use": {"cooldown_ms": 300000}}])
        stated = live.read_tooltip(tooltip("Item Level 65", "Restores +12 health per 5 sec.", "+25 Fire Resistance"))
        updated, _ = live.refreshed_row(reference, stated)
        self.assertNotIn("item_effects", updated)
        self.assertEqual(live.bonus_row(18406, reference["name"], stated)["health_per_five"], 12)

    def test_ring_armor_replaced_with_bonus_armor(self):
        stated = live.read_tooltip(tooltip("Item Level 65", "+50 Armor"))
        updated, _ = live.refreshed_row(row({30: 60}), stated)
        self.assertEqual(updated["scaling_options"]["0"]["stats"], {"31": 50})

    def test_generic_attack_power_moves_ranged_with_it(self):
        stated = live.read_tooltip(tooltip("Item Level 58", "Equip: +12 Attack Power."))
        self.assertEqual(live.changes(row({17: 20, 18: 20}), stated), {"stats": {17: 12, 18: 12}, "ilvl": 58})

    def test_attack_power_alone_stays_alone(self):
        # Preparation gives an item's attack power to ranged too, so a row that holds attack
        # power alone keeps it alone (Devilsaur Gauntlets).
        stated = live.read_tooltip(tooltip("Item Level 58", "Equip: +28 Attack Power."))
        self.assertEqual(stated["stats"], {17: 28})
        self.assertEqual(live.changes(row({17: 28}), stated), {})

    def test_the_use_cooldown_replaces_the_rows(self):
        effect = {"buff_id": 1291103, "on_use": {"cooldown_ms": 90000, "category_id": 1141, "category_cooldown_ms": 15000}}
        reference = row({}, item_effects=[effect])
        stated = live.read_tooltip(tooltip("Item Level 60", "Use: Increases Spirit by 72 for 15 sec. (6 Min Cooldown)"))
        change = live.changes(reference, stated)
        self.assertEqual(change, {"cooldown_ms": 360000})
        out = live.live_row(reference, change)
        self.assertEqual(
            out["item_effects"][0]["on_use"],
            {"cooldown_ms": 360000, "category_id": 1141, "category_cooldown_ms": 15000},
        )
        self.assertEqual(reference["item_effects"][0]["on_use"]["cooldown_ms"], 90000)
        stated = live.read_tooltip(tooltip("Item Level 60", "Use: Increases Spirit by 72 for 15 sec. (1 Min Cooldown)"))
        self.assertEqual(live.changes(reference, stated), {"cooldown_ms": 60000})
        stated = live.read_tooltip(tooltip("Item Level 60", "Use: Increases Spirit by 72 for 15 sec. (90 Sec Cooldown)"))
        self.assertEqual(live.changes(reference, stated), {})

    def test_drops_a_named_stat_only_when_the_tooltip_never_names_it(self):
        stated = live.read_tooltip(tooltip("Item Level 60", "+5 Stamina"))
        self.assertEqual(live.changes(row({2: 5, 16: 4}), stated), {"stats": {16: None}})
        stated = live.read_tooltip(tooltip("Item Level 60", "+5 Stamina", "Equip: Spirit of the wild."))
        self.assertEqual(live.changes(row({2: 5, 16: 4}), stated), {})

    def test_a_stat_the_row_keeps_as_an_effect_is_not_added(self):
        effect = {"scaling_options": {"0": {"stats": {"17": 30}}}}
        stated = live.read_tooltip(tooltip("Item Level 60", "+5 Stamina", "Equip: +30 Attack Power."))
        self.assertEqual(live.changes(row({2: 5}, item_effects=[effect]), stated), {})

    def test_hit_within_a_rating_point_agrees(self):
        stated = live.read_tooltip(tooltip("Item Level 60", "Equip: Improves your chance to hit by 1.0%."))
        self.assertEqual(live.changes(row({20: 9}), stated), {})

    def test_a_rating_the_row_keeps_as_a_percent_pseudo_stat_is_not_added(self):
        pseudo = [0] * 42
        pseudo[15] = 1
        stated = live.read_tooltip(
            tooltip("Item Level 63", "Equip: Improves your chance to get a critical strike with spells by 1.0%.")
        )
        self.assertEqual(live.changes(row({}, pseudo_stats=pseudo), stated), {})

    def test_spell_penetration_reads_in_either_wording(self):
        # Elemental Mage Staff, 9 and 11 November 2026.
        old = live.read_tooltip(tooltip("Item Level 61", "+26 Intellect", "+8 Spell Penetration"))
        new = live.read_tooltip(
            tooltip("Item Level 61", "+26 Intellect", "Equip: Your spells pierce 8 Magical Resistance.")
        )
        self.assertEqual(old["stats"], {3: 26, 15: 8})
        self.assertEqual(new["stats"], {3: 26, 15: 8})
        self.assertEqual(live.changes(row({3: 26, 15: 8}), new), {})

    def test_a_tooltip_stating_one_kind_of_crit_drops_the_other(self):
        # Tempest Talisman: Classic's 1% spell crit, Forever's 1% crit; Forever adds them together.
        stated = live.read_tooltip(
            tooltip("Item Level 60", "Equip: Improves your chance to get a critical strike by 1.0%.")
        )
        self.assertEqual(live.changes(row({13: 14}), stated), {"stats": {21: 14, 13: None}})
        self.assertEqual(live.changes(row({13: 14, 21: 14}), stated), {"stats": {13: None}})
        # Ban'thok Sash: spell hit becomes hit.
        stated = live.read_tooltip(tooltip("Item Level 60", "Equip: Improves your chance to hit by 1.0%."))
        self.assertEqual(live.changes(row({12: 10}), stated), {"stats": {20: 10, 12: None}})

    def test_both_kinds_stated_keep_both(self):
        stated = live.read_tooltip(
            tooltip(
                "Item Level 60",
                "Equip: Improves your chance to hit by 1.0%.",
                "Equip: Improves your chance to hit with spells by 1.0%.",
            )
        )
        self.assertEqual(live.changes(row({12: 10, 20: 10}), stated), {})

    def test_weapon_skills_follow_the_tooltip(self):
        # Edgemaster's Handguards: +7 Axes, Swords and Daggers in the reference row, +1 each live.
        pseudo = [0] * 42
        pseudo[28] = pseudo[29] = pseudo[31] = 7
        pseudo[15] = 1
        stated = live.read_tooltip(
            tooltip(
                "Item Level 49",
                "Equip: Increased Axes +1.",
                "Equip: Increased Daggers +1.",
                "Equip: Increased Swords +1.",
            )
        )
        self.assertEqual(stated["skills"], {28: 1, 29: 1, 31: 1})
        change = live.changes(row({}, pseudo_stats=pseudo), stated)
        expected = [0] * 42
        expected[28] = expected[29] = expected[31] = 1
        expected[15] = 1
        self.assertEqual(change["pseudo_stats"], expected)
        self.assertEqual(live.live_row(row({}, pseudo_stats=pseudo), change)["pseudo_stats"], expected)

    def test_agreeing_weapon_skills_change_nothing(self):
        pseudo = [0] * 42
        pseudo[31] = 4
        stated = live.read_tooltip(tooltip("Item Level 60", "Equip: Increased Daggers +4."))
        self.assertEqual(live.changes(row({}, pseudo_stats=pseudo), stated), {})

    def test_a_weapon_skill_the_tooltip_drops_is_dropped(self):
        pseudo = [0] * 42
        pseudo[31] = 5
        stated = live.read_tooltip(tooltip("Item Level 60", "+10 Agility"))
        change = live.changes(row({1: 10}, pseudo_stats=pseudo), stated)
        self.assertEqual(change, {"pseudo_stats": [0] * 42})
        self.assertNotIn("pseudo_stats", live.live_row(row({1: 10}, pseudo_stats=pseudo), change))

    def test_a_new_weapon_skill_is_added(self):
        # Taran Icebreaker: no skill in the reference row, +1 Maces live.
        stated = live.read_tooltip(tooltip("Item Level 39", "Equip: Increased Maces +1."))
        change = live.changes(row({}), stated)
        self.assertEqual(change["pseudo_stats"][30], 1)
        self.assertEqual(sum(change["pseudo_stats"]), 1)

    def test_reads_the_classes_line(self):
        stated = live.read_tooltip(tooltip("Item Level 52", "Classes: Priest, Mage, Warlock"))
        self.assertEqual(stated["classes"], ["ClassPriest", "ClassMage", "ClassWarlock"])
        self.assertEqual(live.read_tooltip(tooltip("Item Level 52"))["classes"], [])

    def test_a_tooltip_without_classes_lifts_the_allowlist(self):
        # Plaguerot Sprig: Mage only in the reference row, no Classes line on the Forever tooltip.
        reference = row({}, class_allowlist=["ClassMage"])
        stated = live.read_tooltip(tooltip("Item Level 60"))
        change = live.changes(reference, stated)
        self.assertEqual(change, {"class_allowlist": []})
        out = live.live_row(reference, change)
        self.assertNotIn("class_allowlist", out)
        self.assertEqual(reference["class_allowlist"], ["ClassMage"])

    def test_the_classes_line_sets_the_allowlist(self):
        # Bonescythe Armor: no allowlist in the reference row, Rogue on the Forever tooltip.
        stated = live.read_tooltip(tooltip("Item Level 60", "Classes: Rogue"))
        change = live.changes(row({}), stated)
        self.assertEqual(change, {"class_allowlist": ["ClassRogue"]})
        self.assertEqual(live.live_row(row({}), change)["class_allowlist"], ["ClassRogue"])
        stated = live.read_tooltip(tooltip("Item Level 60", "Classes: Mage, Priest"))
        change = live.changes(row({}, class_allowlist=["ClassPriest", "ClassMage", "ClassWarlock"]), stated)
        self.assertEqual(change, {"class_allowlist": ["ClassMage", "ClassPriest"]})

    def test_the_same_classes_in_any_order_change_nothing(self):
        stated = live.read_tooltip(tooltip("Item Level 60", "Classes: Mage, Priest"))
        self.assertEqual(live.changes(row({}, class_allowlist=["ClassPriest", "ClassMage"]), stated), {})

    def test_live_row_keeps_the_reference_row_but_the_change(self):
        reference = row({1: 15, 2: 4}, unique=True)
        out = live.live_row(reference, {"stats": {1: 10, 35: 10, 2: None}, "ilvl": 61})
        self.assertEqual(out["scaling_options"]["0"], {"stats": {"1": 10, "35": 10}, "ilvl": 61})
        self.assertTrue(out["unique"])
        self.assertEqual(reference["scaling_options"]["0"]["stats"], {"1": 15, "2": 4})


class RefreshTest(unittest.TestCase):
    # Soulforge Wristguards (226985) before and after the hotfixes of 17 November 2026: the
    # tooltip no longer names Strength and states spell damage and healing.
    REFERENCE = {0: 8, 2: 16, 3: 5, 25: 3}

    def test_a_refreshed_row_is_the_reference_row_with_todays_tooltip(self):
        new, change = live.refreshed_row(
            row(self.REFERENCE),
            live.read_tooltip(
                tooltip(
                    "Item Level 60",
                    "296 Armor",
                    "+16 Stamina",
                    "+8 Intellect",
                    "Equip: Increased Defense +3.",
                    "Equip: Increases damage and healing done by magical spells and effects by up to 6.",
                )
            ),
        )
        self.assertEqual(change["stats"], {0: None, 3: 8, 4: 6, 5: 6, 30: 296})
        self.assertEqual(
            new["scaling_options"]["0"]["stats"],
            {"2": 16, "3": 8, "4": 6, "5": 6, "25": 3, "30": 296},
        )

    def test_a_tooltip_that_agrees_with_the_reference_row_leaves_no_live_row(self):
        new, change = live.refreshed_row(
            row({0: 8, 2: 16}), live.read_tooltip(tooltip("Item Level 60", "+8 Strength", "+16 Stamina"))
        )
        self.assertIsNone(new)
        self.assertEqual(change, {})


if __name__ == "__main__":
    unittest.main()
