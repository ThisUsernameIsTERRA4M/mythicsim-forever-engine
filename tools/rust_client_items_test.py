import json
import re
import unittest

import rust_client_items as tool

WORN_CLOAK = {
    "name": "Worn Cloak",
    "quality": 0,
    "tooltip": (
        '<table><tr><td><!--nstart--><b class="q0">Worn Cloak</b><!--nend--><span class="q">'
        '<br>Item Level <!--ilvl-->15</span><!--bo--><!--ue--><table width="100%"><tr><td>Back'
        "</td></tr></table><!--rf--><span><!--amr-->13 Armor</span><!--ebstats--><!--e-->"
        "</td></tr></table><table><tr><td>Requires Level <!--rlvl-->10<br><!--rr-->"
        '<!--itemEffects:0--><div class="whtt-sellprice">Sell Price: <span class="moneycopper">'
        "88</span></div></td></tr></table>"
    ),
}
BASTARD_SWORD = {
    "name": "Crude Bastard Sword",
    "quality": 0,
    "tooltip": (
        '<table><tr><td><b class="q0">Crude Bastard Sword</b><span class="q"><br>Item Level '
        '<!--ilvl-->7</span><!--bo--><table width="100%"><tr><td>Two-Hand</td><th>'
        '<span class="q1">Sword</span></th></tr></table><!--rf--><table width="100%"><tr>\n'
        "<td><span><!--dmg-->7 - 12 Damage</span></td>\n<th>Speed <!--spd-->3.20</th>\n"
        "</tr></table><!--dps-->(2.97 damage per second)<br>Durability 35 / 35</td></tr></table>"
        "<table><tr><td>Requires Level <!--rlvl-->2<br><!--itemEffects:0--></td></tr></table>"
    ),
}
BUCKLER = {
    "name": "Worn Wooden Buckler",
    "quality": 1,
    "tooltip": (
        '<table><tr><td><b class="q1">Worn Wooden Buckler</b><span class="q"><br>Item Level '
        '<!--ilvl-->1</span><table width="100%"><tr><td>Off Hand</td><th><span class="q1">'
        "Shield</span></th></tr></table><span><!--amr-->10 Armor</span><br>1 Block"
        "<br>Durability 20 / 20</td></tr></table><table><tr><td><!--itemEffects:0-->"
        "</td></tr></table>"
    ),
}

# Berserker Shackles, a Forever item with no readable ItemSparse row (Wowhead, 8 November 2026).
SHACKLES = {
    "name": "Berserker Shackles",
    "quality": 3,
    "tooltip": (
        '<table><tr><td><!--nstart--><b class="q3">Berserker Shackles</b><!--nend--><!--ndstart-->'
        '<!--ndend--><span class="q"><br>Item Level <!--ilvl-->39</span><!--bo--><br>Binds when '
        'picked up<!--ue--><!--ue--><table width="100%"><tr><td>Wrist</td><th><!--scstart4:3-->'
        '<span class="q1">Mail</span><!--scend--></th></tr></table><!--rf--><span><!--amr-->109 '
        "Armor</span><br><span><!--stat4-->+7 Strength</span><!--ebstats--><!--egstats-->"
        "<!--eistats--><!--nameDescStats--><!--rs--><!--e--><!--ps--></td></tr></table><table><tr>"
        '<td>Requires Level <!--rlvl-->34<br><!--rr--><span class="q2">Equip: Increased Defense '
        "+<!--rtg12-->6.</span><!--itemEffects:1--><br><!--pvpEquip--><!--pvpEquip--><div "
        'class="whtt-sellprice">Sell Price: <span class="moneysilver">38</span> <span '
        'class="moneycopper">48</span></div></td></tr></table><!--i?274600:1:60:34-->'
    ),
}
# Ceremonial Mallet, a Forever item with no readable ItemSparse row and a creature type attack
# power line (Wowhead, 9 November 2026).
MALLET = {
    "name": "Ceremonial Mallet",
    "quality": 3,
    "tooltip": (
        '<table><tr><td><!--nstart--><b class="q3">Ceremonial Mallet</b><!--nend--><!--ndstart-->'
        '<!--ndend--><span class="q"><br>Item Level <!--ilvl-->42</span><!--bo--><br>Binds when '
        'picked up<!--ue--><!--ue--><table width="100%"><tr><td>Two-Hand</td><th><!--scstart2:5-->'
        '<span class="q1">Mace</span><!--scend--></th></tr></table><!--rf--><table width="100%">'
        "<tr>\n    <td><span><!--dmg-->107 - 161 Damage</span></td>\n    <th>Speed "
        "<!--spd-->3.60</th>\n</tr></table><!--dps-->(37.22 damage per second)<br><span>"
        "<!--stat7-->+15 Stamina</span><!--ebstats--><!--egstats--><!--eistats-->"
        "<!--nameDescStats--><!--rs--><!--e--><!--ps--><br>Durability 100 / 100</td></tr></table>"
        '<table><tr><td><!--rr--><span class="q2">Equip: +<!--rtg38-->22 Attack Power.</span><br>'
        '<span class="q2">Equip: +<!--rtg128-->33 Attack Power against Undead.</span>'
        "<!--itemEffects:1--><br><!--pvpEquip--><!--pvpEquip--></td></tr></table>"
    ),
}
# Serpentbane Crown and Bigger Rock on Bigger Stick, Forever items whose use and chance on hit the
# engine models by hand (Wowhead, 10 November 2026).
SERPENTBANE = {
    "name": "Serpentbane Crown",
    "quality": 3,
    "tooltip": (
        '<table><tr><td><!--nstart--><b class="q3">Serpentbane Crown</b><!--nend--><!--ndstart-->'
        '<!--ndend--><span class="q"><br>Item Level <!--ilvl-->42</span><!--bo--><br>Binds when '
        'picked up<!--ue--><!--ue--><table width="100%"><tr><td>Head</td><th><!--scstart4:3-->'
        '<span class="q1">Mail</span><!--scend--></th></tr></table><!--rf--><span><!--amr-->213 '
        "Armor</span><br><span><!--stat7-->+16 Stamina</span><!--ebstats--><!--egstats-->"
        "<!--eistats--><!--nameDescStats--><!--rs--><br>+8 Nature Resistance<!--e--><!--ps--><br>"
        "Durability 70 / 70</td></tr></table><table><tr><td>Requires Level <!--rlvl-->37<br>"
        '<!--rr--><!--useText:0:1--><span id="useText1" class="q2">Use: <!--useEffect:0:1--><a '
        'href="/forever/spell=1295039/serpentbane" class="q2">Inflict 89 to 112 Fire damage to '
        "your current target and an additional 225 damage over 10 sec. Inflicts 2 times as much "
        "damage to Beast and Serpentine targets.</a> (5 Min Cooldown)<!--useEffect:1--></span>"
        "<!--useText:1--><!--itemEffects:1--><br><!--pvpEquip--><!--pvpEquip--></td></tr></table>"
    ),
}
BIGGER_ROCK = {
    "name": "Bigger Rock on Bigger Stick",
    "quality": 3,
    "tooltip": (
        '<table><tr><td><!--nstart--><b class="q3">Bigger Rock on Bigger Stick</b><!--nend-->'
        '<!--ndstart--><!--ndend--><span class="q"><br>Item Level <!--ilvl-->47</span><!--bo-->'
        '<br>Binds when picked up<!--ue--><!--ue--><table width="100%"><tr><td>Two-Hand</td><th>'
        '<!--scstart2:5--><span class="q1">Mace</span><!--scend--></th></tr></table><!--rf-->'
        '<table width="100%"><tr>\n    <td><span><!--dmg-->112 - 168 Damage</span></td>\n    <th>'
        "Speed <!--spd-->3.40</th>\n</tr></table><!--dps-->(41.18 damage per second)<br><span>"
        "<!--stat4-->+14 Strength</span><!--ebstats--><!--egstats--><!--eistats-->"
        "<!--nameDescStats--><!--rs--><!--e--><!--ps--></td></tr></table><table><tr><td><!--rr-->"
        '<!--useText:0:1--><span id="useText1" class="q2">Chance on hit: <!--useEffect:0:1--><a '
        'href="/forever/spell=1306816/bigger-rock-to-the-face" class="q2">Bash the target in the '
        "face, causing 14 Physical damage every 2 sec for 20 sec.</a><!--useEffect:1--></span>"
        "<!--useText:1--><!--itemEffects:1--><br><span class=\"q\">&quot;That's more like it!&quot;"
        "</span><br><!--pvpEquip--><!--pvpEquip--></td></tr></table>"
    ),
}
# Gahz'ridian Detector, a head piece of the client's quest class with no armor and no stats
# (Wowhead, 11 November 2026).
DETECTOR = {
    "name": "Gahz'ridian Detector",
    "quality": 1,
    "tooltip": (
        '<table><tr><td><!--nstart--><b class="q1">Gahz\'ridian Detector</b><!--nend--><!--ndstart-->'
        '<!--ndend--><span class="q"><br>Item Level <!--ilvl-->1</span><!--bo--><br>Quest Item<br>'
        'Unique<!--ue--><!--ue--><table width="100%"><tr><td>Head</td></tr></table><!--rf-->'
        "<!--ebstats--><!--egstats--><!--eistats--><!--nameDescStats--><!--rs--><!--e--><!--ps-->"
        '</td></tr></table><table><tr><td><!--rr--><!--useText:0:1--><span id="useText1" '
        'class="q2">Equip: <!--useEffect:0:1--><a href="/forever/spell=11992/detect-gahzridian" '
        'class="q2">Nearby Gahz\'ridian appears on the minimap.</a><!--useEffect:1--></span>'
        "<!--useText:1--><!--itemEffects:1--><br><!--pvpEquip--><!--pvpEquip--></td></tr></table>"
    ),
}
# Goggles of Gem Hunting, a head piece of the client's quest class with no armor and no stats
# (Wowhead, 22 November 2026).
GOGGLES = {
    "name": "Goggles of Gem Hunting",
    "quality": 1,
    "tooltip": (
        '<table><tr><td><!--nstart--><b class="q1">Goggles of Gem Hunting</b><!--nend--><!--ndstart-->'
        '<!--ndend--><span class="q"><br>Item Level <!--ilvl-->1</span><!--bo--><br>Quest Item<br>'
        'Unique<!--ue--><!--ue--><table width="100%"><tr><td>Head</td></tr></table><!--rf-->'
        "<!--ebstats--><!--egstats--><!--eistats--><!--nameDescStats--><!--rs--><!--e--><!--ps-->"
        '</td></tr></table><table><tr><td><!--rr--><!--useText:0:1--><span id="useText1" '
        'class="q2">Equip: <!--useEffect:0:1--><a href="/forever/spell=4152/detect-elven-gems" '
        'class="q2">Nearby elven gems appear on the minimap.</a><!--useEffect:1--></span>'
        "<!--useText:1--><!--itemEffects:1--><br><!--pvpEquip--><!--pvpEquip--></td></tr></table>"
    ),
}
# Seed of Renewal, a trinket with no stats whose seed blooms only from a slain enemy's corpse
# (Wowhead, 23 November 2026).
SEED = {
    "name": "Seed of Renewal",
    "quality": 3,
    "tooltip": (
        "<table><tr><td><!--nstart--><b class=\"q3\">Seed of Renewal</b><!--nend--><!--ndstart--><!--"
        "ndend--><span class=\"q\"><br>Item Level <!--ilvl-->50</span><!--bo--><br>Binds when picked "
        "up<!--ue--><!--ue--><table width=\"100%\"><tr><td>Trinket</td><th><!--scstart4:-4--><span cl"
        "ass=\"q1\"></span><!--scend--></th></tr></table><!--rf--><!--ebstats--><!--egstats--><!--eis"
        "tats--><!--nameDescStats--><!--rs--><!--e--><!--ps--></td></tr></table><table><tr><td><!--"
        "rr--><!--useText:0:2--><span id=\"useText2\" class=\"q2\">Equip: <!--useEffect:0:2--><a href=\""
        "/forever/spell=443278/seed-of-renewal\" class=\"q2\">Chance to embed a seed into enemy humano"
        "ids, beasts, or dragonkin hit by your abilities or spells. If the creature is slain within"
        " 30 seconds of the seed being embedded, a Healing Blossom will grow from its corpse. (Proc"
        " chance: 40%, 2m cooldown)</a><!--useEffect:2--></span><!--useText:2--><!--itemEffects:1--"
        "><br><!--pvpEquip--><!--pvpEquip--></td></tr></table>"
    ),
}
# Toofbreaker, a Forever mace whose chance on hit the engine models by hand (Wowhead, 11 November
# 2026).
TOOFBREAKER = {
    "name": "Toofbreaker",
    "quality": 3,
    "tooltip": (
        '<table><tr><td><!--nstart--><b class="q3">Toofbreaker</b><!--nend--><!--ndstart-->'
        '<!--ndend--><span class="q"><br>Item Level <!--ilvl-->45</span><!--bo--><br>Binds '
        'when picked up<!--ue--><!--ue--><table width="100%"><tr><td>One-Hand</td><th><!--scstart2:4-->'
        '<span class="q1">Mace</span><!--scend--></th></tr></table><!--rf--><table width="100%">'
        '<tr>\n    <td><span><!--dmg-->40 - 75 Damage</span></td>\n    <th>Speed <!--spd-->'
        '1.90</th>\n</tr></table><!--dps-->(30.26 damage per second)<br><span><!--stat4-->'
        '+7 Strength</span><br><span><!--stat7-->+5 Stamina</span><!--ebstats--><!--egstats-->'
        '<!--eistats--><!--nameDescStats--><!--rs--><!--e--><!--ps--><br>Durability 90 / '
        '90</td></tr></table><table><tr><td>Requires Level <!--rlvl-->40<br><!--rr--><!--useText:0:1-->'
        '<span id="useText1" class="q2">Chance on hit: <!--useEffect:0:1--><a href="/forever/spell=1320269/toofbreak" '
        'class="q2">Bash the target, causing 42 Physical damage. Deals 2 times as much damage '
        'if the target is facing you.</a><!--useEffect:1--></span><!--useText:1--><!--itemEffects:1-->'
        '<br><!--pvpEquip--><!--pvpEquip--><div class="whtt-sellprice">Sell Price: <span '
        'class="moneygold">2</span> <span class="moneysilver">3</span> <span class="moneycopper">'
        '18</span></div><div class="whtt-extra whtt-droppedby">Dropped by: Bossman Toof</div>'
        '<div class="whtt-extra whtt-dropchance">Drop Chance: 20.00%</div></td></tr></table>'
    ),
}
# Dreadfrost Saber, a Forever sword whose equip line the engine models by hand (Wowhead, 10 November
# 2026).
DREADFROST = {
    "name": "Dreadfrost Saber",
    "quality": 3,
    "tooltip": (
        '<table><tr><td><!--nstart--><b class="q3">Dreadfrost Saber</b><!--nend--><!--ndstart-->'
        '<!--ndend--><span class="q"><br>Item Level <!--ilvl-->40</span><!--bo--><br>Binds when '
        'picked up<!--ue--><!--ue--><table width="100%"><tr><td>Main Hand</td><th>'
        '<!--scstart2:7--><span class="q1">Sword</span><!--scend--></th></tr></table><!--rf-->'
        '<table width="100%"><tr>\n    <td><span><!--dmg-->46 - 86 Damage</span></td>\n    <th>'
        "Speed <!--spd-->2.40</th>\n</tr></table><!--dps-->(27.50 damage per second)<br><span>"
        "<!--stat7-->+8 Stamina</span><!--ebstats--><!--egstats--><!--eistats-->"
        "<!--nameDescStats--><!--rs--><!--e--><!--ps--></td></tr></table><table><tr><td>Requires "
        'Level <!--rlvl-->35<br><!--rr--><!--useText:0:1--><span id="useText1" class="q2">Equip: '
        '<!--useEffect:0:1--><a href="/forever/spell=1294939/dreadfrost-saber" class="q2">Adds 1 '
        "Frost damage to your melee attacks.</a><!--useEffect:1--></span><!--useText:1-->"
        "<!--itemEffects:1--><br><!--pvpEquip--><!--pvpEquip--></td></tr></table>"
    ),
}
# Totem of Rage, a relic whose equip line the engine models by hand (Wowhead Forever, 11 November
# 2026).
TOTEM_OF_RAGE = {
    "name": "Totem of Rage",
    "quality": 3,
    "tooltip": (
        "<table><tr><td><!--nstart--><b class=\"q3\">Totem of Rage</b><!--nend--><!--ndstart-->"
        "<!--ndend--><span class=\"q\"><br>Item Level <!--ilvl-->57</span><!--bo--><br>Binds wh"
        "en picked up<!--ue--><!--ue--><table width=\"100%\"><tr><td>Relic</td><th><!--scstart4"
        ":9--><span class=\"q1\">Totem</span><!--scend--></th></tr></table><!--rf--><!--ebstats"
        "--><!--egstats--><!--eistats--><!--nameDescStats--><!--rs--><!--e--><!--ps--></td></"
        "tr></table><table><tr><td>Requires Level <!--rlvl-->52<br><!--rr--><!--useText:0:1--"
        "><span id=\"useText1\" class=\"q2\">Equip: <!--useEffect:0:1--><a href=\"/forever/spell=2"
        "7859/increased-shock-damage\" class=\"q2\">Increases the damage of your Shock spells by"
        " 2%.</a><!--useEffect:1--></span><!--useText:1--><!--itemEffects:1--><br><!--pvpEqui"
        "p--><!--pvpEquip--><div class=\"whtt-sellprice\">Sell Price: <span class=\"moneygold\">1"
        "</span> <span class=\"moneysilver\">27</span> <span class=\"moneycopper\">69</span></div"
        "><div class=\"whtt-extra whtt-droppedby\">Dropped by: Magmus</div><div class=\"whtt-ext"
        "ra whtt-dropchance\">Drop Chance: 7.95%</div></td></tr></table>"
    ),
}
# Maw of Min'loth, a Forever shield whose equip line the engine models by hand (Wowhead Forever, 11
# November 2026).
MAW_OF_MINLOTH = {
    "name": "Maw of Min'loth",
    "quality": 3,
    "tooltip": (
        "<table><tr><td><!--nstart--><b class=\"q3\">Maw of Min'loth</b><!--nend--><!--ndstart-"
        "-><!--ndend--><span class=\"q\"><br>Item Level <!--ilvl-->42</span><!--bo--><br>Binds "
        "when picked up<!--ue--><!--ue--><table width=\"100%\"><tr><td>Off Hand</td><th><!--scs"
        "tart4:6--><span class=\"q1\">Shield</span><!--scend--></th></tr></table><!--rf--><span"
        "><!--amr-->1287 Armor</span><br>22 Block<br><span><!--stat7-->+8 Stamina</span><!--e"
        "bstats--><!--egstats--><!--eistats--><!--nameDescStats--><!--rs--><!--e--><!--ps--><"
        "br>Durability 100 / 100</td></tr></table><table><tr><td>Requires Level <!--rlvl-->37"
        "<br><!--rr--><!--useText:0:1--><span id=\"useText1\" class=\"q2\">Equip: <!--useEffect:0"
        ":1--><a href=\"/forever/spell=1295064/maw-of-minloth\" class=\"q2\">When struck in melee"
        " combat, has a 10% chance of stealing 40 life from the target enemy. (Proc chance: 1"
        "0%, 3s cooldown)</a><!--useEffect:1--></span><!--useText:1--><!--itemEffects:1--><br"
        "><!--pvpEquip--><!--pvpEquip--><div class=\"whtt-sellprice\">Sell Price: <span class=\""
        "moneysilver\">99</span> <span class=\"moneycopper\">7</span></div><div class=\"whtt-extr"
        "a whtt-droppedby\">Dropped by: Min'loth the Serpent</div><div class=\"whtt-extra whtt-"
        "dropchance\">Drop Chance: 35.00%</div></td></tr></table>"
    ),
}
# Staff of Jordan's equip lines (Wowhead Forever), the reference row: {"20":15,"4":60,"5":60}.
JORDAN_EFFECTS = (
    '<span class="q2">Equip: Improves your chance to hit by 1.5%.</span><br><span class="q2">'
    "Equip: Increases damage and healing done by magical spells and effects by up to <span>"
    "<!--rtg41-->60</span>.</span><!--itemEffects:1-->"
)


def with_effects(response, effects):
    """A copy of a tooltip response with its effect lines replaced."""
    out = json.loads(json.dumps(response))
    out["tooltip"] = re.sub(
        r'<span class="q2">.*?<!--itemEffects:\d+-->', lambda _: effects, out["tooltip"]
    )
    return out


def sparse(inventory, level, delay=0):
    return {
        "Display_lang": "x",
        "InventoryType": str(inventory),
        "ItemLevel": str(level),
        "ItemDelay": str(delay),
    }


# Wowhead Forever tooltips of 12 November 2026.
HEART_OF_THE_PRIMEVAL = {
    "name": "Heart of the Primeval",
    "quality": 3,
    "tooltip": (
        '<table><tr><td><!--nstart--><b class="q3">Heart of the Primeval</b><!--nend--><!--nd'
        'start--><!--ndend--><span class="q"><br>Item Level <!--ilvl-->40</span><!--bo--><br>'
        'Binds when picked up<br>Unique-Equipped<!--ue--><!--ue--><table width="100%"><tr><td'
        '>Trinket</td><th><!--scstart4:-4--><span class="q1"></span><!--scend--></th></tr></t'
        'able><!--rf--><!--ebstats--><!--egstats--><!--eistats--><!--nameDescStats--><!--rs--'
        '>+18 Frost Resistance<!--e--><!--ps--></td></tr></table><table><tr><td>Requires Leve'
        'l <!--rlvl-->35<br><!--rr--><!--useText:0:2--><span id="useText2" class="q2">Use: <!'
        '--useEffect:0:2--><a href="/forever/spell=1295233/heart-of-the-primeval" class="q2">'
        'Increases damage and healing done by magical spells and effects by up to 19 for 30 s'
        'ec.</a> (6 Min Cooldown)<!--useEffect:2--></span><!--useText:2--><!--itemEffects:1--'
        '><br><!--pvpEquip--><!--pvpEquip--><div class="whtt-sellprice">Sell Price: <span cla'
        'ss="moneysilver">54</span> <span class="moneycopper">44</span></div><div class="whtt'
        '-extra whtt-droppedby">Dropped by: Primeval Elemental</div><div class="whtt-extra wh'
        'tt-dropchance">Drop Chance: 41.83%</div></td></tr></table>'
    ),
}

ZEALOT_PLATE = {
    "name": "Zealot Plate",
    "quality": 3,
    "tooltip": (
        '<table><tr><td><!--nstart--><b class="q3">Zealot Plate</b><!--nend--><!--ndstart--><'
        '!--ndend--><span class="q"><br>Item Level <!--ilvl-->48</span><!--bo--><br>Binds whe'
        'n picked up<!--ue--><!--ue--><table width="100%"><tr><td>Chest</td><th><!--scstart4:'
        '4--><span class="q1">Plate</span><!--scend--></th></tr></table><!--rf--><span><!--am'
        'r-->509 Armor</span><br><span><!--stat4-->+13 Strength</span><!--ebstats--><!--egsta'
        'ts--><!--eistats--><!--nameDescStats--><!--rs--><!--e--><!--ps--><br>Durability 135 '
        '/ 135</td></tr></table><table><tr><td>Requires Level <!--rlvl-->43<br><!--rr--><!--u'
        'seText:0:1--><span id="useText1" class="q2">Equip: <!--useEffect:0:1--><a href="/for'
        'ever/spell=1294668/proc-self-energize-88" class="q2">When struck in combat, has a ch'
        'ance to energize you for 66 to 110 mana. This effect cannot occur more than once eve'
        'ry 15 sec. (15s cooldown)</a><!--useEffect:1--></span><!--useText:1--><!--itemEffect'
        's:1--><br><!--pvpEquip--><!--pvpEquip--><div class="whtt-sellprice">Sell Price: <spa'
        'n class="moneygold">1</span> <span class="moneysilver">78</span> <span class="moneyc'
        'opper">34</span></div><div class="whtt-extra whtt-droppedby">Dropped by: Hydromancer'
        ' Velratha</div><div class="whtt-extra whtt-dropchance">Drop Chance: 31.79%</div></td'
        '></tr></table>'
    ),
}

GIRDLE_OF_EXTRACTED_ANSWERS = {
    "name": "Girdle of Extracted Answers",
    "quality": 3,
    "tooltip": (
        '<table><tr><td><!--nstart--><b class="q3">Girdle of Extracted Answers</b><!--nend-->'
        '<!--ndstart--><!--ndend--><span class="q"><br>Item Level <!--ilvl-->53</span><!--bo-'
        '-><br>Binds when picked up<!--ue--><!--ue--><table width="100%"><tr><td>Waist</td><t'
        'h><!--scstart4:4--><span class="q1">Plate</span><!--scend--></th></tr></table><!--rf'
        '--><span><!--amr-->313 Armor</span><br><span><!--stat4-->+12 Strength</span><br><spa'
        'n><!--stat7-->+15 Stamina</span><!--ebstats--><!--egstats--><!--eistats--><!--nameDe'
        'scStats--><!--rs--><!--e--><!--ps--></td></tr></table><table><tr><td>Requires Level '
        '<!--rlvl-->48<br><!--rr--><!--useText:0:1--><span id="useText1" class="q2">Equip: <!'
        '--useEffect:0:1--><a href="/forever/spell=1308777/shield-spike" class="q2">Deals 20 '
        'to 30 Physical damage every time you block.</a><!--useEffect:1--></span><!--useText:'
        '1--><!--itemEffects:1--><br><!--pvpEquip--><!--pvpEquip--><div class="whtt-sellprice'
        '">Sell Price: <span class="moneygold">1</span> <span class="moneysilver">13</span> <'
        'span class="moneycopper">34</span></div><div class="whtt-extra whtt-droppedby">Dropp'
        'ed by: The Questioner</div><div class="whtt-extra whtt-dropchance">Drop Chance: 27.2'
        '7%</div></td></tr></table>'
    ),
}

DEFIAS_ENFORCERS_MASK = {
    "name": "Defias Enforcer's Mask",
    "quality": 3,
    "tooltip": (
        '<table><tr><td><!--nstart--><b class="q3">Defias Enforcer\'s Mask</b><!--nend--><!--n'
        'dstart--><!--ndend--><span class="q"><br>Item Level <!--ilvl-->53</span><!--bo--><br'
        '>Binds when equipped<!--ue--><!--ue--><table width="100%"><tr><td>Head</td><th><!--s'
        'cstart4:2--><span class="q1">Leather</span><!--scend--></th></tr></table><!--rf--><s'
        'pan><!--amr-->124 Armor</span><br><span><!--stat7-->+20 Stamina</span><!--ebstats-->'
        '<!--egstats--><!--eistats--><!--nameDescStats--><!--rs--><!--e--><!--ps--></td></tr>'
        '</table><table><tr><td>Requires Level <!--rlvl-->48<br><!--rr--><span class="q2">Equ'
        'ip: Reduces chance to be Dodged or Parried by 1.0%.</span><br><span class="q2">Equip'
        ': +<!--rtg38-->30 Attack Power.</span><!--itemEffects:1--><br /><br /><span class="q'
        '"><a href="/forever/item-set=2136/defias-enforcers-garb" class="q">Defias Enforcer\'s'
        ' Garb</a> (0/5)</span><div class="q0 indent"><span><!--si287019--><a href="/forever/'
        'item=287019/defias-enforcers-mask">Defias Enforcer\'s Mask</a></span><br /><span><!--'
        'si276741--><a href="/forever/item=276741/defias-enforcers-shoulderpads">Defias Enfor'
        'cer\'s Shoulderpads</a></span><br /><span><!--si287020--><a href="/forever/item=28702'
        '0/defias-enforcers-chest">Defias Enforcer\'s Chest</a></span><br /><span><!--si276746'
        '--><a href="/forever/item=276746/defias-enforcers-legguards">Defias Enforcer\'s Leggu'
        'ards</a></span><br /><span><!--si287021--><a href="/forever/item=287021/defias-enfor'
        'cers-prowlers">Defias Enforcer\'s Prowlers</a></span></div><br /><span class="q0"><sp'
        'an>(2) Set : <a href="/forever/spell=1324673/increased-fire-resist-10">+10 Fire Resi'
        'stance.</a></span><br /><span>(3) Set : <a href="/forever/spell=1324674/increased-st'
        'amina-10">+15 Stamina.</a></span><br /><span>(4) Set : <a href="/forever/spell=13246'
        '75/increased-1h-sword">Increased Swords +1.</a></span><br /><span>(5) Set : <a href='
        '"/forever/spell=1324684/defias-juggernaut">Melee attacks have a chance to increase y'
        'our Critical Strike chance by 2% for 20 sec. This effect is doubled in swamps.</a></'
        'span></span><br><!--pvpEquip--><!--pvpEquip--><div class="whtt-sellprice">Sell Price'
        ': <span class="moneygold">1</span> <span class="moneysilver">24</span> <span class="'
        'moneycopper">99</span></div></td></tr></table><!--i?287019:1:60:48-->'
    ),
}

# Lucky Shovelnose Tuft, a trinket whose use is a dodge buff (Wowhead, 14 November 2026).
LUCKY_SHOVELNOSE_TUFT = {
    "name": "Lucky Shovelnose Tuft",
    "quality": 3,
    "tooltip": (
        "<table><tr><td><!--nstart--><b class=\"q3\">Lucky Shovelnose Tuft</b><!--nend--><!--nd"
        "start--><!--ndend--><span class=\"q\"><br>Item Level <!--ilvl-->60</span><!--bo--><br>"
        "Binds when picked up<br>Unique-Equipped<!--ue--><!--ue--><table width=\"100%\"><tr><td"
        ">Trinket</td><th><!--scstart4:-4--><span class=\"q1\"></span><!--scend--></th></tr></t"
        "able><!--rf--><span><!--stat4-->+11 Strength</span><br><span><!--stat6-->+11 Spirit<"
        "/span><!--ebstats--><!--egstats--><!--eistats--><!--nameDescStats--><!--rs--><!--e--"
        "><!--ps--></td></tr></table><table><tr><td>Requires Level <!--rlvl-->55<br><!--rr-->"
        "<!--useText:0:1--><span id=\"useText1\" class=\"q2\">Use: <!--useEffect:0:1--><a href=\"/"
        "forever/spell=1315844/lucky-shovelnose-snout\" class=\"q2\">Increases your chance to Do"
        "dge by 5% for 15 sec.</a> (5 Min Cooldown)<!--useEffect:1--></span><!--useText:1--><"
        "!--itemEffects:1--><br><!--pvpEquip--><!--pvpEquip--></td></tr></table>"
    ),
}
# Flamebreak Talisman, a trinket whose use is an Agility buff with a conditional second half
# (Wowhead, 14 November 2026).
FLAMEBREAK_TALISMAN = {
    "name": "Flamebreak Talisman",
    "quality": 3,
    "tooltip": (
        "<table><tr><td><!--nstart--><b class=\"q3\">Flamebreak Talisman</b><!--nend--><!--ndst"
        "art--><!--ndend--><span class=\"q\"><br>Item Level <!--ilvl-->61</span><!--bo--><br>Bi"
        "nds when picked up<br>Unique-Equipped<!--ue--><!--ue--><table width=\"100%\"><tr><td>T"
        "rinket</td><th><!--scstart4:-4--><span class=\"q1\"></span><!--scend--></th></tr></tab"
        "le><!--rf--><!--ebstats--><!--egstats--><!--eistats--><!--nameDescStats--><!--rs-->+"
        "17 Fire Resistance<!--e--><!--ps--></td></tr></table><table><tr><td>Requires Level <"
        "!--rlvl-->56<br><!--rr--><!--useText:0:1--><span id=\"useText1\" class=\"q2\">Use: <!--u"
        "seEffect:0:1--><a href=\"/forever/spell=1315878/flamebreak-talisman\" class=\"q2\">Incre"
        "ase your agility by 33 for 30 sec. If there is an elemental nearby, gain an addition"
        "al 33.</a> (5 Min Cooldown)<!--useEffect:1--></span><!--useText:1--><!--itemEffects:"
        "1--><br><!--pvpEquip--><!--pvpEquip--></td></tr></table>"
    ),
}
# Tunnelweb Pincer, a dagger whose crit line is no whole rating (Wowhead, 14 November 2026).
TUNNELWEB_PINCER = {
    "name": "Tunnelweb Pincer",
    "quality": 3,
    "tooltip": (
        "<table><tr><td><!--nstart--><b class=\"q3\">Tunnelweb Pincer</b><!--nend--><!--ndstart"
        "--><!--ndend--><span class=\"q\"><br>Item Level <!--ilvl-->57</span><!--bo--><br>Binds"
        " when picked up<!--ue--><!--ue--><table width=\"100%\"><tr><td>One-Hand</td><th><!--sc"
        "start2:15--><span class=\"q1\">Dagger</span><!--scend--></th></tr></table><!--rf--><ta"
        "ble width=\"100%\"><tr>\n    <td><span><!--dmg-->42 - 78 Damage</span></td>\n    <th>Spe"
        "ed <!--spd-->1.60</th>\n</tr></table><!--dps-->(37.50 damage per second)<br><span><!-"
        "-stat3-->+7 Agility</span><br><span><!--stat7-->+8 Stamina</span><!--ebstats--><!--e"
        "gstats--><!--eistats--><!--nameDescStats--><!--rs--><!--e--><!--ps--></td></tr></tab"
        "le><table><tr><td>Requires Level <!--rlvl-->52<br><!--rr--><span class=\"q2\">Equip: I"
        "mproves your chance to get a critical strike by 0.4%.</span><!--itemEffects:1--><br>"
        "<!--pvpEquip--><!--pvpEquip--></td></tr></table><!--i?280085:1:60:52-->"
    ),
}
# Egan's Blaster, a quest item of the ranged slot with no damage or speed (Wowhead, 14 November
# 2026).
EGANS_BLASTER = {
    "name": "Egan's Blaster",
    "quality": 1,
    "tooltip": (
        "<table><tr><td><!--nstart--><b class=\"q1\">Egan's Blaster</b><!--nend--><!--ndstart--"
        "><!--ndend--><span class=\"q\"><br>Item Level <!--ilvl-->1</span><!--bo--><br>Quest It"
        "em<br>Unique<!--ue--><!--ue--><table width=\"100%\"><tr><td>Ranged</td></tr></table><!"
        "--rf--><!--ebstats--><!--egstats--><!--eistats--><!--nameDescStats--><!--rs--><!--e-"
        "-><!--ps--></td></tr></table><table><tr><td><!--rr--><!--useText:0:1--><span id=\"use"
        "Text1\" class=\"q2\">Use: <!--useEffect:0:1--><a href=\"/forever/spell=17368/egans-blast"
        "er\" class=\"q2\">Use to free Spectral and Ghostly Citizens.</a><!--useEffect:1--></spa"
        "n><!--useText:1--><!--itemEffects:1--><br><!--pvpEquip--><!--pvpEquip--></td></tr></"
        "table>"
    ),
}

# Spearfisher's Waders, mail legs whose dodge line is no whole rating (Wowhead, 22 November 2026).
SPEARFISHERS_WADERS = {
    "name": "Spearfisher's Waders",
    "quality": 3,
    "tooltip": (
        "<table><tr><td><!--nstart--><b class=\"q3\">Spearfisher's Waders</b><!--nend--><!--ndstart"
        "--><!--ndend--><span class=\"q\"><br>Item Level <!--ilvl-->58</span><!--bo--><br>Binds whe"
        "n equipped<!--ue--><!--ue--><table width=\"100%\"><tr><td>Legs</td><th><!--scstart4:3--><s"
        "pan class=\"q1\">Mail</span><!--scend--></th></tr></table><!--rf--><span><!--amr-->301 Arm"
        "or</span><br><span><!--stat3-->+17 Agility</span><br><span><!--stat5-->+19 Intellect</sp"
        "an><!--ebstats--><!--egstats--><!--eistats--><!--nameDescStats--><!--rs--><!--e--><!--ps"
        "--><br>Durability 90 / 90</td></tr></table><table><tr><td>Requires Level <!--rlvl-->53<b"
        "r><!--rr--><span class=\"q2\">Equip: Increases your chance to Dodge an attack by 0.8%.</sp"
        "an><br><span class=\"q2\">Equip: Increased Fishing +<!--rtg117-->8.</span><!--itemEffects:"
        "1--><br><!--pvpEquip--><!--pvpEquip--><div class=\"whtt-sellprice\">Sell Price: <span clas"
        "s=\"moneygold\">2</span> <span class=\"moneysilver\">58</span> <span class=\"moneycopper\">93<"
        "/span></div></td></tr></table><!--i?287031:1:60:53-->"
    ),
}
# Soulforge Boots, a reissued Soulforge Armor piece whose tooltip closes with the Season of
# Discovery note (Wowhead, 22 November 2026).
SOULFORGE_BOOTS = {
    "name": "Soulforge Boots",
    "quality": 4,
    "tooltip": (
        "<table><tr><td><!--nstart--><b class=\"q4\">Soulforge Boots</b><!--nend--><!--ndstart--><!"
        "--ndend--><span class=\"q\"><br>Item Level <!--ilvl-->60</span><!--bo--><br>Binds when pic"
        "ked up<!--ue--><!--ue--><table width=\"100%\"><tr><td>Feet</td><th><!--scstart4:4--><span "
        "class=\"q1\">Plate</span><!--scend--></th></tr></table><!--rf--><span><!--amr-->470 Armor<"
        "/span><br><span><!--stat4-->+12 Strength</span><br><span><!--stat7-->+13 Stamina</span><"
        "br><span><!--stat5-->+12 Intellect</span><br><span><!--stat6-->+10 Spirit</span><!--ebst"
        "ats--><br><span class=\"q2\">Restores +<!--rtg43-->4 mana per 5 sec.</span><!--egstats--><"
        "!--eistats--><!--nameDescStats--><!--rs--><!--e--><!--ps--><div class=\"wowhead-tooltip-i"
        "tem-classes\">Classes: <a href=\"/forever/class=2/paladin\" class=\"c2\">Paladin</a></div></t"
        "d></tr></table><table><tr><td><!--rr--><span class=\"q2\">Equip: Increases damage and heal"
        "ing done by magical spells and effects by up to <span><!--rtg41-->12</span>.</span><!--i"
        "temEffects:1--><br /><br /><span class=\"q\"><a href=\"/forever/item-set=1673/soulforge-arm"
        "or\" class=\"q\">Soulforge Armor</a> (0/8)</span><div class=\"q0 indent\"><span><!--si226999:"
        "226974:226983:226991--><a href=\"/forever/item=226999/soulforge-boots\">Soulforge Boots</a"
        "></span><br /><span><!--si227000:226973:226984:226992--><a href=\"/forever/item=227000/so"
        "ulforge-chest\">Soulforge Chest</a></span><br /><span><!--si226998:226975:226982:226990--"
        "><a href=\"/forever/item=226998/soulforge-gloves\">Soulforge Gloves</a></span><br /><span>"
        "<!--si226997:226976:226981:226989--><a href=\"/forever/item=226997/soulforge-helm\">Soulfo"
        "rge Helm</a></span><br /><span><!--si226996:226972:226980:226988--><a href=\"/forever/ite"
        "m=226996/soulforge-legs\">Soulforge Legs</a></span><br /><span><!--si226995:226969:226979"
        ":226987--><a href=\"/forever/item=226995/soulforge-shoulders\">Soulforge Shoulders</a></sp"
        "an><br /><span><!--si226994:226971:226978:226986--><a href=\"/forever/item=226994/soulfor"
        "ge-waist\">Soulforge Waist</a></span><br /><span><!--si226993:226970:226977:226985--><a h"
        "ref=\"/forever/item=226993/soulforge-wrists\">Soulforge Wrists</a></span></div><br /><span"
        " class=\"q0\"><span>(2) Set : <a href=\"/forever/spell=18679/increased-all-resist-08\">+8 Al"
        "l Resistances.</a></span><br /><span>(3) Set : <a href=\"/forever/spell=18378/increased-m"
        "ana-regen\">Restores 8 mana per 5 sec.</a></span><br /><span>(4) Set : <a href=\"/forever/"
        "spell=450625/item-crusaders-wrath-proc-lightforge-armor\">Chance on melee autoattack and "
        "spellcast to increase your damage and healing done by magical spells and effects by up t"
        "o 65 for 10 sec.</a></span><br /><span>(5) Set : <a href=\"/forever/spell=1302716/rebuke\""
        ">When struck by a harmful spell, has a 7% chance of Silencing the caster for 3 sec. Can "
        "only occur once every 60 sec. (Proc chance: 7%, 1m cooldown)</a></span><br /><span>(6) S"
        "et : <a href=\"/forever/spell=14047/increase-spell-dam-23\">Increases damage and healing d"
        "one by magical spells and effects by up to 23.</a></span></span><br><!--pvpEquip--><!--p"
        "vpEquip--><div class=\"whtt-sellprice\">Sell Price: <span class=\"moneygold\">10</span></div"
        "><div class=\"whtt-seasonal\"><span class=\"q\">Added in Season of Discovery. May not be in "
        "WoW: Forever.</span></div></td></tr></table><!--i?226999:1:60:60-->"
    ),
}


def item(class_id, subclass):
    return {"ClassID": str(class_id), "SubclassID": str(subclass)}


# Live Wowhead Forever tooltips read 9 December 2026: a hidden "+0 Agility" span right after the
# damage per second line, the Feral Combat line in its "Increased" wording, and a neck that stacks.
ELUVIANA = {"name": "Eluvi'ana", "quality": 2, "tooltip": '<table><tr><td><!--nstart--><b class="q2">Eluvi\'ana</b><!--nend--><!--ndstart--><!--ndend--><span class="q"><br>Item Level <!--ilvl-->15</span><!--bo--><br>Binds when picked up<br>Unique<!--ue--><!--ue--><table width="100%"><tr><td>One-Hand</td><th><!--scstart2:7--><span class="q1">Sword</span><!--scend--></th></tr></table><!--rf--><table width="100%"><tr>\n    <td><span><!--dmg-->13 - 26 Damage</span></td>\n    <th>Speed <!--spd-->2.50</th>\n</tr></table><!--dps-->(7.80 damage per second)<!--br--><span style="display: none"><!--stat3-->+0 Agility</span><!--ebstats--><!--egstats--><!--eistats--><!--nameDescStats--><!--rs--><!--e--><!--ps--><br>Durability 50 / 50</td></tr></table><table><tr><td><!--rr--><!--itemEffects:0--><span class="q">&quot;The Night Dancer.&quot;</span><br><!--pvpEquip--><!--pvpEquip--></td></tr></table>'}
SPIDERCHITIN_WRAP = {"name": "Spiderchitin Wrap", "quality": 3, "tooltip": '<table><tr><td><!--nstart--><b class="q3">Spiderchitin Wrap</b><!--nend--><!--ndstart--><!--ndend--><span class="q"><br>Item Level <!--ilvl-->63</span><!--bo--><br>Binds when picked up<!--ue--><!--ue--><table width="100%"><tr><td>Chest</td><th><!--scstart4:2--><span class="q1">Leather</span><!--scend--></th></tr></table><!--rf--><span><!--amr-->176 Armor</span><br><span><!--stat4-->+18 Strength</span><br><span><!--stat7-->+24 Stamina</span><!--ebstats--><!--egstats--><!--eistats--><!--nameDescStats--><!--rs--><!--e--><!--ps--><br>Durability 100 / 100</td></tr></table><table><tr><td>Requires Level <!--rlvl-->58<br><!--rr--><!--useText:0:1--><span id="useText1" class="q2">Equip: <!--useEffect:0:1--><a href="/forever/spell=1320726/increased-feral-combat" class="q2">Increased Feral Combat +1.</a><!--useEffect:1--></span><!--useText:1--><!--itemEffects:1--><br><!--pvpEquip--><!--pvpEquip--><div class="whtt-sellprice">Sell Price: <span class="moneygold">3</span> <span class="moneycopper">63</span></div><div class="whtt-extra whtt-droppedby">Dropped by: Venomridge</div><div class="whtt-extra whtt-dropchance">Drop Chance: 29.06%</div></td></tr></table>'}
TARNISHED_NECKLACE = {"name": "Tarnished Silver Necklace", "quality": 0, "tooltip": '<table><tr><td><!--nstart--><b class="q0">Tarnished Silver Necklace</b><!--nend--><!--ndstart--><!--ndend--><span class="q"><br>Item Level <!--ilvl-->1</span><!--bo--><!--ue--><!--ue--><table width="100%"><tr><td>Neck</td><th><!--scstart4:-3--><span class="q1"></span><!--scend--></th></tr></table><!--rf--><!--ebstats--><!--egstats--><!--eistats--><!--nameDescStats--><!--rs--><!--e--><!--ps--></td></tr></table><table><tr><td><!--rr--><!--itemEffects:0--><!--pvpEquip--><!--pvpEquip--><div class="whtt-extra whtt-maxstack">Max Stack: 20</div><div class="whtt-sellprice">Sell Price: <span class="moneycopper">73</span></div></td></tr></table>'}


class ParseTests(unittest.TestCase):
    def test_hyjal_equip_stats_apply_only_in_their_named_area(self):
        for line, area, stats in [
            ("Restores 10 Mana per 5 sec in Wasteland areas.", "AreaTypeWasteland", {"34": 10}),
            ("Increases healing done by up to 18 and damage done by up to 6 for all magical spells and effects while in Haunted areas.", "AreaTypeHaunted", {"4": 18, "5": 6}),
            # Pauldrons of Shattered Summits 278915.
            ("Strength increased by 6 in Mountainous areas.", "AreaTypeMountainous", {"0": 6}),
        ]:
            with self.subTest(area=area):
                tooltip = {"name": "Fixture", "tooltip": f"Fixture<br>Item Level 65<br>Feet<br>Equip: {line}"}
                row = tool.row_for(1, None, {**item(4, 4), "InventoryType": "8"}, tooltip)
                option = row["scaling_options"]["0"]
                self.assertEqual(option["area_stats"], [{"area_type": area, "stats": stats}])
                self.assertNotIn("stats", option)

    def test_an_effect_doubled_for_a_standing_wearer_reads_at_its_own_amounts(self):
        # Legwraps of Gathering Flame 278970: the engine registers the doubling as an aura.
        line = (
            "Increases healing done by up to 44 and damage done by up to 15 for all magical spells and "
            "effects. When you have not moved for 5 sec, this effect is doubled."
        )
        tooltip = {"name": "Fixture", "tooltip": f"Fixture<br>Item Level 72<br>Legs<br>Equip: {line}"}
        row = tool.row_for(1, None, {**item(4, 1), "InventoryType": "7"}, tooltip)
        self.assertEqual(row["scaling_options"]["0"]["stats"], {"4": 44, "5": 15})

    def test_snowy_gear_has_one_copy_of_the_equip_stat_outside_the_area(self):
        for equip, stats in [
            ("Improves your chance to get a critical strike by 1.0%.", {"21": 14}),
            ("Increases damage and healing done by up to 21 for all magical spells and effects.", {"4": 21, "5": 21}),
        ]:
            with self.subTest(equip=equip):
                text = f"Fixture<br>Item Level 65<br>Feet<br>Equip: {equip} This effect is doubled in Snowy areas."
                row = tool.row_for(1, None, {**item(4, 4), "InventoryType": "8"}, {"name": "Fixture", "tooltip": text})
                option = row["scaling_options"]["0"]
                self.assertEqual(option["stats"], stats)
                self.assertEqual(option["area_stats"], [{"area_type": "AreaTypeSnowy", "stats": stats}])

    def test_cloak_has_cloth_armor_in_the_back_slot(self):
        row = tool.row_for(1733, {**sparse(16, 15), "Display_lang": "Worn Cloak"}, item(4, 1), WORN_CLOAK)
        self.assertEqual(
            tool.dump_row(row),
            '{"id":1733,"name":"Worn Cloak","type":"ItemTypeBack","armor_type":"ArmorTypeCloth",'
            '"scaling_options":{"0":{"stats":{"30":13},"ilvl":15}}}',
        )

    def test_two_hand_sword_has_damage_and_speed(self):
        row = tool.row_for(1412, sparse(17, 7, 3200), item(2, 8), BASTARD_SWORD)
        self.assertEqual(row["hand_type"], "HandTypeTwoHand")
        self.assertEqual(row["weapon_type"], "WeaponTypeSword")
        self.assertEqual(row["weapon_speed"], 3.2)
        self.assertEqual(row["scaling_options"]["0"]["weapon_damage_min"], 7)
        self.assertEqual(row["scaling_options"]["0"]["weapon_damage_max"], 12)

    def test_shield_has_armor_and_block_value(self):
        row = tool.row_for(876, sparse(14, 1), item(4, 6), BUCKLER)
        self.assertEqual(row["weapon_type"], "WeaponTypeShield")
        self.assertEqual(row["scaling_options"]["0"]["stats"], {"27": 1, "30": 10})

    def test_whole_numbers_are_written_without_a_fraction(self):
        self.assertEqual(tool.dump_row({"speed": 2.0, "other": 1.5}), '{"speed":2,"other":1.5}')

    def test_speed_must_agree_with_item_delay(self):
        with self.assertRaisesRegex(tool.Unreadable, "ItemDelay"):
            tool.row_for(1412, sparse(17, 7, 2800), item(2, 8), BASTARD_SWORD)

    def test_item_level_must_agree_with_the_table(self):
        with self.assertRaisesRegex(tool.Unreadable, "item level"):
            tool.row_for(1733, sparse(16, 14), item(4, 1), WORN_CLOAK)

    def test_an_effect_leaves_the_item_out(self):
        proc = json.loads(json.dumps(WORN_CLOAK))
        proc["tooltip"] = proc["tooltip"].replace("itemEffects:0", "itemEffects:1")
        with self.assertRaisesRegex(tool.Unreadable, "effects"):
            tool.row_for(1733, sparse(16, 15), item(4, 1), proc)

    def test_a_line_the_tool_does_not_read_leaves_the_item_out(self):
        odd = json.loads(json.dumps(WORN_CLOAK))
        odd["tooltip"] = odd["tooltip"].replace("<!--ebstats-->", "<br>Sturdy as a rock<!--ebstats-->")
        with self.assertRaisesRegex(tool.Unreadable, "unread line"):
            tool.row_for(1733, sparse(16, 15), item(4, 1), odd)

    def test_a_missing_tooltip_leaves_the_item_out(self):
        with self.assertRaisesRegex(tool.Unreadable, "no tooltip"):
            tool.row_for(1733, sparse(16, 15), item(4, 1), {"missing": True})

    def test_an_item_without_an_itemsparse_row_reads_from_its_tooltip(self):
        row = tool.row_for(274600, None, {**item(4, 3), "InventoryType": "9"}, SHACKLES)
        self.assertEqual(
            tool.dump_row(row),
            '{"id":274600,"name":"Berserker Shackles","type":"ItemTypeWrist",'
            '"armor_type":"ArmorTypeMail","scaling_options":{"0":{"stats":{"0":7,"25":6,"30":109},'
            '"ilvl":39}}}',
        )

    def test_where_the_item_drops_is_not_an_item_line(self):
        # The same tooltip on 9 November 2026, with Wowhead's drop notes after the sell price.
        notes = (
            '</div><div class="whtt-extra whtt-droppedby">Dropped by: Zul\'Alai</div>'
            '<div class="whtt-extra whtt-dropchance">Drop Chance: 66.67%</div></td>'
        )
        dropped = {**SHACKLES, "tooltip": SHACKLES["tooltip"].replace("</div></td>", notes, 1)}
        self.assertIn("Dropped by", dropped["tooltip"])
        shackles = {**item(4, 3), "InventoryType": "9"}
        self.assertEqual(
            tool.row_for(274600, None, shackles, dropped),
            tool.row_for(274600, None, shackles, SHACKLES),
        )

    def test_the_tooltip_must_name_the_item_rows_slot(self):
        with self.assertRaisesRegex(tool.Unreadable, "slot"):
            tool.row_for(274600, None, {**item(4, 3), "InventoryType": "10"}, SHACKLES)

    def test_an_item_without_an_itemsparse_row_passes_the_name_filter(self):
        test = {**SHACKLES, "name": "Test Shackles"}
        test["tooltip"] = test["tooltip"].replace("Berserker Shackles", "Test Shackles")
        with self.assertRaisesRegex(tool.Unreadable, "development name"):
            tool.row_for(274600, None, {**item(4, 3), "InventoryType": "9"}, test)

    def test_a_hidden_zero_stat_after_the_dps_line_is_not_read(self):
        parsed = tool.parse_tooltip(ELUVIANA)
        self.assertEqual(parsed["stats"], {})
        self.assertEqual(parsed["damage"], (13, 26))

    def test_feral_combat_reads_in_wowheads_increased_wording(self):
        parsed = tool.parse_tooltip(SPIDERCHITIN_WRAP)
        self.assertEqual(parsed["stats"], {0: 18, 2: 24})

    def test_a_stacking_neck_reads_as_no_stats(self):
        self.assertEqual(tool.parse_tooltip(TARNISHED_NECKLACE)["stats"], {})

    def test_equip_lines_read_as_the_reference_rows_hold_them(self):
        staff = tool.parse_tooltip(with_effects(SHACKLES, JORDAN_EFFECTS))
        self.assertEqual(staff["stats"], {0: 7, 4: 60, 5: 60, 20: 15})
        for line, stats in [
            ("Equip: +20 Attack Power.", {17: 20, 18: 20}),
            ("Equip: Improves your chance to get a critical strike by 1%.", {21: 14}),
            ("Equip: Improves your chance to hit with spells by 1%.", {12: 10}),
            ("Equip: Improves your chance to get a critical strike with spells by 2%.", {13: 28}),
            ("Equip: Restores 3 mana per 5 sec.", {34: 3}),
            ("Equip: Increases damage done by Holy spells and effects by up to 3.", {9: 3}),
            (
                "Equip: Increases healing done by up to 15 and damage done by up to 5 for all "
                "magical spells and effects.",
                {4: 15, 5: 5},
            ),
            ("Equip: Increases your chance to Dodge an attack by 1.0%.", {28: 12}),
            ("Equip: Increases your chance to Parry an attack by 1.0%.", {29: 15}),
        ]:
            self.assertEqual(tool.equip_stats(line), stats, line)

    def test_attack_power_against_a_creature_type_is_a_bonus_beside_the_row(self):
        mallet_item = {**item(2, 5), "InventoryType": "17"}
        row = tool.row_for(279885, None, mallet_item, MALLET)
        # The row holds the plain stats (Stamina 15, Attack Power 22 melee and ranged) and the
        # weapon.
        self.assertEqual(
            tool.dump_row(row),
            '{"id":279885,"name":"Ceremonial Mallet","type":"ItemTypeWeapon",'
            '"weapon_type":"WeaponTypeMace","hand_type":"HandTypeTwoHand","weapon_speed":3.6,'
            '"scaling_options":{"0":{"weapon_damage_min":107,"weapon_damage_max":161,'
            '"stats":{"2":15,"17":22,"18":22},"ilvl":42}}}',
        )
        parsed = tool.parse_tooltip(MALLET)
        self.assertEqual(parsed["versus"], {"MobTypeUndead": 33})
        self.assertEqual(
            tool.dump_row(tool.bonus_row(279885, row["name"], parsed)),
            '{"id":279885,"name":"Ceremonial Mallet","melee_attack_power_versus":{"MobTypeUndead":33}}',
        )

    def test_health_regeneration_survives_the_client_item_import(self):
        name = "Regent's Veil"
        html = WORN_CLOAK["tooltip"].replace(WORN_CLOAK["name"], name)
        html = html.replace("13 Armor", "50 Armor<br>Restores +15 health per 5 sec.")
        parsed = tool.parse_tooltip({**WORN_CLOAK, "name": name, "tooltip": html})
        self.assertEqual(tool.bonus_row(278550, name, parsed), {
            "id": 278550, "name": "Regent's Veil", "health_per_five": 15,
        })

    def test_an_item_without_a_creature_type_bonus_has_no_bonus_row(self):
        self.assertIsNone(tool.bonus_row(274600, "Berserker Shackles", tool.parse_tooltip(SHACKLES)))

    def test_each_creature_type_reads_as_the_request_names_it(self):
        for word, mob_type in [
            ("Beasts", "MobTypeBeast"),
            ("Demons", "MobTypeDemon"),
            ("Dragonkin", "MobTypeDragonkin"),
            ("Elementals", "MobTypeElemental"),
            ("Giants", "MobTypeGiant"),
            ("Humanoids", "MobTypeHumanoid"),
            ("Mechanicals", "MobTypeMechanical"),
            ("Undead", "MobTypeUndead"),
        ]:
            line = f'<span class="q2">Equip: +12 Attack Power against {word}.</span><!--itemEffects:1-->'
            parsed = tool.parse_tooltip(with_effects(SHACKLES, line))
            self.assertEqual(parsed["versus"], {mob_type: 12}, word)

    def test_a_creature_type_the_tool_does_not_know_leaves_the_item_out(self):
        line = '<span class="q2">Equip: +12 Attack Power against Aberrations.</span><!--itemEffects:1-->'
        with self.assertRaisesRegex(tool.Unreadable, "has an effect"):
            tool.parse_tooltip(with_effects(SHACKLES, line))

    def test_other_effect_lines_leave_the_item_out(self):
        for line in [
            "Equip: Immune to Disarm.",
            "Use: Restores 100 health.",
            "Chance on hit: Wounds the target for 20 damage.",
        ]:
            odd = with_effects(SHACKLES, f'<span class="q2">{line}</span><!--itemEffects:1-->')
            with self.assertRaisesRegex(tool.Unreadable, "has an effect"):
                tool.row_for(274600, None, {**item(4, 3), "InventoryType": "9"}, odd)

    def test_lines_with_no_fight_effect_are_left_out_of_the_row(self):
        shackles = {**item(4, 3), "InventoryType": "9"}
        # The Shackles without their Defense line, which with_effects replaces.
        plain = tool.row_for(274600, None, shackles, with_effects(SHACKLES, "<!--itemEffects:0-->"))
        for line in [
            "Equip: Increases mount speed by 7% in Desert areas.",
            "Equip: Increases movement speed while mounted by 5%. This effect does not stack with "
            "similar effects.",
            "Equip: Movement speed increased by 2% in Forest and Grassland areas.",
            "Equip: Restores 4 Mana per 5 sec in Forest and Grassland areas.",
            "Equip: Underwater Breath lasts 50% longer than normal.",
            "Equip: Increased Herbalism +4.",
            "Equip: Reduces the cast time of Disenchant by 25%.",
            "Equip: Reduces damage from falling.",
            "Equip: Increases your effective stealth detection level by 2.",
            "Equip: Reduces the hit chance of Fear effects against you by 2%.",
            "Chance on hit: Knocks down all nearby enemies for 3 sec.",
            "Use: Stuns target and yourself for 3 sec. Ogres are Stunned for 5 sec and refund 50% "
            "of the cooldown. (15 Min Cooldown)",
        ]:
            odd = with_effects(SHACKLES, f'<span class="q2">{line}</span><!--itemEffects:1-->')
            self.assertEqual(tool.row_for(274600, None, shackles, odd), plain, line)

    def test_a_worn_quest_item_is_an_armor_row_of_no_armor_type(self):
        # Item row 9978: class 12 (quest), subclass 0, InventoryType 1.
        quest = {**item(tool.QUEST_CLASS, 0), "InventoryType": "1"}
        sparse = {"Display_lang": "Gahz'ridian Detector", "ItemLevel": "1", "InventoryType": "1"}
        self.assertEqual(
            tool.dump_row(tool.row_for(9978, sparse, quest, DETECTOR)),
            '{"id":9978,"name":"Gahz\'ridian Detector","type":"ItemTypeHead",'
            '"scaling_options":{"0":{"ilvl":1}},"unique":true}',
        )
        # A quest item that is not listed as worn is no row.
        with self.assertRaisesRegex(tool.Unreadable, "not listed as worn"):
            tool.row_for(9979, sparse, quest, DETECTOR)
        # Item row 4491: class 12 (quest), subclass 0, InventoryType 1.
        goggles = {"Display_lang": "Goggles of Gem Hunting", "ItemLevel": "1", "InventoryType": "1"}
        self.assertEqual(
            tool.dump_row(tool.row_for(4491, goggles, quest, GOGGLES)),
            '{"id":4491,"name":"Goggles of Gem Hunting","type":"ItemTypeHead",'
            '"scaling_options":{"0":{"ilvl":1}},"unique":true}',
        )

    def test_a_use_or_chance_on_hit_the_engine_models_is_left_out_of_the_row(self):
        crown = tool.row_for(274609, None, {**item(4, 3), "InventoryType": "1"}, SERPENTBANE)
        self.assertEqual(
            tool.dump_row(crown),
            '{"id":274609,"name":"Serpentbane Crown","type":"ItemTypeHead","armor_type":'
            '"ArmorTypeMail","scaling_options":{"0":{"stats":{"2":16,"30":213,"38":8},"ilvl":42}}}',
        )
        rock = tool.row_for(279480, None, {**item(2, 5), "InventoryType": "17"}, BIGGER_ROCK)
        self.assertEqual(
            tool.dump_row(rock),
            '{"id":279480,"name":"Bigger Rock on Bigger Stick","type":"ItemTypeWeapon",'
            '"weapon_type":"WeaponTypeMace","hand_type":"HandTypeTwoHand","weapon_speed":3.4,'
            '"scaling_options":{"0":{"weapon_damage_min":112,"weapon_damage_max":168,'
            '"stats":{"0":14},"ilvl":47}}}',
        )
        self.assertIsNone(tool.bonus_row(279480, rock["name"], tool.parse_tooltip(BIGGER_ROCK)))

    def test_a_direct_chance_on_hit_the_engine_models_is_left_out_of_the_row(self):
        mace = tool.row_for(286430, None, {**item(2, 4), "InventoryType": "13"}, TOOFBREAKER)
        self.assertEqual(
            tool.dump_row(mace),
            '{"id":286430,"name":"Toofbreaker","type":"ItemTypeWeapon","weapon_type":'
            '"WeaponTypeMace","hand_type":"HandTypeOneHand","weapon_speed":1.9,'
            '"scaling_options":{"0":{"weapon_damage_min":40,"weapon_damage_max":75,'
            '"stats":{"0":7,"2":5},"ilvl":45}}}',
        )
        # Other numbers are another effect: the item stays out until the engine follows.
        odd = json.loads(json.dumps(TOOFBREAKER).replace("causing 42 Physical", "causing 50 Physical"))
        with self.assertRaisesRegex(tool.Unreadable, "has an effect"):
            tool.row_for(286430, None, {**item(2, 4), "InventoryType": "13"}, odd)

    def test_an_equip_line_the_engine_models_is_left_out_of_the_row(self):
        saber = tool.row_for(274603, None, {**item(2, 7), "InventoryType": "21"}, DREADFROST)
        self.assertEqual(
            tool.dump_row(saber),
            '{"id":274603,"name":"Dreadfrost Saber","type":"ItemTypeWeapon","weapon_type":'
            '"WeaponTypeSword","hand_type":"HandTypeMainHand","weapon_speed":2.4,'
            '"scaling_options":{"0":{"weapon_damage_min":46,"weapon_damage_max":86,'
            '"stats":{"2":8},"ilvl":40}}}',
        )
        self.assertIsNone(tool.bonus_row(274603, saber["name"], tool.parse_tooltip(DREADFROST)))

    def test_a_relic_is_a_ranged_slot_row_of_its_kind(self):
        # As the reference rows hold a relic (Totem of the Storm 23199). Totem of Rage has an
        # ItemSparse row, so the tooltip's "Relic" is only read past.
        totem = tool.row_for(
            22395, {"ItemLevel": "57", "Display_lang": "Totem of Rage", "InventoryType": "28"},
            item(4, 9), TOTEM_OF_RAGE,
        )  # fmt: skip
        self.assertEqual(
            tool.dump_row(totem),
            '{"id":22395,"name":"Totem of Rage","type":"ItemTypeRanged","ranged_weapon_type":'
            '"RangedWeaponTypeTotem","scaling_options":{"0":{"ilvl":57}}}',
        )
        with self.assertRaisesRegex(tool.Unreadable, "relic subclass 0"):
            tool.row_for(
                22395, {"ItemLevel": "57", "Display_lang": "Totem of Rage", "InventoryType": "28"},
                item(4, 0), TOTEM_OF_RAGE,
            )  # fmt: skip

    def test_a_struck_proc_the_engine_models_is_left_out_of_the_row(self):
        maw = tool.row_for(274608, None, {**item(4, 6), "InventoryType": "14"}, MAW_OF_MINLOTH)
        self.assertEqual(
            tool.dump_row(maw),
            '{"id":274608,"name":"Maw of Min\'loth","type":"ItemTypeWeapon","weapon_type":'
            '"WeaponTypeShield","hand_type":"HandTypeOffHand","scaling_options":{"0":{"stats":'
            '{"2":8,"27":22,"30":1287},"ilvl":42}}}',
        )

    def test_a_struck_effect_the_engine_refuses_is_left_out_of_the_row(self):
        # Zealot Plate's mana when struck and Girdle of Extracted Answers' damage on block: the
        # rows are the plain stats, and the engine refuses the character the effect can reach.
        plate = tool.row_for(274651, None, {**item(4, 4), "InventoryType": "5"}, ZEALOT_PLATE)
        self.assertEqual(
            tool.dump_row(plate),
            '{"id":274651,"name":"Zealot Plate","type":"ItemTypeChest","armor_type":'
            '"ArmorTypePlate","scaling_options":{"0":{"stats":{"0":13,"30":509},"ilvl":48}}}',
        )
        girdle = tool.row_for(
            276742, None, {**item(4, 4), "InventoryType": "6"}, GIRDLE_OF_EXTRACTED_ANSWERS
        )
        self.assertEqual(
            tool.dump_row(girdle),
            '{"id":276742,"name":"Girdle of Extracted Answers","type":"ItemTypeWaist",'
            '"armor_type":"ArmorTypePlate","scaling_options":{"0":{"stats":{"0":12,"2":15,'
            '"30":313},"ilvl":53}}}',
        )

    def test_a_stat_use_is_the_rows_item_effect(self):
        # As the reference rows hold a stat trinket's use (Talisman of Ephemeral Power 18820).
        heart = tool.row_for(274615, None, {**item(4, 0), "InventoryType": "12"}, HEART_OF_THE_PRIMEVAL)
        self.assertEqual(
            tool.dump_row(heart),
            '{"id":274615,"name":"Heart of the Primeval","type":"ItemTypeTrinket",'
            '"scaling_options":{"0":{"stats":{"37":18},"ilvl":40}},"item_effects":[{"buff_id":'
            '1295233,"buff_name":"Heart of the Primeval (1295233)","effect_duration_ms":30000,'
            '"scaling_options":{"0":{"stats":{"4":19,"5":19}}},"on_use":{"cooldown_ms":360000,'
            '"category_id":1141,"category_cooldown_ms":30000}}],"unique":true}',
        )
        # The same line on another item is not that item's listed use.
        with self.assertRaisesRegex(tool.Unreadable, "listed for another item"):
            tool.row_for(274616, None, {**item(4, 0), "InventoryType": "12"}, HEART_OF_THE_PRIMEVAL)

    def test_the_two_stat_use_trinkets_of_14_november_carry_their_use(self):
        trinket = {**item(4, 0), "InventoryType": "12"}
        # 5% Dodge is 60 Dodge rating, on the item effect's cooldowns (ItemEffect 237439).
        tuft = tool.row_for(280060, None, trinket, LUCKY_SHOVELNOSE_TUFT)
        self.assertEqual(
            tool.dump_row(tuft),
            '{"id":280060,"name":"Lucky Shovelnose Tuft","type":"ItemTypeTrinket",'
            '"scaling_options":{"0":{"stats":{"0":11,"16":11},"ilvl":60}},"item_effects":[{"buff_id":'
            '1315844,"buff_name":"Lucky Shovelnose Snout (1315844)","effect_duration_ms":15000,'
            '"scaling_options":{"0":{"stats":{"28":60}}},"on_use":{"cooldown_ms":300000,'
            '"category_id":2554,"category_cooldown_ms":15000}}],"unique":true}',
        )
        # The first 33 Agility alone: no row states when the second 33 applies.
        talisman = tool.row_for(280071, None, trinket, FLAMEBREAK_TALISMAN)
        self.assertEqual(
            tool.dump_row(talisman),
            '{"id":280071,"name":"Flamebreak Talisman","type":"ItemTypeTrinket",'
            '"scaling_options":{"0":{"stats":{"36":17},"ilvl":61}},"item_effects":[{"buff_id":'
            '1315878,"buff_name":"Flamebreak Talisman (1315878)","effect_duration_ms":30000,'
            '"scaling_options":{"0":{"stats":{"1":33}}},"on_use":{"cooldown_ms":300000,'
            '"category_id":1141,"category_cooldown_ms":30000}}],"unique":true}',
        )
        # A use line whose numbers change is no longer the listed line.
        changed = dict(FLAMEBREAK_TALISMAN)
        changed["tooltip"] = changed["tooltip"].replace("additional 33", "additional 34")
        self.assertNotEqual(changed["tooltip"], FLAMEBREAK_TALISMAN["tooltip"])
        with self.assertRaisesRegex(tool.Unreadable, "has an effect"):
            tool.row_for(280071, None, trinket, changed)

    def test_spearfishers_waders_dodge_line_is_read_for_their_item_alone(self):
        legs = {**item(4, 3), "InventoryType": "7"}
        row = tool.row_for(287031, None, legs, SPEARFISHERS_WADERS)
        self.assertEqual(
            tool.dump_row(row),
            '{"id":287031,"name":"Spearfisher\'s Waders","type":"ItemTypeLegs",'
            '"armor_type":"ArmorTypeMail","scaling_options":{"0":{"stats":{"1":17,"3":19,"28":10,'
            '"30":301},"ilvl":58}}}',
        )
        with self.assertRaisesRegex(tool.Unreadable, "listed for another item"):
            tool.row_for(287032, None, legs, SPEARFISHERS_WADERS)

    def test_a_listed_season_of_discovery_item_joins_its_reference_set(self):
        feet = {**item(4, 4), "InventoryType": "8"}
        boots = {**sparse(8, 60), "Display_lang": "Soulforge Boots"}
        row = tool.row_for(226999, boots, feet, SOULFORGE_BOOTS)
        self.assertEqual(
            tool.dump_row(row),
            '{"id":226999,"name":"Soulforge Boots","type":"ItemTypeFeet",'
            '"armor_type":"ArmorTypePlate","set_name":"Soulforge Armor","set_id":1673,'
            '"scaling_options":{"0":{"stats":{"0":12,"2":13,"3":12,"4":12,"5":12,"16":10,"30":470,'
            '"34":4},"ilvl":60}},"class_allowlist":["ClassPaladin"]}',
        )
        # Any item with the note that is not listed stays left out.
        with self.assertRaisesRegex(tool.Unreadable, "Season of Discovery"):
            tool.row_for(226901, boots, feet, SOULFORGE_BOOTS)
        self.assertEqual(
            tool.WORN_SEASON_OF_DISCOVERY_ITEMS, {226993, 226994, 226995, 226996, 226997, 226998, 226999, 227000}
        )

    def test_a_listed_fractional_crit_line_is_read_for_its_item_alone(self):
        dagger = {**item(2, 15), "InventoryType": "13"}
        # 0.4% is 5.6 crit rating, 14 a percent.
        pincer = tool.row_for(280085, None, dagger, TUNNELWEB_PINCER)
        self.assertEqual(
            tool.dump_row(pincer),
            '{"id":280085,"name":"Tunnelweb Pincer","type":"ItemTypeWeapon",'
            '"weapon_type":"WeaponTypeDagger","hand_type":"HandTypeOneHand","weapon_speed":1.6,'
            '"scaling_options":{"0":{"weapon_damage_min":42,"weapon_damage_max":78,'
            '"stats":{"1":7,"2":8,"21":5.6},"ilvl":57}}}',
        )
        with self.assertRaisesRegex(tool.Unreadable, "listed for another item"):
            tool.row_for(280086, None, dagger, TUNNELWEB_PINCER)
        # Any other fractional rating stays unread.
        other = dict(TUNNELWEB_PINCER)
        other["tooltip"] = other["tooltip"].replace("by 0.4%", "by 0.6%")
        with self.assertRaisesRegex(tool.Unreadable, "fractional rating"):
            tool.row_for(280085, None, dagger, other)

    def test_tier_one_ratings_use_the_planner_value_for_the_exact_piece(self):
        # Both planner percentages round to 1.1% on the December 16 Forever tooltips.
        crit = "Equip: Improves your chance to get a critical strike by 1.1%."
        dodge = "Equip: Increases your chance to Dodge an attack by 1.1%."

        def head(item_id, subclass, line):
            name = {280455: "Manaflare Crown", 280986: "Grovekeeper Headdress"}[item_id]
            armor = {1: "Cloth", 2: "Leather"}[subclass]
            tooltip = (
                f"{name}<br>Item Level 70<br>Head<br>{armor}<br>Requires Level 60<br>"
                f'<span class="q2">{line}</span><!--itemEffects:1-->'
            )
            return tool.row_for(
                item_id,
                None,
                {**item(4, subclass), "InventoryType": "1"},
                {"name": name, "quality": 4, "tooltip": tooltip},
            )["scaling_options"]["0"]["stats"]

        self.assertEqual(head(280455, 1, crit)["21"], 15)
        self.assertEqual(head(280986, 2, dodge)["28"], 13)
        with self.assertRaisesRegex(tool.Unreadable, "listed for another item"):
            head(280455, 1, dodge)
        with self.assertRaisesRegex(tool.Unreadable, "listed for another item"):
            head(280986, 2, crit)

    def test_a_worn_quest_item_of_the_ranged_slot_is_a_ranged_row_of_no_type(self):
        # Item row 13289: class 12 (quest), subclass 0, InventoryType 26.
        quest = {**item(tool.QUEST_CLASS, 0), "InventoryType": "26"}
        sparse = {"Display_lang": "Egan's Blaster", "ItemLevel": "1", "InventoryType": "26"}
        self.assertEqual(
            tool.dump_row(tool.row_for(13289, sparse, quest, EGANS_BLASTER)),
            '{"id":13289,"name":"Egan\'s Blaster","type":"ItemTypeRanged",'
            '"scaling_options":{"0":{"ilvl":1}},"unique":true}',
        )
        with self.assertRaisesRegex(tool.Unreadable, "not listed as worn"):
            tool.row_for(13290, sparse, quest, EGANS_BLASTER)

    def test_a_piece_of_the_second_client_set_reads_its_stats_and_set(self):
        mask = tool.row_for(287019, None, {**item(4, 2), "InventoryType": "1"}, DEFIAS_ENFORCERS_MASK)
        self.assertEqual(
            tool.dump_row(mask),
            '{"id":287019,"name":"Defias Enforcer\'s Mask","type":"ItemTypeHead","armor_type":'
            '"ArmorTypeLeather","set_name":"Defias Enforcer\'s Garb","set_id":2136,'
            '"scaling_options":{"0":{"stats":{"2":20,"17":30,"18":30,"24":10,"30":124},"ilvl":53}}}',
        )

    def test_a_modelled_line_with_other_numbers_leaves_the_item_out(self):
        # The engine states the use's numbers, so a tooltip that changes them waits for it.
        for response, old, new in [
            (SERPENTBANE, "89 to 112", "90 to 113"),
            (SERPENTBANE, "(5 Min Cooldown)", "(3 Min Cooldown)"),
            (BIGGER_ROCK, "14 Physical", "15 Physical"),
            (DREADFROST, "Adds 1 Frost", "Adds 2 Frost"),
            (TOTEM_OF_RAGE, "by 2%", "by 3%"),
            (MAW_OF_MINLOTH, "stealing 40 life", "stealing 50 life"),
            (MAW_OF_MINLOTH, "3s cooldown", "5s cooldown"),
            (ZEALOT_PLATE, "66 to 110 mana", "70 to 120 mana"),
            (GIRDLE_OF_EXTRACTED_ANSWERS, "20 to 30 Physical", "25 to 35 Physical"),
            (HEART_OF_THE_PRIMEVAL, "by up to 19 for", "by up to 25 for"),
            (HEART_OF_THE_PRIMEVAL, "(6 Min Cooldown)", "(2 Min Cooldown)"),
        ]:
            changed = {**response, "tooltip": response["tooltip"].replace(old, new)}
            self.assertNotEqual(changed["tooltip"], response["tooltip"])
            with self.assertRaisesRegex(tool.Unreadable, "has an effect"):
                tool.parse_tooltip(changed)

    def test_a_line_doubled_in_cities_reads_as_its_base_amount(self):
        line = (
            "Equip: Increases healing done by up to 11 and damage done by up to 4 for all magical "
            "spells and effects. This effect is doubled in Strongholds and Cities."
        )
        parsed = tool.parse_tooltip(
            with_effects(SHACKLES, f'<span class="q2">{line}</span><!--itemEffects:1-->')
        )
        self.assertEqual(parsed["stats"], {0: 7, 4: 11, 5: 4})

    def test_a_line_doubled_in_water_or_at_night_reads_as_its_base_amount(self):
        for line, stats in [
            (
                "Equip: Improves your chance to get a critical strike by 1.0%. This effect is "
                "doubled while in or on Water.",
                {0: 7, 21: 14},
            ),
            (
                "Equip: Increases healing done by up to 22 and damage done by up to 7 for all "
                "magical spells and effects. This effect is doubled at Night.",
                {0: 7, 4: 22, 5: 7},
            ),
        ]:
            with self.subTest(line=line):
                parsed = tool.parse_tooltip(
                    with_effects(SHACKLES, f'<span class="q2">{line}</span><!--itemEffects:1-->')
                )
                self.assertEqual(parsed["stats"], stats)
                self.assertNotIn("area_stats", parsed)

    def test_expertise_and_weapon_damage_read_as_the_reference_rows_hold_them(self):
        # Servomechanic Sledgehammer (1.0%: 10), Dwarven Tree Chopper (0.6%: 6), Might of
        # Cenarius (+4 Weapon Damage: 4 PhysicalDamage).
        for line, stats in [
            ("Equip: Reduces chance to be Dodged or Parried by 1.0%.", {24: 10}),
            ("Equip: Reduces chance to be Dodged or Parried by 0.6%.", {24: 6}),
            ("Equip: +4 Weapon Damage.", {40: 4}),
        ]:
            self.assertEqual(tool.equip_stats(line), stats, line)

    def test_a_weapon_skill_is_a_pseudo_stat(self):
        # Servomechanic Sledgehammer's "Increased Two-Handed Maces +1" is 1 at 35.
        lines = (
            '<span class="q2">Equip: Increased Two-Handed Maces +1.</span><br>'
            '<span class="q2">Equip: Increased Fist Weapons +2.</span><!--itemEffects:2-->'
        )
        row = tool.row_for(274600, None, {**item(4, 3), "InventoryType": "9"}, with_effects(SHACKLES, lines))
        self.assertEqual(len(row["pseudo_stats"]), 42)
        self.assertEqual(
            {index: value for index, value in enumerate(row["pseudo_stats"]) if value},
            {32: 2, 35: 1},
        )
        self.assertEqual(list(row)[-1], "pseudo_stats")

    def test_all_resistances_is_each_resistance(self):
        line = '+7 to All Resistances<br><span class="q2">Equip: Increased Defense +6.</span><!--itemEffects:1-->'
        parsed = tool.parse_tooltip(with_effects(SHACKLES, line))
        self.assertEqual(parsed["stats"], {0: 7, 25: 6, 35: 7, 36: 7, 37: 7, 38: 7, 39: 7})

    def test_spell_damage_against_a_creature_type_is_a_bonus_beside_the_row(self):
        line = (
            '<span class="q2">Equip: Increases damage done to Humanoids by magical spells and '
            'effects by up to 10.</span><!--itemEffects:1-->'
        )
        parsed = tool.parse_tooltip(with_effects(SHACKLES, line))
        self.assertEqual(parsed["versus_spell"], {"MobTypeHumanoid": 10})
        self.assertEqual(
            tool.dump_row(tool.bonus_row(279833, "Courier's Clasp", parsed)),
            '{"id":279833,"name":"Courier\'s Clasp","spell_damage_versus":{"MobTypeHumanoid":10}}',
        )

    def test_development_rows_are_not_items(self):
        for name in ["Deprecated Old Belt", "OLDRecruit's Belt", "Test Fire Sword", "Hidden Cloak (DNT)"]:
            self.assertTrue(tool.JUNK_NAME.search(name), name)
        for name in ["Worn Cloak", "Contested Sword", "Latest Boots"]:
            self.assertFalse(tool.JUNK_NAME.search(name), name)


class CommittedFileTests(unittest.TestCase):
    def test_a_listed_set_piece_carries_its_set_and_an_unlisted_one_is_left_out(self):
        lines = [
            "Krol'dok Warplate Chest", "Item Level 46", "Chest", "Plate", "490 Armor",
            "Krol'dok Battlegear (0/5)", "Helmet", "Pauldrons", "Chest", "Legplates", "Gauntlets",
            "(2) Set : +100 Armor.", "(3) Set : Increased Defense +5.",
        ]  # fmt: skip
        self.assertEqual(tool.without_client_set(lines), (lines[:5], "Krol'dok Battlegear"))
        other = [line.replace("Krol'dok Battlegear", "Garb of No Listed Set") for line in lines]
        self.assertEqual(tool.without_client_set(other), (other, None))
        # A block that does not close the tooltip with its bonus lines is not read.
        self.assertEqual(tool.without_client_set(lines + ["Use: Something."])[1], None)
        self.assertEqual(tool.without_client_set(lines[:8])[1], None)
        rows = {row["id"]: row for row in map(json.loads, tool.OUT.read_text().splitlines())}
        for item_id in (275005, 275006, 287012, 287013, 287014):
            self.assertEqual(rows[item_id]["set_name"], "Krol'dok Battlegear")
            self.assertEqual(rows[item_id]["set_id"], tool.CLIENT_SETS["Krol'dok Battlegear"])
        for item_id in (276741, 276746, 287019, 287020, 287021):
            self.assertEqual(rows[item_id]["set_name"], "Defias Enforcer's Garb")
            self.assertEqual(rows[item_id]["set_id"], tool.CLIENT_SETS["Defias Enforcer's Garb"])
        # Savage Gladiator Shoulders join the reference set The Gladiator.
        self.assertEqual(rows[277117]["set_name"], "The Gladiator")
        self.assertEqual(rows[277117]["set_id"], tool.REFERENCE_SETS["The Gladiator"])
        # The eight Soulforge Armor pieces of client 1.60.1.71139 join the reference set.
        for item_id in range(226993, 227001):
            self.assertEqual(rows[item_id]["set_name"], "Soulforge Armor")
            self.assertEqual(rows[item_id]["set_id"], tool.REFERENCE_SETS["Soulforge Armor"])
        # Every revealed Tier 1 set has exactly one client row per armor slot.
        for set_id in range(2098, 2116):
            members = [row for row in rows.values() if row.get("set_id") == set_id]
            self.assertCountEqual(
                [row["type"] for row in members],
                ["ItemTypeHead", "ItemTypeShoulder", "ItemTypeChest", "ItemTypeHands", "ItemTypeLegs", "ItemTypeFeet"],
            )
            for row in members:
                self.assertEqual(tool.REFERENCE_SETS[row["set_name"]], set_id)


    def test_a_real_item_with_a_development_name_is_taken(self):
        self.assertTrue(tool.JUNK_NAME.search("Old Leather Jacket"))
        self.assertIn(280505, tool.REAL_ITEMS)
        rows = {row["id"]: row for row in map(json.loads, tool.OUT.read_text().splitlines())}
        self.assertEqual(rows[280505]["name"], "Old Leather Jacket")
        self.assertEqual(
            rows[280505]["scaling_options"]["0"],
            {"stats": {"0": 15, "1": 2, "2": 2, "30": 109}, "ilvl": 39},
        )
        self.assertTrue(tool.JUNK_NAME.search("Old Greatsword"))
        self.assertIn(1513, tool.REAL_ITEMS)
        self.assertEqual(rows[1513]["name"], "Old Greatsword")
        self.assertEqual(rows[1513]["weapon_speed"], 3.6)
        self.assertEqual(
            rows[1513]["scaling_options"]["0"],
            {"weapon_damage_min": 16, "weapon_damage_max": 25, "ilvl": 14},
        )

    def test_file_passes_the_offline_audit(self):
        self.assertGreater(tool.check(), 300)

    def test_the_mallets_bonus_is_committed_with_its_row(self):
        with open(tool.OUT) as rows:
            mallet = next(json.loads(line) for line in rows if f'"id":{279885},' in line)
        self.assertEqual(mallet["scaling_options"]["0"]["stats"], {"2": 15, "17": 22, "18": 22})
        with open(tool.BONUSES) as rows:
            bonuses = {row["id"]: row for row in map(json.loads, rows)}
        self.assertEqual(
            bonuses[279885],
            {"id": 279885, "name": "Ceremonial Mallet", "melee_attack_power_versus": {"MobTypeUndead": 33}},
        )
        # Every bonus belongs to a committed row.
        with open(tool.OUT) as rows:
            ids = {json.loads(line)["id"] for line in rows}
        self.assertLessEqual(set(bonuses), ids)

    def test_a_proc_that_needs_a_slain_enemy_is_left_out_of_the_row(self):
        # Item row 219326: class 4 (armor), subclass 0, InventoryType 12; no ItemSparse row.
        seed = tool.row_for(219326, None, {**item(4, 0), "InventoryType": "12"}, SEED)
        self.assertEqual(
            tool.dump_row(seed),
            '{"id":219326,"name":"Seed of Renewal","type":"ItemTypeTrinket",'
            '"scaling_options":{"0":{"ilvl":50}}}',
        )
        # Another chance or cooldown is another line, which leaves the item out.
        other = {**SEED, "tooltip": SEED["tooltip"].replace("Proc chance: 40%", "Proc chance: 50%")}
        with self.assertRaisesRegex(tool.Unreadable, "has an effect"):
            tool.row_for(219326, None, {**item(4, 0), "InventoryType": "12"}, other)

    def test_the_modelled_effect_items_are_committed(self):
        with open(tool.OUT) as rows:
            ids = {json.loads(line)["id"] for line in rows}
        self.assertLessEqual({22395, 274603, 274608, 274609, 279480, 279852, 286430}, ids)
        # The stat use and the two struck effects of 12 November 2026.
        self.assertLessEqual({274615, 274651, 276742}, ids)
        # The two chance on hit weapons and the spell cast effect of 13 November 2026.
        self.assertLessEqual({274647, 286650, 287005}, ids)
        # The chance on hit weapon, the Feral Combat skill and the bleed condition of 13
        # November 2026.
        self.assertLessEqual({276419, 276743, 280016}, ids)
        # The trinket whose whelp use is never pressed, 13 November 2026.
        self.assertIn(276744, ids)
        # The two stat use trinkets and the second Feral Combat item of 14 November 2026.
        self.assertLessEqual({280060, 280071, 286616}, ids)
        # The raid drops players wore into refused sims on 10 December 2026.
        self.assertLessEqual(
            {228162, 228166, 278202, 278203, 278217, 278219, 278236, 278264, 278503, 278551,
             278661, 278930, 278939, 280206},
            ids,
        )  # fmt: skip
        # The raid drops players wore into refused sims on 11 and 12 December 2026.
        self.assertLessEqual(
            {278216, 278218, 278226, 278229, 278237, 278258, 278304, 278504, 278667, 278963},
            ids,
        )
        # The gear players wore into refused sims on 11 and 12 December 2026, after the above.
        self.assertLessEqual({278208, 278224, 278436, 278440, 278461, 278938}, ids)

    def test_the_worn_quest_item_is_committed(self):
        with open(tool.OUT) as rows:
            detector = next(json.loads(line) for line in rows if '"id":9978,' in line)
        self.assertEqual(detector["type"], "ItemTypeHead")
        self.assertNotIn("armor_type", detector)
        self.assertEqual(detector["scaling_options"], {"0": {"ilvl": 1}})
        with open(tool.OUT) as rows:
            blaster = next(json.loads(line) for line in rows if '"id":13289,' in line)
        self.assertEqual(blaster["type"], "ItemTypeRanged")
        self.assertNotIn("ranged_weapon_type", blaster)
        self.assertNotIn("weapon_speed", blaster)
        self.assertEqual(blaster["scaling_options"], {"0": {"ilvl": 1}})

    def test_existing_rows_are_written_as_the_database_writes_them(self):
        with open(tool.ITEMS) as rows:
            for _, line in zip(range(3000), rows):
                self.assertEqual(tool.dump_row(json.loads(line)), line.rstrip("\n"))


if __name__ == "__main__":
    unittest.main()
