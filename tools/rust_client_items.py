#!/usr/bin/env python3
"""Write data/forever-client-items.jsonl: the equippable items of the live client that the pinned
reference database (data/items.jsonl) lacks, such as the grey cloaks and shields a leveling
character wears.

Under Forever's rules preparation reads these rows for an item id data/items.jsonl does not hold
(src/prepare/items.rs). Rows use the items.jsonl row schema.

Sources, at the data's client build (data/manifest.json):

    https://wago.tools/db2/ItemSparse/csv?product=wowf   names, quality, slot, item delay
    https://wago.tools/db2/Item/csv?product=wowf         class and subclass
    https://nether.wowhead.com/forever/tooltip/item/<id>?x=<random>
                                                       armor, damage, speed, block, stats

The file name of a table's response names the build it is of. On 14 November 2026 the plain
product=wowf address answered with build 1.60.1.70755, while the same address with
&build=1.60.1.70938 answered with that build, 23 Item rows longer: check the name before reading.

An item is taken when it is a weapon or armor row, not in items.jsonl, with an equipment slot,
a real name (no deprecated, test, old or placeholder rows) and a tooltip whose every line this
tool reads. A quest item a character wears (WORN_QUEST_ITEMS: Gahz'ridian Detector and Goggles of Gem Hunting, head pieces
of the client's quest class) is taken as an armor row with no armor type, and one of the ranged
slot (Egan's Blaster) as a ranged row with no ranged weapon type, damage or speed. The equip lines that are a plain stat (Increased Defense, Attack Power, spell damage
and healing, hit, crit, mana per 5 sec, dodge, parry, block, expertise, weapon damage;
EQUIP_STATS), a weapon skill (pseudo_stats) or all resistances are read as data/items.jsonl holds
the same line of a Classic item. A line that changes nothing in a fight (mount speed, swimming, a
profession, quest text, a use that only controls an enemy; NO_FIGHT_EFFECT) is left out of the
row. So is a use, chance on hit or equip line the engine models by hand (ENGINE_EFFECT:
Serpentbane Crown's use, the two Rock on Stick weapons' bash, Toofbreaker's bash, Dreadfrost
Saber's Frost damage, Totem of Rage's shock damage, Totem of Sustaining's Water Shield globe,
Maw of Min'loth's leech when struck), a use the engine never presses (UNPRESSED_USE: Zarla's Snack Pouch's whelp, whose damage no row
states, and Behemoth Bones' heal), an equip proc whose chance no row states or that cannot
fire in a sim (UNSTATED_PROC: Claymore of Two Moons, Axe of Inevitable Ruin, High Elf's Recurve,
Wit's Edge, Seed of Renewal), and an equip line that acts only when the wearer is struck, which the engine refuses
on the character it can reach (Zealot Plate's mana, Girdle of Extracted Answers' damage on block). A use
that is a stat buff (ON_USE_STATS: Heart of the Primeval, Lucky Shovelnose Tuft, Flamebreak
Talisman) is written into the row as its item effect, as the reference rows hold a stat trinket's.
A crit or dodge line whose percentage is no whole rating is read only for items listed with it
(FRACTIONAL_RATING_LINES). A relic (a libram, idol or
totem) is written in the ranged slot, as the reference rows hold one (RELIC_TYPE). An
item whose tooltip is missing, or has any other use, chance on hit, set or equip line, or any line
this tool does not read, is left out and listed.

A piece of a set in CLIENT_SETS is taken with its set_name and set_id, as a reference row carries
them; its tooltip's set block (the piece names and bonus lines) is not part of the row.
Preparation applies the bonuses that are plain stats and refuses an equipment that reaches one of
the others (src/prepare/forever_client_sets.rs). A new piece of a set the reference rows hold
(REFERENCE_SETS: The Gladiator, Soulforge Armor) carries the two fields as those rows do. A
tooltip closing with Wowhead's Season of Discovery note is left out unless the item is listed in
WORN_SEASON_OF_DISCOVERY_ITEMS (Soulforge Boots). An id in REAL_ITEMS is taken
although its name reads as development data.

Most of the items the Forever client adds (ids from about 270000) have an Item row but no
readable ItemSparse row: the client ships them encrypted and wago.tools cannot read them, while
Wowhead's Forever tooltips decode them. Such an item is taken from its tooltip alone: its name,
item level, damage and speed from the tooltip, which must name the Item row's slot, and its
class, subclass and slot from the Item row.

    python3 tools/rust_client_items.py fetch  --tables DIR --cache DIR
    python3 tools/rust_client_items.py build  --tables DIR --cache DIR [--report FILE]
    python3 tools/rust_client_items.py check

An equip line "+N Attack Power against <creature type>" is a creature type bonus the item row
cannot state. The item is taken, the row carries its other stats, and the bonus goes to
data/forever-client-item-bonuses.jsonl ({"id":..,"name":..,"melee_attack_power_versus":
{"MobTypeUndead":33}}), which Forever's preparation reads (src/prepare/forever_items.rs). A line
"Increases damage done to <creature type> by magical spells and effects by up to N" goes there as
spell_damage_versus, as Mark of the Champion's spell damage against Undead and Demons.

    python3 tools/rust_client_items.py add    --tables DIR --cache DIR ID [ID ...]

add fetches the tooltips of the given candidates only, writes their rows into the file in id
order and leaves every other row as it is, for an item that a run of build over the whole
candidate list (hours of tooltips) would add beside the rest.

fetch asks for each missing tooltip about twice a second, backs off on 403 and 429 and keeps every
response in the cache, so a rerun, and build, need no network. DIR for --tables holds
ItemSparse.csv and Item.csv. check is an offline audit of the committed file.
"""

import argparse
import csv
import html
import json
from pathlib import Path
import random
import re
import sys
import time
import urllib.error
import urllib.request

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "data"
ITEMS = DATA / "items.jsonl"
OUT = DATA / "forever-client-items.jsonl"
BONUSES = DATA / "forever-client-item-bonuses.jsonl"

TOOLTIP_URL = "https://nether.wowhead.com/forever/tooltip/item/{id}?x={cache_buster}"
USER_AGENT = "Mozilla/5.0 (compatible; item-data-generator)"
REQUEST_INTERVAL = 0.5

# InventoryType values that are not worn: none, shirt, bag, tabard, ammunition.
NOT_WORN = {0, 4, 18, 19, 24}
WEAPON_CLASS, ARMOR_CLASS = 2, 4

# A name that marks a row as development data rather than an item a player holds.
JUNK_NAME = re.compile(
    r"deprecated|\btest|qatest|^old|\(old\)|\[ph\]|placeholder|monster|unused|^\d+ (green|blue|epic|rare)"
    r"|ggggfg|delete me|\(dnt\)|\bph\b|\btwain\b|trash weapon|warlock orb|aura proc",
    re.IGNORECASE,
)

# Items a player holds whose name reads as development data to JUNK_NAME. Old Leather Jacket
# 280505 is a drop real characters wear (four refused Best Gear runs on 9 November 2026).
# Testament of Hope 13315 reads as a test row to `\btest` (five refused sims, 29 November 2026).
# Old Greatsword 1513, a grey two-hand sword, reads as one to `^old` (a refused Retribution Paladin
# Quick Sim, 5 December 2026).
REAL_ITEMS = {278419, 280505, 13315, 1513}

# Items of the client's quest class (Item.ClassID 12) with an equipment slot that characters wear
# into a fight. Gahz'ridian Detector 9978 is a head piece with no armor and no stats (two refused
# Quick Sims on 10 November 2026); its row is an armor row with no armor type. Egan's Blaster
# 13289 sits in the ranged slot (InventoryType 26) with no damage, speed or stats (two refused
# sims of a Retribution Paladin on 13 November 2026); its row is a ranged row with no ranged
# weapon type, which nothing shoots with. Amulet of Draconic Subversion 16787 is a neck with no
# stats whose use is a disguise (five refused Quick Sims of an Enhancement Shaman on 19 November
# 2026); its row is an armor row with no armor type. Goggles of Gem Hunting 4491 is a head piece
# with no armor and no stats whose equip line shows elven gems on the minimap (one refused Quick Sim
# of a Combat Rogue on 22 November 2026); its row is an armor row with no armor type.
QUEST_CLASS = 12
WORN_QUEST_ITEMS = {4491, 9978, 13289, 16787}
# The InventoryType of a worn quest item of the ranged slot.
QUEST_RANGED_SLOT = 26

# The sets of the Forever client that this tool takes pieces of, by the name the tooltip gives,
# with the ItemSet ID of the tooltip's item-set link. The reference database registers none of
# them. A piece's row carries set_name and set_id as a reference row does, and preparation
# applies or refuses each of the set's bonuses (src/prepare/forever_client_sets.rs,
# CLIENT_ITEM_SETS), so a set here needs its entry there.
CLIENT_SETS = {"Krol'dok Battlegear": 2135, "Defias Enforcer's Garb": 2136}
# Sets whose other pieces are reference rows carrying set_name and set_id, with the ItemSet ID, to
# which the Forever client adds a piece. The new piece's row carries the same two fields, so the
# pieces count together. The Gladiator (ItemSet 1): Savage Gladiator Shoulders 277117 beside the
# five Classic pieces 11726 to 11731.
REFERENCE_SETS = {
    "The Gladiator": 1,
    "Soulforge Armor": 1673,
    "Manaflare Regalia": 2098,
    "Grimstitch Armor": 2099,
    "Demonheart Raiment": 2100,
    "Wildstalker Armor": 2101,
    "Battlegear of Glory": 2102,
    "Battleplate of Glory": 2103,
    "Vestments of Conviction": 2104,
    "Raiments of Conviction": 2105,
    "Justice Battlegear": 2106,
    "Justice Armor": 2107,
    "Justice Battleplate": 2108,
    "The Spiritcaller": 2109,
    "The Spiritcaller's Rage": 2110,
    "The Spiritcaller's Storm": 2111,
    "Grovekeeper Raiment": 2112,
    "Grovekeeper Rage": 2113,
    "Grovekeeper Eclipse": 2114,
    "Grovekeeper Ferocity": 2115,
    # Bark of the Scale 278476 and Shard of the Scale 17064.
    "Scale of the Gods": 241,
}
# The name a set's reference rows carry where the client has renamed it: preparation finds a reference
# set by name.
REFERENCE_SET_NAMES = {"Scale of the Gods": "Shard of the Gods"}
# Soulforge Armor (ItemSet 1673) is the reissued Tier 0.5 Paladin set: its reference rows are
# 226969 to 226992, and the client adds Soulforge Boots 226999 of the same set. The pieces count
# together by set_id; preparation gives them Soulforge Armor's bonuses by name
# (src/prepare/forever_client_sets.rs).

# Items whose Wowhead Forever tooltip closes with the note "Added in Season of Discovery. May not
# be in WoW: Forever." although the live client holds them: a readable ItemSparse row of the
# live client that agrees with the tooltip, and a Forever character wearing it. The note is left
# out for these alone; any other item with it stays left out. Soulforge Boots 226999: ItemSparse
# 1.60.1.71037 (ItemSet 1673, item level 60, Paladin), worn with five Soulforge Armor pieces in two
# refused Retribution Paladin sims on 21 November 2026 (addon exports of client 71037). The other
# seven reissued pieces, 226993 to 226998 and 227000, read the same way in ItemSparse
# 1.60.1.71139, and a Retribution Paladin wore all eight in a sim refused on 28 November 2026.
SEASON_OF_DISCOVERY_NOTE = "Added in Season of Discovery. May not be in WoW: Forever."
WORN_SEASON_OF_DISCOVERY_ITEMS = {226993, 226994, 226995, 226996, 226997, 226998, 226999, 227000}

ITEM_TYPE = {
    1: "ItemTypeHead",
    2: "ItemTypeNeck",
    3: "ItemTypeShoulder",
    5: "ItemTypeChest",
    6: "ItemTypeWaist",
    7: "ItemTypeLegs",
    8: "ItemTypeFeet",
    9: "ItemTypeWrist",
    10: "ItemTypeHands",
    11: "ItemTypeFinger",
    12: "ItemTypeTrinket",
    16: "ItemTypeBack",
    20: "ItemTypeChest",
}
ARMOR_TYPE = {
    1: "ArmorTypeCloth",
    2: "ArmorTypeLeather",
    3: "ArmorTypeMail",
    4: "ArmorTypePlate",
}
# Weapon subclass to the weapon type of a melee weapon.
WEAPON_TYPE = {
    0: "WeaponTypeAxe",
    1: "WeaponTypeAxe",
    4: "WeaponTypeMace",
    5: "WeaponTypeMace",
    6: "WeaponTypePolearm",
    7: "WeaponTypeSword",
    8: "WeaponTypeSword",
    10: "WeaponTypeStaff",
    13: "WeaponTypeFist",
    15: "WeaponTypeDagger",
}
# Weapon subclass to the ranged weapon type of an item in the ranged slot.
RANGED_TYPE = {
    2: "RangedWeaponTypeBow",
    3: "RangedWeaponTypeGun",
    16: "RangedWeaponTypeThrown",
    18: "RangedWeaponTypeCrossbow",
    19: "RangedWeaponTypeWand",
}
# Armor subclass to the ranged weapon type of a relic (InventoryType 28), which the reference
# rows keep in the ranged slot (Totem of the Storm 23199: ItemTypeRanged, RangedWeaponTypeTotem).
RELIC_TYPE = {
    7: "RangedWeaponTypeLibram",
    8: "RangedWeaponTypeIdol",
    9: "RangedWeaponTypeTotem",
}
RELIC_SLOT = 28
HAND_TYPE = {
    13: "HandTypeOneHand",
    17: "HandTypeTwoHand",
    21: "HandTypeMainHand",
    22: "HandTypeOffHand",
}

STAT_INDEX = {
    "Strength": 0,
    "Agility": 1,
    "Stamina": 2,
    "Intellect": 3,
    "Spell Penetration": 15,
    "Spirit": 16,
    "Block Value": 27,
    # A green +N Armor line is bonus armor, as the reference rows hold it (Ardent Custodian).
    "Armor": 31,
    "Arcane Resistance": 35,
    "Fire Resistance": 36,
    "Frost Resistance": 37,
    "Nature Resistance": 38,
    "Shadow Resistance": 39,
}
STAT_ARMOR, STAT_BLOCK_VALUE = 30, 27


def read_csv(path):
    with open(path, newline="", encoding="utf-8") as handle:
        return list(csv.DictReader(handle))


def known_ids():
    with open(ITEMS) as rows:
        return {json.loads(line)["id"] for line in rows}


def candidates(tables):
    """The weapon and armor rows with a slot that items.jsonl lacks, as (id, sparse, item), and
    the rows left out for their name, by id. sparse is None for an Item row the ItemSparse table
    has no readable row of (the live client's encrypted rows of the Forever items); its name is
    known only from its tooltip, which build checks the same way."""
    sparse = {int(row["ID"]): row for row in read_csv(Path(tables) / "ItemSparse.csv")}
    classes = {int(row["ID"]): row for row in read_csv(Path(tables) / "Item.csv")}
    known = known_ids()
    taken, junk = [], {}
    for item_id in sorted(classes):
        row = sparse.get(item_id)
        item = classes[item_id]
        if item_id in known:
            continue
        if inventory_type(row, item) in NOT_WORN:
            continue
        if int(item["ClassID"]) not in (WEAPON_CLASS, ARMOR_CLASS) and item_id not in WORN_QUEST_ITEMS:
            continue
        if row is not None and item_id not in REAL_ITEMS and JUNK_NAME.search(row["Display_lang"]):
            junk[item_id] = row["Display_lang"]
            continue
        taken.append((item_id, row, item))
    return taken, junk


def inventory_type(sparse, item):
    """The slot of an item: its ItemSparse row's, or its Item row's when it has no ItemSparse row."""
    return int((sparse or item)["InventoryType"])


def cache_path(cache, item_id):
    return Path(cache) / f"{item_id}.json"


def fetch_tooltip(item_id):
    """One tooltip response as text, with a cache buster in the query."""
    url = TOOLTIP_URL.format(id=item_id, cache_buster=random.randrange(10**9))
    request = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    with urllib.request.urlopen(request, timeout=30) as response:
        return response.read().decode("utf-8")


def fetch(tables, cache):
    """Fetch every candidate's tooltip that the cache lacks."""
    Path(cache).mkdir(parents=True, exist_ok=True)
    taken, _ = candidates(tables)
    # The ItemSparse rows first: they are the rows an earlier run of this tool read.
    taken.sort(key=lambda candidate: (candidate[1] is None, candidate[0]))
    wanted = [item_id for item_id, _, _ in taken if not cache_path(cache, item_id).exists()]
    print(f"{len(taken)} candidates, {len(wanted)} tooltips to fetch", file=sys.stderr)
    delay = REQUEST_INTERVAL
    index = 0
    while index < len(wanted):
        item_id = wanted[index]
        # Requests start at most one per delay, a 404 included.
        started = time.monotonic()
        try:
            text = fetch_tooltip(item_id)
            json.loads(text)
        except urllib.error.HTTPError as err:
            if err.code in (403, 429):
                delay = min(delay * 2, 60)
                print(f"HTTP {err.code} at {item_id}, waiting {delay:.0f}s", file=sys.stderr)
                time.sleep(delay * 4)
                continue
            if err.code != 404:
                raise
            text = json.dumps({"missing": True})
        except (urllib.error.URLError, TimeoutError, json.JSONDecodeError) as err:
            print(f"{item_id}: {err}, retrying", file=sys.stderr)
            time.sleep(5)
            continue
        cache_path(cache, item_id).write_text(text)
        index += 1
        delay = max(REQUEST_INTERVAL, delay * 0.9)
        time.sleep(max(0.0, delay - (time.monotonic() - started)))
        if index % 50 == 0:
            print(f"{index}/{len(wanted)}", file=sys.stderr)


class Unreadable(Exception):
    """A tooltip this tool will not turn into a row; the message is the reason listed."""


SLOT_WORDS = {
    "Head", "Neck", "Shoulder", "Back", "Chest", "Waist", "Legs", "Feet", "Wrist", "Hands",
    "Finger", "Trinket", "One-Hand", "Two-Hand", "Main Hand", "Off Hand", "Held In Off-hand",
    "Ranged", "Thrown", "Relic",
}  # fmt: skip
TYPE_WORDS = {
    "Cloth", "Leather", "Mail", "Plate", "Shield", "Axe", "Mace", "Sword", "Dagger", "Staff",
    "Polearm", "Fist Weapon", "Bow", "Crossbow", "Gun", "Wand", "Thrown", "Miscellaneous",
    "Libram", "Idol", "Totem",
}  # fmt: skip
EFFECT_LINE = re.compile(r"^(Equip|Use|Chance on hit|Set):", re.IGNORECASE)
STAT_LINE = re.compile(r"^([+-])(\d+) ([A-Za-z ]+)$")
# The green regeneration lines of the live client: mana per 5 sec is MP5 (Mindthrust Bracers,
# Restores +3 mana per 5 sec: 3); health per 5 sec has no stat and the reference rows leave it
# out (Death Speaker Scepter, Restores +12 health per 5 sec).
REGEN_LINE = re.compile(r"^Restores \+(\d+) (mana|health) per 5 sec\.?$")
SET_LINE = re.compile(r"^.+ \(\d+/\d+\)$")

# Rating per percent, as src/prepare/character.rs reads the rating stats back.
HIT_RATING, CRIT_RATING, DODGE_RATING, PARRY_RATING, BLOCK_RATING = 10, 14, 12, 15, 5
SCHOOL_DAMAGE = {"Arcane": 6, "Fire": 7, "Frost": 8, "Holy": 9, "Nature": 10, "Shadow": 11}
NUMBER = r"(\d+(?:\.\d+)?)"

# The equip lines that are a plain stat, as data/items.jsonl holds the same line of a Classic
# item: (pattern, [(stat, group, rating per point)]). Increased Defense +6 is 6 Defense rating
# (Ardent Custodian), +20 Attack Power is 20 melee and 20 ranged Attack Power, as the equip
# spells of that line state auras 99 and 124 at the same value (Attack Power 22, 9332; Mark of
# Kern), 1.5% hit is 15 melee hit rating (Staff of Jordan), 1% crit 14 (Stronghold
# Gauntlets), spell damage and healing both spell power stats (Runed Ring), healing and damage
# the two figures (Naga Battle Gloves), 3 mana per 5 sec 3 MP5 (Mindthrust Bracers).
EQUIP_STATS = [
    (rf"Increased Defense \+{NUMBER}", [(25, 1, 1)]),
    # Spell penetration as Wowhead's Forever tooltips write it since 10 November 2026 (Elemental
    # Mage Staff's "+8 Spell Penetration" became "Equip: Your spells pierce 8 Magical Resistance.").
    (rf"Your spells pierce {NUMBER} Magical Resistance", [(15, 1, 1)]),
    (rf"\+{NUMBER} Attack Power", [(17, 1, 1), (18, 1, 1)]),
    (rf"\+{NUMBER} ranged Attack Power", [(18, 1, 1)]),
    (
        rf"\+{NUMBER} Attack Power in Cat, Bear, Dire Bear,? and Moonkin forms only",
        [(19, 1, 1)],
    ),
    (
        rf"Increases damage and healing done by magical spells and effects by up to {NUMBER}",
        [(4, 1, 1), (5, 1, 1)],
    ),
    (rf"Increases damage and healing done by up to {NUMBER} for all magical spells and effects", [(4, 1, 1), (5, 1, 1)]),
    (rf"Increases healing done by spells and effects by up to {NUMBER}", [(4, 1, 1)]),
    # Damage alone is spell damage (Moss Cinch, 12: 12), healing alone healing power (Death
    # Speaker Scepter, 68: 68).
    (rf"Increases damage done by magical spells and effects by up to {NUMBER}", [(5, 1, 1)]),
    (rf"Increases healing done by magical spells and effects by up to {NUMBER}", [(4, 1, 1)]),
    (
        rf"Increases healing done by up to {NUMBER} and damage done by up to {NUMBER} for all "
        r"magical spells and effects",
        [(4, 1, 1), (5, 2, 1)],
    ),
] + [
    (rf"Increases damage done by {school} spells and effects by up to {NUMBER}", [(stat, 1, 1)])
    for school, stat in SCHOOL_DAMAGE.items()
] + [
    (rf"Improves your chance to hit by {NUMBER}%", [(20, 1, HIT_RATING)]),
    (rf"Improves your chance to get a critical strike by {NUMBER}%", [(21, 1, CRIT_RATING)]),
    (rf"Improves your chance to hit with spells by {NUMBER}%", [(12, 1, HIT_RATING)]),
    (
        rf"Improves your chance to get a critical strike with spells by {NUMBER}%",
        [(13, 1, CRIT_RATING)],
    ),
    (rf"Restores {NUMBER} mana per 5 sec", [(34, 1, 1)]),
    (rf"Increases your chance to Dodge an attack by {NUMBER}%", [(28, 1, DODGE_RATING)]),
    (rf"Increases your chance to Parry an attack by {NUMBER}%", [(29, 1, PARRY_RATING)]),
    (
        rf"Increases your chance to Block attacks with a shield by {NUMBER}%",
        [(26, 1, BLOCK_RATING)],
    ),
    (rf"Increases the block value of your shield by {NUMBER}", [(STAT_BLOCK_VALUE, 1, 1)]),
    # Expertise, 10 rating a percent: Servomechanic Sledgehammer's "Reduces chance to be Dodged or
    # Parried by 1.0%" is 10 ExpertiseRating, Dwarven Tree Chopper's 0.6% is 6.
    (rf"Reduces chance to be Dodged or Parried by {NUMBER}%", [(24, 1, 10)]),
    # Bonus weapon damage: Might of Cenarius's "+4 Weapon Damage" is 4 PhysicalDamage.
    (rf"\+{NUMBER} Weapon Damage", [(40, 1, 1)]),
]

# The weapon skill lines, by their proto.PseudoStat index from PseudoStatAxesSkill (28), as the
# reference rows hold them: Servomechanic Sledgehammer's "Increased Two-Handed Maces +1" is 1 at
# 35, Edgemaster's Handguards' Axes, Swords and Daggers are 28, 29 and 31. Fist Weapons is the
# Unarmed skill (src/prepare/weapon_skill.rs). The proto has 42 pseudo stats.
WEAPON_SKILLS = {
    name: 28 + offset
    for offset, name in enumerate([
        "Axes", "Swords", "Maces", "Daggers", "Fist Weapons", "Two-Handed Axes",
        "Two-Handed Swords", "Two-Handed Maces", "Polearms", "Staves", "Bows", "Guns",
        "Crossbows", "Thrown",
    ])
}  # fmt: skip
PSEUDO_STATS_LEN = 42
SKILL_LINE = re.compile(rf"Equip: Increased ({'|'.join(WEAPON_SKILLS)}) \+(\d+)\.?")
# "+7 to All Resistances" is each of the five resistances, as the reference rows hold a Classic
# item's "+N All Resistances" (Chromatic Sword).
ALL_RESISTANCES_LINE = re.compile(r"\+(\d+) to All Resistances")
RESISTANCES = [35, 36, 37, 38, 39]

# The end of an equip line whose amounts double for a wearer who stands still.
STANDING_LINE = " When you have not moved for 5 sec, this effect is doubled."

# Lines that change nothing a sim of a fight reads, so the item is taken with the line left out:
# travel, mount and swim speed, a zone the fight is never in, falling, stealth detection, a
# gathering or crafting profession, quest text, and uses and procs that only control or dispel
# an enemy, or only raise the damage the wearer takes. Each names the items it was written for.
# A unique-equipped group that allows one piece ("Unique-Equipped: Gift of the Wild Gods (1)", Wild
# God's Blessing 291869, the only item of its group): for one item it is the unique flag.
UNIQUE_GROUP = re.compile(r"Unique-Equipped: [^()]+ \(1\)")
NO_FIGHT_EFFECT = [
    re.compile(pattern)
    for pattern in [
        # Medal of Valor 270095.
        r"Equip: Reduces the hit chance of Fear effects against you by \d+%\.",
        # The Desert Rose 274648, Xorothian Footwraps 282631, Outrider's Gloves 287010.
        r"Equip: Increases mount speed by \d+% in [A-Za-z ]+ areas\.",
        r"Equip: Increases movement speed while mounted by \d+%\. This effect does not stack "
        r"with similar effects\.",
        # Guidance of Ursoc 279891, Wisdom of Ursol 279892.
        r"Equip: Movement speed increased by \d+% in [A-Za-z ]+ areas\.",
        r"Equip: Restores \d+ Mana per 5 sec in [A-Za-z ]+ areas\.",
        # Gill's Gills 286646, Deep Flora Bindings 286998.
        r"Equip: Underwater Breath lasts \d+% longer than normal\.",
        # Gahz'ridian Detector 9978.
        r"Equip: Nearby Gahz'ridian appears on the minimap\.",
        # Goggles of Gem Hunting 4491.
        r"Equip: Nearby elven gems appear on the minimap\.",
        # Grimm's Packing Gloves 276395, Enchantresses' Spire 287025.
        r"Equip: Increased (?:Herbalism|Mining|Skinning|Fishing) \+\d+\.",
        r"Equip: Reduces the cast time of Disenchant by \d+%\.",
        # Cliff Jumpers 284040, Brewmancer Nightcap 276877.
        r"Equip: Reduces damage from falling\.",
        r"Equip: Increases your effective stealth detection level by \d+\.",
        # Filcher's Cowl 219343: its equip spell (443632) raises the stealth level and the range
        # of Disarm Trap, Pick Pocket and Distract, none of which a fight reads.
        r"Equip: Increases your effective stealth level by \d+\.",
        # Raid drops revealed by 16 December 2026: Foreststalker Treads 278480 (stealth in forests), Old
        # Gloomlurker Eye 278419 (stealth detection), Mask of the Dreadmother 278936 (poison duration),
        # Rootbinder's Boots 278456 (roots the first enemy to strike the wearer) and Skywarden Pendant
        # 278298 (ranged damage taken, which no encounter deals).
        r"Equip: Increases your effective stealth level by \d+ in [A-Za-z ]+ areas\.",
        r"Use: Increases your effective stealth detection level by \d+ for \d+ sec\. .*",
        r"Equip: Reduces the duration of all poison effects applied to you by \d+%\.",
        r"Use: Call upon nature's protection for \d+ sec\. The first enemy to strike you with a melee "
        r"attack becomes Rooted for \d+ sec\. .*",
        r"Equip: Reduces ranged damage taken by \d+\.",
        # Darkened Apotheosis Signet 280213, Gloves of Stolen Divinity 280209 and the quest use of
        # Twisted Bough of the World Tree 266151.
        r"Equip: Reduces the hit chance of Fear effects against you by \d+%\.",
        r"Equip: Increases the chance your Pick Pocket and Distract abilities are successful by \d+%\.",
        r"Use: Use: Commune with slumbering druids within the Stormrage Barrow Dens\. .*",
        # The second line of Taldramir 266153's wisp (UNSTATED_PROC).
        r"If brought below 20% health, it flourishes to instantly heal for its remaining potential\. .*",
        # Bark of the Scale 278476: no fight here kills a target for experience.
        r"Equip: Restores \d+ Health when you kill a Dragonkin that gives experience\. .*",
        # Inverted Stopwatch 278975: the use is movement speed while walking backwards.
        r"Use: Increases movement speed while walking backwards by \d+% for \d+ sec\. .*",
        # Wicked Ritualist's Kris 273832; Razza's Heart, Skarr's Broken Gauntlet, Mushgog's Crown
        # of Thorns 277556 to 277558.
        r"Quest Item",
        r"This Item Begins a Quest",
        # Theka's Last Breath 274641, Emblem of Slamming 275009, Sand-Covered Silk Sash 286612,
        # Scalding Flamehoof 280074, Shen'dralar Relic 277559.
        r"Use: Transform all enemies within \d+ yds into scarabs, .*",
        r"Use: Stuns target and yourself for \d+ sec\. .*",
        r"Use: Removes existing Immobilizing effects .*",
        r"Use: Increases Fire damage taken by \d+% and movement speed by \d+% for \d+ sec\. .*",
        r"Use: Dispel \d+ beneficial magic effect .*",
        # Ankle Slicers 284587, Earthshaker 288900.
        r"Chance on hit: Slice the target's ankle, slowing movement speed by \d+% for \d+ sec\.",
        r"Chance on hit: Knocks down all nearby enemies for \d+ sec\.",
        # Items revealed by 11 November 2026: 260308 (run and swim speed), 281598 (movement speed in
        # Mount Hyjal), 285066 (mining ore), 284231 (charms a humanoid), 287026 (disarms the target),
        # 287045 (sifts a dirt pile).
        r"Equip: Increases running and swimming speed by \d+%\.",
        r"Equip: Increases movement speed by \d+% in [A-Z][A-Za-z' ]+\.",
        r"Equip: You have a small chance to find additional ore when mining [A-Za-z ]+\.",
        r"Use: Charms the target, preventing all actions for up to \d+ sec\. .*",
        r"Use: Disarm target's weapon for \d+ sec\. .*",
        r"Use: Sift through an [A-Za-z' ]+ Dirt Pile\. .*",
        # Egan's Blaster 13289: its use (spell 17368) frees the ghosts of a Stratholme quest.
        r"Use: Use to free Spectral and Ghostly Citizens\.",
        # Ward of the Dead 217727, an item level 1 quest trinket: its equip spell (440841) shows a
        # quest grave.
        r"Equip: Reveals the grave which hides an offering\.",
        # Axe of Inevitable Ruin 274484: its use joins it with Axe of Lingering Dread into another
        # item, outside a fight.
        r"Use: Combines Axe of Lingering Dread and Axe of Inevitable Ruin to reconstruct the "
        r"Pendulum of Doom\.",
        # Amulet of Draconic Subversion 16787: its use, Illusion: Black Dragonkin (19937), is a
        # transform (aura 56) and a forced faction reaction (aura 139), nothing a fight reads.
        r"Use: Use to disguise yourself as a member of the Black Dragonflight\.",
        # Items players wore into refused sims on 10 December 2026. Robe of Withered Boughs 278236:
        # a root and snare resistance (Resist Snare/Root 15, 1306362: aura 117 twice), which no
        # target here casts. Key to the Kingdom 228166: opens a lock (spell 1305400, effect 33).
        # Deceit 228162: a decoy that draws nearby creatures (spell 1305416), which only controls
        # enemies. The Hanging Thread 278939: negates a knockback (Hanging Thread 17330), which
        # no target here causes. Dreampiercer 278202: dispels a magic effect on the target
        # (Dispel Magic 16908, effect 38), and a target here carries no magic effect.
        r"Equip: Reduces the hit chance of Root and Snare effects against you by \d+%\.",
        r"Use: Open a difficult lock\. \(2 Days Cooldown\)",
        r"Use: Deceive enemies with a look-alike, causing nearby creatures to attack it for \d+ "
        r"sec\. \(10 Min Cooldown\)",
        r"Use: Negates the next Knockback effect taken within \d+ sec, but prevents jumping while "
        r"active\. \(3 Min Cooldown\)",
        r"Chance on hit: Dispels a magic effect on the current foe\.",
        # Items players wore into refused sims on 11 and 12 December 2026. Mask of Festering
        # Madness 278237: a shorter Disease on the wearer (Reduce Dispel Type Duration - Disease
        # 15, 1306607: aura 245 of -15 on dispel type 3), and no target here casts a disease.
        # Gharalis' Nightmare 278504: a charm resistance (Resist Charm 10, 1300925: aura 117),
        # which no target here casts. Greathelm of the Colossus 278258: a longer melee reach
        # (1306686 and 1306687), and a fight here sets no distance a yard changes.
        r"Equip: Reduces the duration of all Disease effects applied to you by \d+%\.",
        r"Equip: Reduces the hit chance of Charm effects against you by \d+%\.",
        r"Equip: Increases melee attack range by \d+ yds\.",
        # Venomclasp Gauntlets 278938, worn into a refused sim on 12 December 2026: Venomclasp
        # Cleansing (1308911, aura 42 triggering 1308910) removes a Poison from the target of a
        # heal, and no target here poisons anyone.
        r"Equip: Your healing spells have a \d+% chance to remove 1 Poison effect from the "
        r"target\. \(Proc chance: \d+%, 100ms cooldown\)",
    ]
]
# Use, chance on hit and equip lines the engine models by hand
# (src/prepare/forever_effect_items.rs), so the item is taken with the line left out of the row.
# Each is the exact line of the item it names, numbers included: a tooltip that changes them leaves
# the item out until the engine follows.
ENGINE_EFFECT = [
    re.compile(re.escape(line))
    for line in [
        # Serpentbane Crown 274609.
        "Use: Inflict 89 to 112 Fire damage to your current target and an additional 225 damage "
        "over 10 sec. Inflicts 2 times as much damage to Beast and Serpentine targets. "
        "(5 Min Cooldown)",
        # Bigger Rock on Bigger Stick 279480, Rock on Stick 279852.
        "Chance on hit: Bash the target in the face, causing 14 Physical damage every 2 sec for "
        "20 sec.",
        "Chance on hit: Bash the target in the face, causing 7 Physical damage every 2 sec for "
        "20 sec.",
        # Toofbreaker 286430.
        "Chance on hit: Bash the target, causing 42 Physical damage. Deals 2 times as much damage "
        "if the target is facing you.",
        # Dreadfrost Saber 274603.
        "Equip: Adds 1 Frost damage to your melee attacks.",
        # Totem of Rage 22395.
        "Equip: Increases the damage of your Shock spells by 2%.",
        # Totem of Tides 22345.
        "Equip: Reduces the Mana cost of Riptide by 5%.",
        # Maw of Min'loth 274608.
        "Equip: When struck in melee combat, has a 10% chance of stealing 40 life from the target "
        "enemy. (Proc chance: 10%, 3s cooldown)",
        # Zealot Plate 274651 and Girdle of Extracted Answers 276742: effects that act only when
        # the wearer is struck, which the engine does not apply yet and refuses on the character
        # they can reach (forever_effect_items.rs, STRUCK_EFFECTS_NOT_PREPARED).
        "Equip: When struck in combat, has a chance to energize you for 66 to 110 mana. This "
        "effect cannot occur more than once every 15 sec. (15s cooldown)",
        "Equip: Deals 20 to 30 Physical damage every time you block.",
        # Pyromancer's Baton 286650, Sword of Dismemberment 287005.
        "Chance on hit: Burns the target for 30 Fire damage every 3 sec for 9 sec.",
        "Chance on hit: Dismember the target, inflicting 335 to 1005 Physical damage.",
        # Farraki Kris 274647: a chance on harmful spell cast whose rate the client does not
        # state, which the engine does not apply and refuses on a character with a mana bar
        # (forever_effect_items.rs, SPELL_CAST_EFFECTS_NOT_PREPARED).
        "Equip: Chance on harmful spell cast to afflict the target with a draining ritual, "
        "leeching 19 health every 2 sec for 6 sec. (100ms cooldown)",
        # Lightcrest Hammer 276419.
        "Chance on hit: Smites a target for 105 Holy damage. Deals 2 times as much damage to "
        "Undead.",
        # Wyr'raendor, the Rotcleaver 278217: Rotcleaver (1306622) at the rate logs measured
        # (shared_items.rs, MEASURED_CHANCE_ON_HIT_PPM). Its 30 attack power against Elementals is
        # a creature type bonus and applies.
        "Chance on hit: Deal 105 to 147 Nature damage to the target and their nearest ally. Deals "
        "3 times as much damage to Plants and Undead.",
        # Featherstorm Longbow 278219: Storm Shot (1306765, SpellEffect 1334310: 112 Nature,
        # variance 0.39) at the rate logs measured (shared_items.rs, MEASURED_CHANCE_ON_HIT_PPM).
        "Chance on hit: Strike your ranged target with a Storm Shot for 90 to 134 Nature damage.",
        # Fingerbreaker Stamp 276743: Strength while the wearer bleeds, which nothing in a fight
        # here causes, so the item is worn with its other lines (forever_effect_items.rs).
        "Equip: Increases Strength by 38 while affected by a Bleed.",
        # Jom-jom's Gabbar 274952, and Deadhead Blade 274271 and Brush Cutter 274265.
        "Chance on hit: Launch a boulder, dealing 98 Physical damage.",
        "Chance on hit: Assault the target with a dangerous toxin, dealing 50 to 76 Nature damage. "
        "Deals 3 times as much damage to Plants.",
        # Weed Whacker 274270: the two-hand axe's larger Grass Killer (1293568).
        "Chance on hit: Assault the target with a dangerous toxin, dealing 100 to 152 Nature "
        "damage. Deals 3 times as much damage to Plants.",
        # Totem of Sustaining 23200: a fourth Water Shield globe (the shaman package's
        # prepare/items.rs).
        "Equip: Increases the maximum number of charges on your Water Shield by 1.",
        # Hexcalibur 278661: Hexcalibur (1308843), 50 spell damage and healing for 10 sec, a
        # chance on hit (CHANCE_ON_HIT_ITEMS).
        "Chance on hit: Increases damage and healing done by magical spells and effects by up to "
        "50 for 10 sec.",
        # Bolt's Charged Eyeball 280032: Grounded Electroshocks (EQUIP_DAMAGE_PROC_ITEMS).
        "Equip: Dealing damage has a chance to deal 60 Nature damage to you or your current "
        "target. Deals 3 times as much damage to Dinosaurs. (Proc chance: 15%, 3s cooldown)",
        # Vaelorian's Clutches 278264: off hand hit (OFF_HAND_HIT_ITEMS).
        "Equip: Improves your chance to hit with Off Hand attacks by 2.0%.",
        # Thornrot Treads 278238: a share off mana costs (forever_effect_items::SPELL_COST_ITEMS).
        "Equip: Reduces the Mana cost of spells by 1%.",
        # Soulrip Staff 278229: Soulrip (EQUIP_DAMAGE_PROC_ITEMS), read as Farraki Kris's is.
        "Equip: Chance on harmful spell cast to deal 82 to 114 Shadow damage to the target and "
        "drain 98 Mana. Deals 3 times as much damage to Undead. (1s cooldown)",
        # Yjn'raathma, Sword of the Still Wind 278224 and Secare'alas, Edge of Shattering Skies
        # 278461: chance on hit weapons with no stated rate (CHANCE_ON_HIT_ITEMS), refused on 12
        # December 2026. The sword's Fire "In Snowy areas" has no client row and no fight here is
        # in one; of the dagger's "Dragonkin and Winged enemies" only Dragonkin is a creature type.
        "Chance on hit: Blasts a target for 84 Frost damage. In Snowy areas, also deals an "
        "additional 1 to 167 Fire damage.",
        "Chance on hit: Deal 51 to 71 Nature damage to the target. Deals 3 times as much damage "
        "to Dragonkin and Winged enemies.",
    ]
]
# Uses the engine never presses, by the exact line of the item it names: the item is taken with
# its other lines and the use left out of the row, so a sim wears it as a plain item. Zarla's Snack
# Pouch 276744: its use (spell 1315190) summons a Black Dragon Whelp (creature 274297, SpellEffect
# 1347318), and no client row states what the whelp deals.
UNPRESSED_USE = [
    re.compile(re.escape(line))
    for line in [
        "Use: Calls forth a Black Dragon Whelp to protect you in battle for a short period of "
        "time. (15 Min Cooldown)",
        # Behemoth Bones 280065: its use (spell 1315849) heals the wearer and the nearest ally for
        # 480 to 530 each, which changes no damage, threat or mana.
        "Use: Crack open the bone, healing yourself for 480 to 530 and your nearest ally for 480 "
        "to 530. (5 Min Cooldown)",
        # Testament of Hope 13315: its use heals the wearer only below 15% health, which a fight
        # never reaches; it changes no damage, threat or mana. Five healer and Shadow Priest sims
        # were refused for want of the row on 29 November 2026.
        "Use: Restores 554 to 678 health. Can only be used at 15% health. (6 Min Cooldown)",
        # Seed of Eternity 278208: its use (1308118, aura 115 of 252 on the wearer) raises the
        # healing the wearer receives, which changes no damage, threat or mana. Two Warriors were
        # refused for want of the row on 12 December 2026.
        "Use: Increases healing received by up to 252 for 20 sec. (6 Min Cooldown)",
    ]
]
# Equip procs the engine leaves out, by the exact line of the item it names: the item is taken with
# its other lines, so a sim wears it without the proc. Claymore of Two Moons 280080: its equip
# spell (1309550) is a dummy aura with ProcChance 100 on melee attacks beside a tooltip that says
# "a chance", and no row states the chance or how often an attack waxes (Waxing Moon 1319378, 189
# Arcane) rather than wanes (Waning Moon 1319382, 40 Strength). The server decides both.
# Axe of Inevitable Ruin 274484 and High Elf's Recurve 284050: chance on hit lines whose tooltip
# states no chance and no procs per minute, and whose ItemSparse rows are encrypted, so no row
# states a rate (a Holy Paladin and a Hunter refused on 18 and 19 November 2026).
# Wit's Edge 276632: a Mage only sword whose proc acts on melee attacks, which a Mage in the engine
# never makes (it shoots its wand), so the 15% proc can never fire in a sim (two Arcane Mages
# refused on 19 November 2026).
# Seed of Renewal 219326: a trinket with no stats whose seed does nothing until the creature
# carrying it is slain, when a Healing Blossom grows from the corpse. A sim's fight ends with its
# target, so the seed never blooms (five refused sims of a level 58 Feral Druid on 22 November
# 2026).
UNSTATED_PROC = [
    re.compile(re.escape(line))
    for line in [
        "Equip: Your attacks have a chance to Wax, dealing 189 Arcane damage or Wane, granting 40 "
        "Strength for 10 sec.",
        "Chance on hit: Wounds the target for 140 to 196 damage.",
        "Chance on hit: Strike your target with a Poisonous Sting, inflicting 27 damage every 3 sec "
        "for 9 sec.",
        "Equip: Melee attacks have a 15% chance to grant a Clearcasting state, reducing the mana "
        "cost of your next damage spell by 100%. (Proc chance: 15%)",
        # Seed of Renewal 219326.
        "Equip: Chance to embed a seed into enemy humanoids, beasts, or dragonkin hit by your "
        "abilities or spells. If the creature is slain within 30 seconds of the seed being "
        "embedded, a Healing Blossom will grow from its corpse. (Proc chance: 40%, 2m cooldown)",
        # Raid drops players wore into refused sims on 10 December 2026. Each is a chance on hit
        # (ItemEffect trigger type 2) whose tooltip states no chance and no procs per minute, and
        # whose spell has no SpellAuraOptions row at client 1.60.1.71346, so no row states a rate.
        # The items are worn without the proc. Abysswalker Greathammer 280206: Light in the Dark
        # (1307940). Its 33 attack power against Undead applies.
        "Chance on hit: Deal 151 to 185 Holy damage to the target. Deals 3 times as much damage "
        "to Undead and Demons.",
        # Matron's Call 278551: its equip spell (1305732, SpellAuraOptions 247014: ProcChance 100
        # on healing, 45 sec recovery) summons an Onyxia Whelpling (1305718), and no client row
        # states what the whelpling deals.
        "Equip: Healing spells have a chance to call forth an Onyxia Whelpling to protect you in "
        "battle for 15 sec. (45s cooldown)",
        # Raid drops players wore into refused sims on 11 and 12 December 2026. Each equip spell
        # is a dummy aura (4) the server acts on, as Claymore of Two Moons' is: no row links it to
        # what it does, so the item is worn without it.
        # Rumination 278218: its aura (1306682, SpellAuraOptions 247078: ProcChance 50, 6 sec
        # recovery, ProcTypeMask 20, melee swings and specials) names no spell and no miss. The
        # client has two weapon strikes of the name (1306683 and 1306684, Weapon Damage of 0),
        # and no row says which hand strikes, whether a special strikes again as itself or as a
        # swing, or that a miss is what wakes it.
        "Equip: Misses with Rumination have a 50% chance to strike again. (Proc chance: 50%, 6s "
        "cooldown)",
        # Prism of Duality 278304: its aura (1308128, ProcChance 100 on harmful spells, 100 ms
        # recovery) names no spell. The client has a Nature hit and an Arcane hit of the name
        # (1308131 and 1308132, 154 with variance 0.4), and no row states which one a cast deals.
        "Equip: Chance on harmful spellcast to deal 123 to 185 Nature or Arcane damage. Deals 3 "
        "times as much damage to Elves. (100ms cooldown)",
        # Totem of Elders 278963: its aura (1308939, ProcChance 100 on harmful spells) holds 1000
        # and 2000 ms, and no row states how a Flame Shock extended by part of a tick period
        # ticks. The engine has no damage over time a hit lengthens.
        "Equip: Fire Nova damage extends the duration of your Flame Shock on the target by 1 sec. "
        "Against Beasts, this duration is extended by an additional 2 sec.",
        # Bulwark of Lost Seasons 278216: its aura (1306676, ProcChance 100 on melee and ranged
        # hits taken) names no spell. The client has four hits of the name in three schools
        # (1306675 Fire, 1306677 Nature, 1306678 and 1306679 Shadow, each 57 with variances from 0
        # to 1.95), and no row states which season is which or which one is live.
        "Equip: Deals 1 to 113 damage whenever you block. Damage range and school change with the "
        "Season.",
        # Totem of The Undergrove 278440, refused on 11 and 12 December 2026: its equip spell
        # (1307208) is a dummy aura (4) of -500 on the wearer with no spell class mask, so no row
        # names the Shocks that wake it or the Stormstrike it shortens, and it acts on Undead only.
        "Equip: Shock casts against Undead reduce the remaining cooldown on Stormstrike by 0.5 "
        "sec.",
        # The Barrow Deeps' last drops, listed since 16 December 2026 (client 1.60.1.71427).
        # Riftbite 278665 (1309191: 70 Arcane, variance 0.33) and Buriza-Do Kyanon 278957 (1309005:
        # 54 Frost, variance 0.23, up to 3 targets) are chances on hit (ItemEffect trigger type 2)
        # with no SpellAuraOptions row and no chance in the tooltip, so no row states a rate.
        "Chance on hit: Deal 58 to 82 Arcane damage to the target. Deals 3 times as much damage "
        "if the target is casting.",
        "Chance on hit: Deal 48 to 60 Frost damage and slow movement speed by 40% for 5 sec. "
        "Strikes up to 2 additional nearby enemies, may strike the original target multiple times.",
        # Idol of Primal Attraction 278969: its aura (1309062) is a dummy of 1000 and 2000 ms, as
        # Totem of Elders' is, and no row states how a Rake extended by part of a tick period ticks.
        "Equip: Shred damage extends the duration of your Rake on the target by 1 sec. Against "
        "Demons, this duration is extended by an additional 2 sec.",
        # The other raid pieces of level 60 that Wowhead lists by 16 December 2026. Blackthorne Boots
        # 278501 (1306900): a crit aura for targets below 25% health, and a healer's targets have no
        # simulated health here.
        "Equip: Improves your chance to get a critical strike or heal by 6.0% against targets below "
        "25% Health.",
        # Warplate of Burden 278452 (1307760): a dummy aura for a full inventory, which no request states.
        "Equip: Increases Strength by 10 while carrying a full inventory.",
        # Idol of the Wild Court 278460 (1307400) and Libram of the Wild Sky 278278 (1306786): dummy
        # auras, as Totem of Elders' and Totem of The Undergrove's are. No row names the spells.
        "Equip: Wrath critical strikes extend the duration of your Insect Swarm on the target by 1 "
        "sec. Against Beasts, this duration is extended by an additional 2 sec.",
        "Equip: Judgement casts against Beasts reduce the remaining cooldown on Holy Strike by 1.0 "
        "sec.",
        # Amalgamation Splitter 280207 (Split 1308463), measured in EV-0299 (shared_items.rs).
        "Chance on hit: Split the target in two, inflicting 70 Shadow damage over 5 sec. Deals 3 "
        "times as much damage if applied while in front of the target.",
        # Taldramir 266153 (1277872): a wisp off healing spells at a chance no row or tooltip states.
        "Equip: Your healing spells have a chance to bestow a wisp onto your target which heals them "
        "for 720 health over 18 sec.",
    ]
]
# A use that is a stat buff, by item: the exact use line of the tooltip and the item effect the row
# carries for it, in the shape the reference rows hold a stat trinket's (Talisman of Ephemeral
# Power 18820). The buff, its stats and duration and the cooldowns are the client's rows; the
# engine registers the use from the row (forever_effect_items.rs, ON_USE_STAT_ITEMS). A tooltip
# whose line changes leaves the item out until both follow.
ON_USE_STATS = {
    # Heart of the Primeval: ItemEffect 234049 uses spell 1295233 with no cooldowns of its own, so
    # the spell's stand (SpellCooldowns 99612: 360000 ms, and 30000 ms on category 1141).
    # SpellEffect 1317148 and 1348726: 19 damage and 19 healing; SpellMisc 842632: 30 sec.
    274615: (
        "Use: Increases damage and healing done by magical spells and effects by up to 19 for "
        "30 sec. (6 Min Cooldown)",
        {
            "buff_id": 1295233,
            "buff_name": "Heart of the Primeval (1295233)",
            "effect_duration_ms": 30000,
            "scaling_options": {"0": {"stats": {"4": 19, "5": 19}}},
            "on_use": {"cooldown_ms": 360000, "category_id": 1141, "category_cooldown_ms": 30000},
        },
    ),
    # Lucky Shovelnose Tuft: ItemEffect 237439 uses Lucky Shovelnose Snout (1315844) on the item's
    # own cooldowns (300000 ms, and 15000 ms on category 2554). SpellEffect 1348362 is a dodge
    # percent aura (49) of 5 on the wearer; SpellMisc 862027 has DurationIndex 8, 15 sec. 5% is 60
    # Dodge rating, as the reference rows hold a dodge line (DODGE_RATING).
    280060: (
        "Use: Increases your chance to Dodge by 5% for 15 sec. (5 Min Cooldown)",
        {
            "buff_id": 1315844,
            "buff_name": "Lucky Shovelnose Snout (1315844)",
            "effect_duration_ms": 15000,
            "scaling_options": {"0": {"stats": {"28": 5 * DODGE_RATING}}},
            "on_use": {"cooldown_ms": 300000, "category_id": 2554, "category_cooldown_ms": 15000},
        },
    ),
    # Flamebreak Talisman: ItemEffect 236650 uses Flamebreak Talisman (1315878) on the item's own
    # cooldowns (300000 ms, and 30000 ms on category 1141; SpellCooldowns 101402 and
    # SpellCategories 188378 say the same). SpellEffect 1348442 is an Agility aura (29, stat 1) of
    # 33 on the wearer; SpellMisc 862061 has DurationIndex 9, 30 sec. The second effect, 1348471,
    # is the same aura of 33 again: "If there is an elemental nearby, gain an additional 33." No
    # client row states what counts as an elemental nearby (the two effects have the same target
    # and no condition), so the row carries the first 33 alone.
    280071: (
        "Use: Increase your agility by 33 for 30 sec. If there is an elemental nearby, gain an "
        "additional 33. (5 Min Cooldown)",
        {
            "buff_id": 1315878,
            "buff_name": "Flamebreak Talisman (1315878)",
            "effect_duration_ms": 30000,
            "scaling_options": {"0": {"stats": {"1": 33}}},
            "on_use": {"cooldown_ms": 300000, "category_id": 1141, "category_cooldown_ms": 30000},
        },
    ),
}
ON_USE_STAT_LINES = {line: item_id for item_id, (line, _) in ON_USE_STATS.items()}
# A crit or dodge line whose percentage is no whole rating (14 and 12 a percent), by line: the allowed items and the
# stats the row carries for it. Tunnelweb Pincer's 0.4% is 5.6 crit rating, which reads back as the
# 0.4% the tooltip states; the client's own rating is a whole number the tooltip rounds (5 shows as
# 0.4%, and so does 6) and its ItemSparse row is encrypted, so the stated figure is the one taken.
# Any other item with such a line stays left out ("fractional rating").
FRACTIONAL_RATING_LINES = {
    "Equip: Improves your chance to get a critical strike by 0.4%.": ({280085}, {21: 5.6}),
    # Spearfisher's Waders' 0.8% dodge: its ItemSparse row is encrypted too (Item row only in
    # 1.60.1.71037), and Wowhead Forever's gear planner states the unrounded figure, dodgepct
    # 0.8333 (21 November 2026), which is 10 dodge rating at 12 a percent.
    "Equip: Increases your chance to Dodge an attack by 0.8%.": ({287031}, {28: 10}),
    # December 16 Forever planner: critstrkpct 15/14 and dodgepct 13/12 both
    # display as 1.1% on these Tier 1 pieces. The two ratings differ.
    "Equip: Improves your chance to get a critical strike by 1.1%.": (
        {280450, 280455, 280898, 280904, 280912},
        {21: 15},
    ),
    "Equip: Increases your chance to Dodge an attack by 1.1%.": ({280986}, {28: 13}),
}
# A clause that doubles an equip line in a city or stronghold, where no fight is (Black Horn
# Necklace 279863): the line reads as its base amount. So does a line doubled in or on water
# (Stillwater Striders 278930), at night (Moonwoven Leggings 278203) or by day (Dawnbloom Bracers 278545): a fight here states no
# water and no time of day, so the item is worn at its base amount everywhere.
CITY_CLAUSE = re.compile(
    r" This effect is doubled (?:in Strongholds and Cities|while in or on Water|at Night|during the Day)\.$"
)


# The creature types an equip line names, by the request's MobType enum (proto.MobType).
CREATURE_TYPES = {
    "Beasts": "MobTypeBeast",
    "Demons": "MobTypeDemon",
    "Dragonkin": "MobTypeDragonkin",
    "Elementals": "MobTypeElemental",
    "Giants": "MobTypeGiant",
    "Humanoids": "MobTypeHumanoid",
    "Mechanicals": "MobTypeMechanical",
    "Undead": "MobTypeUndead",
}
# "Equip: +33 Attack Power against Undead." An attack power bonus against a creature type,
# applied while the target is of the type. The rows' field is named melee_attack_power_versus,
# but Forever's preparation gives it to melee and ranged attack power alike: the client's equip
# spells for this line carry A_MOD_MELEE_ATTACK_POWER_VERSUS (102) and
# A_MOD_RANGED_ATTACK_POWER_VERSUS (131) together (Seal of the Dawn's 23930, 1318938, 1319047),
# and bows, guns, crossbows and thrown weapons carry it. Only an on hit proc (Quel'Serrar's
# Sanctuary, 22850) and the Tier 1 set bonuses are aura 102 alone, melee attack power only.
VERSUS_LINE = re.compile(
    rf"Equip: \+{NUMBER} Attack Power against ({'|'.join(CREATURE_TYPES)})\.?", re.IGNORECASE
)
# "Equip: Increases damage done to Humanoids by magical spells and effects by up to 10." Spell
# damage against a creature type, as Mark of the Champion's against Undead and Demons, applied
# while the target is of the type.
VERSUS_SPELL_LINE = re.compile(
    rf"Equip: Increases damage done to ({'|'.join(CREATURE_TYPES)}) by magical spells and effects "
    rf"by up to {NUMBER}\.?",
    re.IGNORECASE,
)


def equip_stats(line):
    """The stats of an "Equip:" line that is a plain stat, or None."""
    text = re.sub(r"^Equip:\s*", "", line).rstrip(".").strip()
    for pattern, stats in EQUIP_STATS:
        if match := re.fullmatch(pattern, text, re.IGNORECASE):
            out = {}
            for stat, group, per_point in stats:
                value = float(match.group(group)) * per_point
                if abs(value - round(value)) > 1e-6:
                    raise Unreadable(f"fractional rating in {line!r}")
                out[stat] = out.get(stat, 0) + round(value)
            return out
    return None


def tooltip_lines(tooltip):
    """The visible text of a tooltip, one entry per line, with the data comments kept as text
    for the numbers this tool reads (<!--ilvl-->15 reads as the number alone), and the number
    of item effects the tooltip says the item has."""
    effects = re.search(r"<!--itemEffects:(\d+)-->", tooltip)
    # A rating inside an effect line sits in its own span: <span><!--rtg41-->60</span>.
    text = re.sub(r"<span>(?:<!--[^>]*?-->)?([\d.]+)</span>", r"\1", tooltip)
    # A stat the item does not have sits in a hidden span right after the damage per second
    # line, with no break between them (Eluvi'ana 276188: "+0 Agility").
    text = re.sub(r'<span style="display: none">.*?</span>', "", text, flags=re.DOTALL)
    text = re.sub(r"<!--[^>]*?-->", "", text)
    text = re.sub(r'<div class="whtt-sellprice">.*?</div>', "", text, flags=re.DOTALL)
    # Wowhead's notes on where the item drops ("Dropped by: Zul'Alai", "Drop Chance: 66.67%",
    # added to the tooltips during 8 to 9 November 2026) say nothing about the item.
    text = re.sub(
        r'<div class="whtt-extra whtt-(?:droppedby|dropchance)">.*?</div>', "", text, flags=re.DOTALL
    )
    text = re.sub(r"<br\s*/?>|</td>|</tr>|</th>|</span>|</table>|<div[^>]*>|</div>", "\n", text)
    text = re.sub(r"Binds when (?:picked up|equipped)|<(?:table|tr|td|th)[^>]*>", "\n", text)
    text = html.unescape(re.sub(r"<[^>]+>", "", text))
    lines = [line.strip() for line in text.split("\n") if line.strip()]
    return lines, int(effects.group(1)) if effects else 0


SET_BONUS_LINE = re.compile(r"^\((\d+)\) Set : .+$")


def without_client_set(lines):
    """The lines without the set block of a CLIENT_SETS or REFERENCE_SETS set, and that set's name (None for a
    tooltip with no such block). The block is the set's "<name> (0/N)" line, its N piece names
    and its "(N) Set : ..." bonus lines, which close the tooltip. A block of any other shape, or
    of a set that is not listed, stays for parse_tooltip to refuse as a set piece."""
    for index, line in enumerate(lines):
        match = re.fullmatch(r"(.+) \(0/(\d+)\)", line)
        if not match or match.group(1) not in {**CLIENT_SETS, **REFERENCE_SETS}:
            continue
        pieces = int(match.group(2))
        bonuses = lines[index + 1 + pieces :]
        if len(lines) < index + 1 + pieces or not bonuses:
            return lines, None
        if not all(SET_BONUS_LINE.fullmatch(bonus) for bonus in bonuses):
            return lines, None
        return lines[:index], match.group(1)
    return lines, None


THREAT_ITEMS = {
    "Equip: Decreases all threat generated by 4%.": 278299,
    "Equip: Decreases all threat generated by 2%.": 278929,
    "Equip: Increases all threat generated by 2%.": 279493,
    "Equip: Increases all threat generated by 1%.": 278540,
}


def parse_tooltip(response):
    """What a tooltip response says about an item, or Unreadable."""
    if response.get("missing") or "tooltip" not in response:
        raise Unreadable("no tooltip")
    name = response["name"]
    out = {"name": name, "quality": response.get("quality"), "stats": {}}
    lines, effects = tooltip_lines(response["tooltip"])
    if lines and lines[-1] == SEASON_OF_DISCOVERY_NOTE:
        # The note closes the tooltip, after any set block; row_for takes it for a listed item.
        lines = lines[:-1]
        out["season_of_discovery_note"] = True
    lines, set_name = without_client_set(lines)
    if set_name:
        out["set"] = set_name
    equip_lines = 0
    for line in lines:
        line = CITY_CLAUSE.sub("", line)
        if line in SLOT_WORDS and "slot" not in out:
            out["slot"] = line
            continue
        if line == name or line in TYPE_WORDS:
            continue
        if match := re.fullmatch(r"Item Level (\d+)", line):
            out["ilvl"] = int(match.group(1))
        elif match := re.fullmatch(r"(\d+) Armor", line):
            out["armor"] = int(match.group(1))
        elif match := re.fullmatch(r"(\d+) Block", line):
            out["block"] = int(match.group(1))
        elif match := re.fullmatch(r"(\d+)(?: - (\d+))? (?:[A-Z][a-z]+ )?Damage", line):
            out["damage"] = (int(match.group(1)), int(match.group(2) or match.group(1)))
        elif match := re.fullmatch(r"Speed (\d+\.\d+)", line):
            out["speed"] = float(match.group(1))
        elif re.fullmatch(r"\(\d+(\.\d+)? damage per second\)", line):
            pass
        elif re.fullmatch(r'"[^"]*"', line):
            pass
        elif line in ("Unique", "Unique-Equipped") or UNIQUE_GROUP.fullmatch(line):
            # Both are the row's unique flag (Emergency Field Cloak is Unique-Equipped).
            out["unique"] = True
        elif match := re.fullmatch(r"Classes: (.+)", line):
            out["classes"] = ["Class" + name.strip().replace(" ", "") for name in match.group(1).split(",")]
        elif re.fullmatch(r"Durability \d+ / \d+|Requires Level \d+|Max Stack: \d+", line):
            pass
        elif match := ALL_RESISTANCES_LINE.fullmatch(line):
            for stat in RESISTANCES:
                out["stats"][stat] = out["stats"].get(stat, 0) + int(match.group(1))
        elif match := STAT_LINE.match(line):
            stat = STAT_INDEX.get(match.group(3))
            if stat is None:
                raise Unreadable(f"unread line {line!r}")
            value = int(match.group(2)) * (-1 if match.group(1) == "-" else 1)
            out["stats"][stat] = out["stats"].get(stat, 0) + value
        elif match := REGEN_LINE.match(line):
            if match.group(2) == "mana":
                out["stats"][34] = out["stats"].get(34, 0) + int(match.group(1))
            else:
                out["health_per_five"] = out.get("health_per_five", 0) + int(match.group(1))
        elif SET_LINE.match(line):
            raise Unreadable("a set piece")
        elif match := re.fullmatch(r"Equip: Restores (\d+) Health per 5 sec in Swamp areas\.", line):
            equip_lines += 1
            out["area_health_per_five"] = {"AreaTypeSwamp": int(match.group(1))}
        elif match := re.fullmatch(r"Equip: Restores (\d+) Mana per 5 sec in Wasteland areas\.", line):
            equip_lines += 1
            area = out.setdefault("area_stats", {}).setdefault("AreaTypeWasteland", {})
            area[34] = area.get(34, 0) + int(match.group(1))
        elif line.endswith((" This effect is doubled in Snowy areas.", " This effect is doubled in Mountainous areas.")):
            base, _, terrain = line.partition(" This effect is doubled in ")
            stats = equip_stats(base)
            if stats is None:
                raise Unreadable(f"unread doubled area effect: {line!r}")
            equip_lines += 1
            area = out.setdefault("area_stats", {}).setdefault("AreaType" + terrain.split()[0], {})
            for stat, value in stats.items():
                out["stats"][stat] = out["stats"].get(stat, 0) + value
                area[stat] = area.get(stat, 0) + value
        elif match := re.fullmatch(r"Equip: (Strength|Agility|Stamina|Intellect|Spirit) increased by (\d+) in (Snowy|Haunted|Mountainous) areas\.", line):
            # Pauldrons of Shattered Summits 278915.
            equip_lines += 1
            area = out.setdefault("area_stats", {}).setdefault("AreaType" + match.group(3), {})
            stat = {"Strength": 0, "Agility": 1, "Stamina": 2, "Intellect": 3, "Spirit": 16}[match.group(1)]
            area[stat] = area.get(stat, 0) + int(match.group(2))
        elif line.endswith(STANDING_LINE):
            # Legwraps of Gathering Flame 278970: the row holds the line's own amounts, and the
            # doubling is an aura (gathering_flame in src/prepare/forever_items.rs).
            stats = equip_stats(line.removesuffix(STANDING_LINE))
            if stats is None:
                raise Unreadable(f"unread standing effect: {line!r}")
            equip_lines += 1
            for stat, value in stats.items():
                out["stats"][stat] = out["stats"].get(stat, 0) + value
        elif line.startswith("Equip:") and line.endswith((" while in Snowy areas.", " while in Haunted areas.", " while in Mountainous areas.")):
            base, _, terrain = line.rpartition(" while in ")
            stats = equip_stats(base)
            if stats is None:
                raise Unreadable(f"unread area effect: {line!r}")
            equip_lines += 1
            area_type = "AreaType" + terrain.split()[0]
            area = out.setdefault("area_stats", {}).setdefault(area_type, {})
            for stat, value in stats.items():
                area[stat] = area.get(stat, 0) + value
        elif match := re.fullmatch(r"Equip: \+(\d+) Attack Power\. In Haunted areas, gain an additional (\d+) Attack Power\.", line):
            equip_lines += 1
            for stat, value in equip_stats(f"Equip: +{match.group(1)} Attack Power.").items():
                out["stats"][stat] = out["stats"].get(stat, 0) + value
            extra = out.setdefault("area_stats", {}).setdefault("AreaTypeHaunted", {})
            for stat, value in equip_stats(f"Equip: +{match.group(2)} Attack Power.").items():
                extra[stat] = extra.get(stat, 0) + value
        elif line in THREAT_ITEMS:
            equip_lines += 1
            out["threat_item"] = THREAT_ITEMS[line]
        elif any(
            pattern.fullmatch(line)
            for pattern in NO_FIGHT_EFFECT + ENGINE_EFFECT + UNPRESSED_USE + UNSTATED_PROC
        ):
            equip_lines += 1
        elif line in ON_USE_STAT_LINES:
            equip_lines += 1
            out.setdefault("on_use_stats", []).append(ON_USE_STAT_LINES[line])
        elif line in FRACTIONAL_RATING_LINES:
            equip_lines += 1
            listed, ratings = FRACTIONAL_RATING_LINES[line]
            out.setdefault("fractional_rating", []).append(listed)
            for stat, value in ratings.items():
                out["stats"][stat] = out["stats"].get(stat, 0) + value
        elif match := re.fullmatch(rf"Equip: Increases your attack speed and casting speed by {NUMBER}%\.", line):
            equip_lines += 1
            pseudo = out.setdefault("pseudo", {})
            # PseudoStatMeleeHastePercent, RangedHastePercent and SpellHastePercent.
            for index in (20, 21, 22):
                pseudo[index] = pseudo.get(index, 0) + float(match.group(1))
        elif line in {"Equip: Increases Feral Combat +1.", "Equip: Increased Feral Combat +1."}:
            # Keep in sync with FERAL_COMBAT_SKILL_ITEMS. Other IDs need an engine handler.
            equip_lines += 1
            out["feral_skill"] = True
        elif match := SKILL_LINE.fullmatch(line):
            equip_lines += 1
            pseudo = out.setdefault("pseudo", {})
            index = WEAPON_SKILLS[match.group(1)]
            pseudo[index] = pseudo.get(index, 0) + int(match.group(2))
        elif match := VERSUS_SPELL_LINE.fullmatch(line):
            equip_lines += 1
            mob_type = CREATURE_TYPES[match.group(1).capitalize()]
            value = float(match.group(2))
            if value != round(value):
                raise Unreadable(f"fractional spell damage in {line!r}")
            versus = out.setdefault("versus_spell", {})
            versus[mob_type] = versus.get(mob_type, 0) + round(value)
        elif match := VERSUS_LINE.fullmatch(line):
            equip_lines += 1
            mob_type = CREATURE_TYPES[match.group(2).capitalize()]
            value = float(match.group(1))
            if value != round(value):
                raise Unreadable(f"fractional attack power in {line!r}")
            versus = out.setdefault("versus", {})
            versus[mob_type] = versus.get(mob_type, 0) + round(value)
        elif line.startswith("Equip:") and (stats := equip_stats(line)) is not None:
            equip_lines += 1
            for stat, value in stats.items():
                out["stats"][stat] = out["stats"].get(stat, 0) + value
        elif EFFECT_LINE.match(line):
            raise Unreadable(f"has an effect: {line!r}")
        elif line.startswith("Added in Season of Discovery"):
            raise Unreadable("a Season of Discovery item")
        else:
            raise Unreadable(f"unread line {line!r}")
    if effects and not equip_lines:
        raise Unreadable("has item effects the tooltip does not state")
    if "ilvl" not in out:
        raise Unreadable("no item level")
    return out


# The tooltip's slot word of each InventoryType this tool writes.
SLOT_WORD = {
    1: "Head", 2: "Neck", 3: "Shoulder", 5: "Chest", 6: "Waist", 7: "Legs", 8: "Feet",
    9: "Wrist", 10: "Hands", 11: "Finger", 12: "Trinket", 13: "One-Hand", 14: "Off Hand",
    15: "Ranged", 16: "Back", 17: "Two-Hand", 20: "Chest", 21: "Main Hand", 22: "Off Hand",
    23: "Held In Off-hand", 25: "Thrown", 26: "Ranged", 28: "Relic",
}  # fmt: skip


def row_for(item_id, sparse, item, response):
    """The items.jsonl row for a candidate, or Unreadable."""
    parsed = parse_tooltip(response)
    inventory = inventory_type(sparse, item)
    subclass = int(item["SubclassID"])
    if sparse is not None:
        if parsed["ilvl"] != int(sparse["ItemLevel"]):
            raise Unreadable(f"item level {parsed['ilvl']} differs from ItemLevel {sparse['ItemLevel']}")
        name = sparse["Display_lang"]
    else:
        # No ItemSparse row to check the tooltip against: its name passes the same filter, and
        # its slot is the Item row's.
        name = parsed["name"]
        if item_id not in REAL_ITEMS and JUNK_NAME.search(name):
            raise Unreadable("development name")
        if parsed.get("slot") != SLOT_WORD.get(inventory):
            raise Unreadable(f"slot {parsed.get('slot')!r} differs from InventoryType {inventory}")
    if "threat_item" in parsed and item_id != parsed["threat_item"]:
        raise Unreadable("threat modifier is not registered for this item")
    if parsed.get("feral_skill") and item_id not in (278477, 280016, 280988, 286616):
        raise Unreadable("Feral Combat skill is not registered for this item")
    row = {"id": item_id, "name": name}
    item_class = int(item["ClassID"])
    if item_class == QUEST_CLASS:
        # A worn quest item is an armor row of no armor type (subclass 0).
        if item_id not in WORN_QUEST_ITEMS or subclass != 0:
            raise Unreadable("a quest item that is not listed as worn")
        item_class = ARMOR_CLASS
    damage_expected = False
    set_fields = {}
    if parsed.get("set"):
        set_id = {**CLIENT_SETS, **REFERENCE_SETS}[parsed["set"]]
        set_fields = {"set_name": REFERENCE_SET_NAMES.get(parsed["set"], parsed["set"]), "set_id": set_id}
    if item_class == ARMOR_CLASS and subclass == 6:
        if inventory != 14:
            raise Unreadable(f"shield in slot {inventory}")
        row.update(type="ItemTypeWeapon", weapon_type="WeaponTypeShield", hand_type="HandTypeOffHand")
    elif item_class == ARMOR_CLASS and inventory == 23:
        row.update(type="ItemTypeWeapon", weapon_type="WeaponTypeOffHand", hand_type="HandTypeOffHand")
    elif int(item["ClassID"]) == QUEST_CLASS and inventory == QUEST_RANGED_SLOT:
        # A worn quest item of the ranged slot: no ranged weapon type, damage or speed.
        row["type"] = "ItemTypeRanged"
    elif item_class == ARMOR_CLASS and inventory == RELIC_SLOT:
        if subclass not in RELIC_TYPE:
            raise Unreadable(f"relic subclass {subclass}")
        row.update(type="ItemTypeRanged", ranged_weapon_type=RELIC_TYPE[subclass])
    elif item_class == ARMOR_CLASS:
        if inventory not in ITEM_TYPE:
            raise Unreadable(f"armor in slot {inventory}")
        row["type"] = ITEM_TYPE[inventory]
        if subclass in ARMOR_TYPE:
            row["armor_type"] = ARMOR_TYPE[subclass]
        elif subclass != 0:
            raise Unreadable(f"armor subclass {subclass}")
    elif inventory in (15, 25, 26):
        if subclass not in RANGED_TYPE:
            raise Unreadable(f"ranged subclass {subclass}")
        row.update(type="ItemTypeRanged", ranged_weapon_type=RANGED_TYPE[subclass])
        damage_expected = True
    else:
        if subclass not in WEAPON_TYPE or inventory not in HAND_TYPE:
            raise Unreadable(f"weapon subclass {subclass} in slot {inventory}")
        row.update(
            type="ItemTypeWeapon",
            weapon_type=WEAPON_TYPE[subclass],
            hand_type=HAND_TYPE[inventory],
        )
        damage_expected = True
    row.update(set_fields)
    option = {}
    if damage_expected:
        if "damage" not in parsed or "speed" not in parsed:
            raise Unreadable("weapon without damage or speed")
        if sparse is not None:
            delay = int(sparse["ItemDelay"]) / 1000
            if abs(delay - parsed["speed"]) > 0.006:
                raise Unreadable(f"speed {parsed['speed']} differs from ItemDelay {delay}")
        row["weapon_speed"] = parsed["speed"]
        option["weapon_damage_min"], option["weapon_damage_max"] = parsed["damage"]
    elif "damage" in parsed or "speed" in parsed:
        raise Unreadable("damage on an item that is not a weapon")
    stats = dict(parsed["stats"])
    if parsed.get("armor"):
        stats[STAT_ARMOR] = parsed["armor"]
    if parsed.get("block"):
        stats[STAT_BLOCK_VALUE] = parsed["block"]
    if stats:
        option["stats"] = {str(key): stats[key] for key in sorted(stats)}
    option["ilvl"] = parsed["ilvl"]
    if "area_stats" in parsed:
        option["area_stats"] = [
            {"area_type": area, "stats": {str(k): v for k, v in sorted(stats.items())}}
            for area, stats in sorted(parsed["area_stats"].items())
        ]
    row["scaling_options"] = {"0": option}
    if parsed.get("season_of_discovery_note") and item_id not in WORN_SEASON_OF_DISCOVERY_ITEMS:
        raise Unreadable("a Season of Discovery item")
    allowed = parsed.get("fractional_rating", [])
    if allowed and (len(allowed) != 1 or item_id not in allowed[0]):
        raise Unreadable("a fractional rating line listed for another item")
    if parsed.get("on_use_stats"):
        # The use line is the listed item's own, not one another item happens to share.
        if parsed["on_use_stats"] != [item_id]:
            raise Unreadable("a stat use line listed for another item")
        row["item_effects"] = [ON_USE_STATS[item_id][1]]
    if parsed.get("unique"):
        row["unique"] = True
    if parsed.get("pseudo"):
        pseudo = [0] * PSEUDO_STATS_LEN
        for index, value in parsed["pseudo"].items():
            pseudo[index] = value
        row["pseudo_stats"] = pseudo
    if parsed.get("classes"):
        row["class_allowlist"] = parsed["classes"]
    return row


def bonus_row(item_id, name, parsed):
    """An item's supplemental equipped bonuses that the base stat array cannot represent."""
    if parsed.get("feral_skill") and item_id not in (278477, 280016, 280988, 286616):
        raise Unreadable("Feral Combat skill is not registered for this item")
    row = {"id": item_id, "name": name}
    if area_health := parsed.get("area_health_per_five"):
        row["area_health_per_five"] = area_health
    if health := parsed.get("health_per_five"):
        row["health_per_five"] = health
    for key, field in (("versus", "melee_attack_power_versus"), ("versus_spell", "spell_damage_versus")):
        if parsed.get(key):
            row[field] = dict(sorted(parsed[key].items()))
    return row if len(row) > 2 else None


def reason_kind(reason):
    """A left out item's reason without the line or numbers it names, to count them by."""
    return re.sub(r"\d+", "N", reason.split(": '")[0].split(' \'')[0].split(' "')[0])


def plain_numbers(value):
    """A value with whole floats as integers, as items.jsonl writes them."""
    if isinstance(value, float) and value == int(value):
        return int(value)
    if isinstance(value, dict):
        return {key: plain_numbers(item) for key, item in value.items()}
    if isinstance(value, list):
        return [plain_numbers(item) for item in value]
    return value


def dump_row(row):
    return json.dumps(plain_numbers(row), separators=(",", ":"), ensure_ascii=False)


def build(tables, cache, report=None):
    """Write OUT from the cache; returns (rows, left_out) with left_out as {id: (name, reason)}."""
    taken, _ = candidates(tables)
    rows, bonuses, left_out = [], [], {}
    for item_id, sparse, item in taken:
        path = cache_path(cache, item_id)
        listed = sparse["Display_lang"] if sparse is not None else ""
        if not path.exists():
            left_out[item_id] = (listed, "tooltip not fetched")
            continue
        response = json.loads(path.read_text())
        try:
            row = row_for(item_id, sparse, item, response)
        except Unreadable as err:
            left_out[item_id] = (listed or response.get("name", ""), str(err))
            continue
        rows.append(row)
        if bonus := bonus_row(item_id, row["name"], parse_tooltip(response)):
            bonuses.append(bonus)
    OUT.write_text("".join(dump_row(row) + "\n" for row in rows))
    BONUSES.write_text("".join(dump_row(row) + "\n" for row in bonuses))
    if report:
        Path(report).write_text(
            "".join(f"{i}\t{n}\t{r}\n" for i, (n, r) in sorted(left_out.items()))
        )
    return rows, left_out


def add(tables, cache, ids):
    """Fetch the given candidates' tooltips and merge their rows into OUT and BONUSES, in id
    order, leaving every other row as it is. Returns (added rows, left out by id)."""
    Path(cache).mkdir(parents=True, exist_ok=True)
    taken, _ = candidates(tables)
    wanted = {candidate[0]: candidate for candidate in taken if candidate[0] in ids}
    missing = sorted(set(ids) - set(wanted))
    if missing:
        raise SystemExit(f"not candidates (known, not worn, or not weapon or armor): {missing}")
    for item_id in sorted(wanted):
        if not cache_path(cache, item_id).exists():
            cache_path(cache, item_id).write_text(fetch_tooltip(item_id))
            time.sleep(1.0)
    rows, bonuses, left_out = {}, {}, {}
    for item_id, (_, sparse, item) in sorted(wanted.items()):
        response = json.loads(cache_path(cache, item_id).read_text())
        try:
            row = row_for(item_id, sparse, item, response)
        except Unreadable as err:
            left_out[item_id] = str(err)
            continue
        rows[item_id] = row
        if bonus := bonus_row(item_id, row["name"], parse_tooltip(response)):
            bonuses[item_id] = bonus
    for path, added in ((OUT, rows), (BONUSES, bonuses)):
        kept = {}
        if path.exists():
            kept = {json.loads(line)["id"]: json.loads(line) for line in path.read_text().splitlines()}
        kept.update(added)
        path.write_text("".join(dump_row(kept[key]) + "\n" for key in sorted(kept)))
    return rows, left_out


ROW_KEYS = {
    "id", "name", "type", "armor_type", "weapon_type", "hand_type", "ranged_weapon_type",
    "weapon_speed", "set_name", "set_id", "scaling_options", "item_effects", "unique", "pseudo_stats",
    "class_allowlist",
}  # fmt: skip


def check():
    """Offline audit of OUT: sorted unique ids, none that items.jsonl holds, only the keys the
    generator writes, and every line exactly as dump_row writes it."""
    known = known_ids()
    previous = 0
    count = 0
    for number, line in enumerate(OUT.read_text().splitlines(), 1):
        row = json.loads(line)
        problems = []
        if not line.startswith('{"id":'):
            problems.append("does not start with its id")
        if row["id"] <= previous:
            problems.append("is not in increasing id order")
        if row["id"] in known:
            problems.append("is an id items.jsonl holds")
        if set(row) - ROW_KEYS:
            problems.append(f"has keys {sorted(set(row) - ROW_KEYS)}")
        if dump_row(row) != line:
            problems.append("is not written as dump_row writes it")
        if problems:
            raise ValueError(f"{OUT.name} line {number} (item {row['id']}): " + ", ".join(problems))
        previous = row["id"]
        count += 1
    ids = set()
    for line in OUT.read_text().splitlines():
        ids.add(json.loads(line)["id"])
    previous = 0
    for number, line in enumerate(BONUSES.read_text().splitlines(), 1):
        row = json.loads(line)
        problems = []
        if row["id"] <= previous:
            problems.append("is not in increasing id order")
        if row["id"] not in ids:
            problems.append(f"is not an item {OUT.name} holds")
        fields = set(row) - {"id", "name"}
        versus = {"melee_attack_power_versus", "spell_damage_versus"}
        if not fields or not fields <= versus | {"health_per_five", "area_health_per_five"}:
            problems.append("has no recognized bonus or has an unknown bonus field")
        if "health_per_five" in row and (type(row["health_per_five"]) is not int or row["health_per_five"] <= 0):
            problems.append("health_per_five must be a positive integer")
        if "area_health_per_five" in row:
            area_health = row["area_health_per_five"]
            if not isinstance(area_health, dict) or set(area_health) != {"AreaTypeSwamp"} or type(area_health["AreaTypeSwamp"]) is not int or area_health["AreaTypeSwamp"] <= 0:
                problems.append("invalid Swamp health regeneration")
        if any(not row[field] or not set(row[field]) <= set(CREATURE_TYPES.values()) for field in fields & versus):
            problems.append("names a creature type the tool does not write")
        if dump_row(row) != line:
            problems.append("is not written as dump_row writes it")
        if problems:
            raise ValueError(f"{BONUSES.name} line {number} (item {row['id']}): " + ", ".join(problems))
        previous = row["id"]
    return count


def main():
    parser = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    parser.add_argument("command", choices=["fetch", "build", "check", "add"])
    parser.add_argument("ids", nargs="*", type=int, help="the item ids add takes")
    parser.add_argument("--tables")
    parser.add_argument("--cache")
    parser.add_argument("--report")
    args = parser.parse_args()
    if args.command == "fetch":
        fetch(args.tables, args.cache)
    elif args.command == "add":
        rows, left_out = add(args.tables, args.cache, set(args.ids))
        print(f"{len(rows)} rows added, {len(left_out)} left out")
        for item_id, reason in sorted(left_out.items()):
            print(f"{item_id}\t{reason}")
    elif args.command == "build":
        rows, left_out = build(args.tables, args.cache, args.report)
        print(f"{len(rows)} rows, {len(left_out)} left out")
        kinds = {}
        for _, reason in left_out.values():
            kind = reason_kind(reason)
            kinds[kind] = kinds.get(kind, 0) + 1
        for kind, count in sorted(kinds.items(), key=lambda entry: -entry[1]):
            print(f"{count:6}  {kind}")
    else:
        print(f"{check()} rows ok")


if __name__ == "__main__":
    main()
