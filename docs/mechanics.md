# Mechanics notes

How the engine models mechanics the Go reference never had, and where it departs from the
reference on purpose.

Mechanics the Go engine never had have no Go golden. They are checked against the game's own
numbers instead: the client spell rows, Wowhead Forever tooltips and logs, with focused tests
that pin the expected heal, cost or timing from those numbers. A request that reaches one runs
in Rust or is refused; it never falls back to Go, which would skip the spells it does not know.
The healer sims are the first: every Holy Paladin, Priest, Restoration Shaman and Restoration
Druid heal lands on a player who needs it, less the share real healers overheal (below), so
healing per second is what the healer's mana heals in a dungeon.

Where Rust departs from a mechanic the Go reference has, preparation follows Forever by default
and the reference with `Rules::GoReference` (`prepare --go-rules`), which every comparison with
the Go goldens and exporter uses. The departures:

- Pet hit, from Forever's developers on their tracker (22 October 2026): a Hunter's pet takes
  17/8 of its master's ranged hit as spell hit (Lightning Breath and the other magic pet hits),
  and a Warlock's demon takes 8/17 of its master's spell hit as melee hit, where the reference
  gives a Hunter pet no spell hit and a demon the whole spell hit.
- A Hunter's tamed pet, a fitted model from the client's creature table, Forever's pet sheets and
  level 30 beta logs (levels 11, 17 and 30; extrapolated to level 60). The pet's own attack power
  is 30% of the creature auto attack dps as attack power, 14 attack power a point of dps (4.2
  times the dps, 253.9 at level 60), with nothing from Strength; its weapon is the rest of that
  dps (the dps less that attack power over 14), 42.3 a second at level 60, a fifth either side;
  and it takes 10% of its owner's higher attack power, melee or ranged. The sheets of a level 11,
  a level 17 and a level 30 pet read 36, 61 and 103 own attack power, each the client's
  `ExpectedStat` creature dps (8.60, 14.56 and 24.69) times 4.2 rounded down, with the owner's 10%
  rounded down beside it (the three rows were checked against the table on 6 November 2026). A
  level 30 Cat's 152 logged swings before armor, 42 to 55 at 119 attack power and 46 to 59 at 146
  (1.2 second swing, Unleashed Fury 5/5), all lie inside this weapon's range with the Cat's 10%
  and happiness: the model gives 42.4 to 55.5 and 46.0 to 59.1, where the whole creature dps as the
  weapon puts 131 of them outside. The swing counts are those of the analysis of the logs, which
  are not in this repository; the table rows, the 3 sheet readings and the two swing ranges are
  reproduced by `the_own_attack_power_is_four_point_two_a_point_of_creature_dps` and
  `the_weapon_is_the_creature_dps_less_its_attack_power_share`. Only the shares are measured
  at level 30 and below: that they hold at level 60, where the creature dps row is the one
  input, is an extrapolation. The owner's higher attack power is the one the owner has at the
  reset (the ranged one for an Agility Hunter), inherited as a linear term, so it follows Aspect
  of the Hawk and the other ranged auras but never swaps to the melee one mid fight. The
  reference gives the pet Classic's numbers: 136 Strength at two attack power each less 20 (252),
  an 18.17 to 27.66 a second weapon and nothing of its owner's attack power. At level 60 that is
  41 dps of the pet's own against 60.5 (18.1 of attack power and 42.3 of weapon), plus the owner's
  tenth: the Beast Mastery Cat on the board request goes from 149 to 220 DPS and its Hunter from
  895 to 966 (+7.9%). The pet's abilities, focus, hit, crit and expertise are unchanged.
- A levelling Warlock's demons, from the client's rank rows and creature table and Forever's
  levelling logs (foreverlogs.gg public reports, 5 to 8 November 2026, levels 12 to 31). The
  reference's demon is the level 60 one at any level: Firebolt rank 7 and Lash of Pain rank 6,
  Go literals, and the level 60 Strength, Agility and melee weapon, so a level 12 Imp's Firebolt
  hit for 44 where the log reads 8.5. Below level 60 a demon casts the rank its Warlock's level
  teaches, each from its client row (wowf `SpellEffect`, `SpellLevels` and `SpellPower`):
  Firebolt ranks 1 to 7 (3110 to 11763), the row's base plus its points per level up to the
  rank's cap, its variance, coefficient (0.164 at rank 1 to 0.571 from rank 4) and cost (10 to
  115); Lash of Pain ranks 1 to 6 (7814 to 11780), 16 to 50, learned from level 20, costing 65 to
  160. A Succubus below 20, which its Warlock cannot summon, knows no Lash. A rank the spellbook
  lists is taken first; the addon reads the Warlock's spellbook, not the demon's, so today the
  level decides, which counts every rank as trained (4 of 6 logged Imps cast the top rank of
  their level, 2 one rank behind). The demon's weapon and its own Strength and Agility are the
  level 60 ones times the client's creature auto attack dps at the level over level 60's
  (`ExpectedStat`, 0.345 at 25), so its whole own swing follows the creature row as a Hunter
  pet's does. Its mana, Intellect and Spirit stay: the logged Imps cast Firebolt every 2.44
  seconds in runs of 13 to 19 at levels 12 to 18, where a pool scaled down would run dry after
  5. Against the logs, the Imp's mean non-crit Firebolt at levels 12 to 31 reads 3 to 21% over
  the engine (7.0 against 8.5 at 12, 12.5 against 12.9 at 18, 21.1 against 23.8 at 31), the gap
  the Warlocks' own spells show, the captures' unknown level 12 or 13 and an Improved Imp the
  captures cannot show; a level 25 Succubus's Lash of Pain is 17.5 against 17.2, and its swings
  through the client's level 26 creature armor are 32.4 to 41.1 against a logged 32 to 41 on a
  level 26 caster. The engine's demon is the reference's at level 60 and under `Rules::GoReference`
  (`tests/levels_demons_20261109.rs`, `tests/levels_demon_logs_20261109.rs`).
- A Summon Hawk hawk, measured on Forever's level 60 raid logs of 19 December 2026 (Warcraft Logs
  zones 3001 to 3003, 148 reports with a hawk, 701 boss pulls, 896 hunter pulls, 114,633 swings,
  102,024 of them on level 63 bosses, 9,853 dives; reports such as 3X91CGPAf8dpF6NV,
  WvVKdQBfCtFcXApR, c3WnzRmK4vZwTygN, mpKVFYtNAvWDQkb2). Every logged owner had Unleashed Fury 5/5
  and Focused Fire 2/2; the guardian states the swing before the two (1.15 and 1.02), which reach
  the hawks through the owner's multipliers.
  - A swing's normal hit before armor is 17.77 on average, a roll 3.7 either side, plus 0.0205 a
    point of the owner's ranged attack power (22,344 normal hits of 858 hunter pulls in 144
    reports, the hawk's logged attack power 1,164 to 2,523, which is 0.800 of its owner's ranged
    attack power on 75,844 of 79,034 swings). The level 30 model scaled by the 10 November 80%
    read 19.28 plus 0.0280, about 25% too much. The fixed part scales with the creature auto
    attack dps, as the pet's does.
  - A hawk swings every 2.5 seconds over its owner's ranged haste (2.49 s normalised over 433
    hunter pulls), first 1 second after the cast, about nine times at a 15% quiver; at most two
    hawks are out (870 of 896 hunter pulls reach two). The engine's two dots of seven ticks plus
    the one on arrival keep that.
  - The swings take a white attack table of their own (`PhysicalOutcome::GuardianWhite`): the
    logs on level 63 bosses read 0.60% missed, 4.83% dodged, 1.48% parried, 0.52% blocked, 39.64%
    glancing at 0.655 of a hit, 34.56% crits at 2.01 times and 18.36% hits. The engine takes its
    white table's boss numbers (no dual wield miss), its 40% glance and its glancing damage;
    parries and blocks need the target facing the hawk, which the logs show sometimes is.
  - A hawk's crit is Ferocity's 2% a rank plus 4 plus the whole of its owner's crit: hawk crit
    less the owner's Auto Shot crit reads 13.97 +/- 0.26 with Ferocity 5/5 (146 hunters in their
    reports, 86,931 swings, 41,024 Auto Shots), 10.5 +/- 1.8 with 4/5 and 6.2 +/- 1.9 with none (4
    hunters), and a slope of 1.02 +/- 0.12 on the owner's crit across hunters.
  - The dive bomb is 81 plus 0.04 of the owner's ranged attack power (the 4 December row; 6,316
    normal rank 4 hits of 607 hunter pulls fit 80.8 at that slope), with none of the owner's
    damage multipliers (Unleashed Fury, Focused Fire, Hunter's Mark) and without Ferocity's crit.
    It never missed, was dodged or parried; it crit 19.3% with Ferocity 5/5 (6,607 dives) and
    without (1,299), the owner's Auto Shot crit less 1.7 +/- 0.5, which the engine rounds to the
    owner's crit.
  - The reference swings 0.35 of the dive bomb's base, 37.8 at level 60, whatever the ranged
    attack power, without armor and without a crit roll (community #703), and its dive takes the
    owner's multipliers. The prepared `summon_hawk` effect carries `guardian` under Forever's rules
    only.
- Improved Mind Flay, from its Forever tooltip ("Each instance of damage of Mind Flay deals 20%
  more damage than its previous instance of damage"): each tick deals the step more than the tick
  before it, compounding (1, 1.2 and 1.44 times the tick at two points), where the reference adds
  the step per tick (1, 1.2 and 1.4). The talent is a dummy aura run by a server-side script, so
  the client data has no stacking rule of its own.
- Level partial resists, from Forever's beta logs on foreverlogs.gg (23 October 2026): a target
  above the caster's level partially resists nothing, dot ticks and direct hits alike, so only
  resistance past the caster's Spell Piercing does. About 1,000 dot ticks and 100 direct
  non-binary hits on Razorfen Kraul and Scarlet Monastery bosses, which miss level 30 casters'
  Shadow Bolts a third of the time, all landed whole. The reference's level 63 boss partially
  resists 18% of them, 6% of the damage on average. The prepared target carries
  `no_level_partial_resist`.
- A target of any level, from Blizzard's statements and 305 public dungeon reports on
  forever.warcraftlogs.com (23 November 2026, [level-gap.md](level-gap.md)): the reference's
  attack table has a column for a target at the character's level to 3 above and 2 below, and
  gives any other level the 3 above column, so the gate refused it. A target outside the columns
  now reads tables that follow the gap between the two levels (`prepare/level_gap.rs`), and a
  character fights one from level 10 to 5 above its own. Below it, miss, dodge and parry fall
  0.5% a level to nothing, no swing glances and a spell misses 1% less a level; from 4 above,
  miss is 5% and 1% a level, dodge 5% and 0.5%, glancing 10% likelier a level at the weapon skill
  formula's damage, crit 1% lower and spell miss 11% higher a level. Parry outside the columns,
  the crushing blow past 3 above and the 1.8% of crit the boss column carries are
  approximations. A level the columns cover reads the same numbers as before. The prepared
  target carries `level_gap_tables` when its level is outside the reference's 0 to 3 above.
- A spell has no least chance to miss, from 399 public dungeon reports on forever.warcraftlogs.com
  (4 December 2026). The reference keeps Go's 1% (99% hit at most), so 16% hit capped a level 63
  boss where the game needs 17%. Level 60 casters' damage spells (Frostbolt, Shadow Bolt, Smite
  and the like, no ticks) missed none of 7,360 casts on mobs 4 or more levels below them, where
  the base miss is none and a 1% floor gives about 74, and 0.15% of 20,398 at their own level,
  0.30% of 10,537 at 1 above and 0.54% of 8,923 at 2 above. Pets' spells read the same: the Imp's
  Firebolt missed 2 of 1,660 at its own level, and Imp and Succubus spells missed none of 139 on
  mobs 4 or more levels below. The player's and its pets' prepared attack tables carry
  `spell_miss_floor` 0; an enemy's spells at the player keep 1%, which no log covers. Forever
  class guides also say the guaranteed 1% miss is gone. Explosives (sapper charges, dynamite,
  bombs) carry Go's 100% bonus hit, so under Forever's rules they never miss, where the reference
  leaves them its 1%; no log of them was read.
- Spell Piercing is rolled a hit, from public Forever logs on forever.warcraftlogs.com. Piercing
  past the target's resistance is the partial resist roll turned over: a hit gains a tenth or two
  tenths of its damage around an average of piercing / (piercing + 8 x caster level + 19), and
  nothing while that share is under 1% (at level 60, 5 piercing pays nothing and 6 does). The
  reference's piercing / (5 x target level) on every hit and tick pays far more.
  - The roll, 45 dungeon reports of 14 to 18 November 2026 (clients 1.60.1.70938 and 70959, 18
    casters, on mobs that never resisted the school): 1,114 non-crit hits gained a tenth, 590
    two tenths and 27 three. A shaman with 8 Spell Piercing on gear gained on 71 of 518 direct
    hits, 1.8% on average (8 / 507 is 1.6%), and a warlock with 6 on 29 of 381, 1.0% (6 / 505
    is 1.2%); the reference gives them 2.5% and 1.9%.
  - Which hits gain, 297 dungeon reports of 28 November 2026 (172 casters whose plain nukes
    gained, each spell's count set against the caster's own rate on those nukes, E): a landed
    binary spell gains at the caster's rate (Frostbolt 2,467 of 9,787, E 2,532; Cone of Cold
    2,155 of 8,195, E 2,187; Frost Nova 1,268 of 5,028, E 1,242; Arcane Wrath 1,027 of 3,285, E
    995; Ice Lance 509 of 1,965, E 516). Logs of 14 to 18 November showed none on binary spells
    (Frostbolt 0 of 412, Mind Flay 0 of 915 ticks): the game changed on 19 November.
  - A damage over time tick gains nothing (Bane of Agony 0 of 11,402, E 1,204; Corruption 0 of
    6,749; Siphon Life 0 of 4,615; Wrack 0 of 4,329; Shadow Word: Pain 0 of 2,356; Moonfire 0 of
    2,316; Flame Shock 0 of 1,891; Immolate 0 of 1,146), save the ticks of the spells that meet
    the full resistance (`SpellFlagPiercingTicks`): Insect Swarm 318 of 3,245 (E 317),
    Pyroblast 868 of 2,372 (E 836), Mind Flay 215 of 1,574 (E 255), Devouring Plague 94 of 789
    (E 122), Frostfire Bolt 52 of 219 (E 59), and Hellfire's pulses 762 of 8,144 (E 785).
    Starshards' ticks (2 of 24, too few to read) are flagged with them. A tick's expected damage takes the
    roll's average.
  - No bonus (`SpellFlagNoPiercingBonus`): Magma Totem 0 of 7,398 and Searing Totem's attack 0
    of 1,005 (the totem's, not the shaman's), Hurricane's waves 0 of 10,951 and Rain of Fire's
    0 of 1,424 (hits of their tick spells here).
  - Not counted here, taken from shared community counts: the 1% cut (a combat log test, 0 of
    265 hits gaining at 5 piercing and 17 of 231 at 6), and a
    spell of two schools meeting the lower resistance (Frostfire Bolt, which this engine
    already reads so) with Holy meeting none.
  The prepared target carries `spell_piercing_rolls`.
- The raid's Expose Armor, from MythicSim's Discord (28 October 2026, Bae and Vrelk): a player
  who picks the raid's Expose Armor instead of its Sunder Armor should not gain from the pick, but
  the reference applies Expose Armor at full from the pull while Sunder Armor ramps a stack every
  default GCD, so a Hunter simmed 1,241 DPS with Expose Armor against 1,226 with Sunder Armor.
  Under Forever's rules, Expose Armor alone lands at full 3 s into the fight, which leaves the same
  6,750 armor-seconds of its 2,250 armor unapplied as Sunder Armor's ramp: the Marksmanship
  production request sims 609.87 against 609.86. With both, Expose Armor stays up from the pull.
  Forever preparation writes `external_expose_armor`.
- A warrior's own Sunder Armor, from public Forever logs on forever.warcraftlogs.com (zone 3000,
  about 400 reports read on 5 December 2026), after a Protection Warrior reported on Discord that
  the sim never cast it with the raid's Expose Armor or Sunder Armor set. The reference casts it
  only while its own debuff is up or the target's armor category is empty, so either raid debuff
  kept it off for the whole fight. In 28 reports with both debuffs, Expose Armor landing took
  Sunder Armor off at the same timestamp, and warriors then cast Sunder Armor 73 times on targets
  under Expose Armor (27 in M4wXA3RK1HncBb7F, 14 in XWMrfv6DBc9kQpZJ): each cast went through, the
  hit rolled (parries and dodges logged among them), and none applied, stacked or refreshed the
  debuff. A cast on a debuff at 5 stacks refreshes it (1,812 refreshes in the same reports).
  Under Forever's rules the cast is always available: it spends its rage, rolls the hit, adds its
  threat and fires on-hit effects, and stacks the debuff only where it may (the warrior's own
  debuff, an empty category, or the raid's Sunder Armor, which stands for other warriors' casts
  of the same debuff). The rotation reads the raid's Sunder Armor stacks for the warrior's spell,
  so a line that sunders below 5 stacks waits once the raid's ramp is full
  (`tests/forever_sunder_armor_20261205.rs`).
- Iceblade Hacker's and Warblade of Caer Darrow's Frost hit followed a landed hit that dealt no
  damage until Blizzard's hotfixes of 8 December 2026 fixed it (below). In 19 reports with a warrior wielding Iceblade Hacker (vKn6Q14ABjqCzZR9,
  RBqfjA3ayXzhKvnC among them) the Frost hit lands about 420 ms after the hit that casts it:
  2,149 of 2,666 landed Sunder Armor casts (80.6%) had one on the same target 380 to 460 ms
  later, as Revenge (80.3%), Cleave (78.3%) and Shield Slam (76.7%) did, against 4.5% in a control
  window 180 to 260 ms after, 4 of 124 (3.2%) after a Sunder Armor that missed or was avoided,
  and 2.3% after Thunder Clap, a spell hit. Both rules now cast it only off hits that dealt
  damage.
- The armor debuff weapon procs share the target's minor armor reduction with Faerie Fire and
  Curse of Recklessness: Puncture Armor (Bashguuder and Rivenspike, 17315; Digmaster 5000 and
  Vibroblade, 1293005) and Annihilator's Armor Shatter (16928) never land on a target under either,
  and either one landing takes them off. Sunder Armor stays beside them. From public Forever logs
  on forever.warcraftlogs.com: 12 wearers in 8 reports of 11 to 17 November 2026 applied Puncture
  Armor 0 times in 14,568 landed melee hits on targets under either debuff, against 1,523 in
  72,420 hits on targets under neither (2.1% a hit, with or without Sunder Armor); Faerie Fire or
  Curse of Recklessness landed on a target carrying it 40 times and 37 of those took it off
  within 2 ms. About 1,400 zone 3000 reports read on 26 November 2026 agree: Faerie Fire landing
  took Puncture Armor off at the same timestamp 22 times in 6 reports (Zt4Rqa6zLWXbFB2m,
  rjMPpLXcgH31NCWa, BmrqNDA7T6nXftap among them), the two were never on a target together, 2,193
  wielder hits into Faerie Fire targets applied it 0 times (about 110 expected), and Sunder Armor
  and Puncture Armor were on a target together 40 times. Two Annihilator wearers
  (aANdrQRjKP7MJnCY) applied Armor Shatter 0 times in 2,635 hits under either debuff against 53 in
  4,311 without, and all 12 landings on a target carrying it took it off. Forever preparation
  writes the target's blocking auras as the `armor_debuff_proc`'s `blocked_by`; the reference
  stacks the debuff beside both.
- Flurry's charges, from three level 30 Warrior logs on build 1.60.1.70450 (magey/forever-warrior
  discussion 30, counted in wowsims/forever PR 745): with Flurry up, every white swing spends a
  charge whatever its outcome (misses 180 of 180, dodges 75 of 75, parries 72 of 72), and a
  Heroic Strike spends one only when it misses (23 of 23; landed ones 3 of 265, each sharing its
  moment with a white swing, dodged or parried ones 0 of 38). Cleave follows Heroic Strike, an
  assumption, as the logs hold one Cleave. The reference spends a charge on each landed white
  hit, Heroic Strike and Cleave included, and never on a miss. The prepared `warrior_flurry`
  effect carries `every_swing_spends`. A crit of Whirlwind's off hand strike starts Flurry as any
  other strike's does: in combat logs of client 1.60.1.70888, 16 of the 18 Whirlwinds (of 97
  casts by eight warriors) whose off hand strike alone crit started it. The reference leaves
  that strike out; the effect carries `whirlwind_off_hand_starts`
  (`tests/forever_rules_20261113.rs`).
- Casting regeneration auras, from the client's mana regeneration interrupt aura (type 134),
  which acts as it is applied: Resourcefulness, Rapid Recuperation and Improved Stormstrike let
  more spirit regeneration continue while casting from the moment they are up. The reference
  raises the rate without refreshing its cached mana tick, so the buff acts only once a change of
  MP5, Spirit or Intellect refreshes it, which on a Survival Hunter is almost never. Each one's
  mana lands in a resource row of its own, named after the aura, as Innervate's does. The
  prepared player carries `casting_regen_at_once`.
- Mana totems in the results, from MythicSim's Discord (3 November 2026): Mana Spring Totem's
  party buff and Mana Tide Totem are MP5 auras, so their mana arrives inside the regular mana
  ticks, and the reference books all of it as regeneration while casting or not casting, which
  players read as the totem doing nothing. Each tick's share from a totem's MP5 lands in a
  resource row of its own, named after the totem (`src/core/fight/mp5_sources.rs`). The mana
  gained is the same; as with Innervate, the rest of the regeneration fills the mana bar first.
  The prepared player carries `mp5_sources`.
- What gives the mana, from MythicSim's Discord (December 2026): the results can also say which
  abilities triggered a mana proc, and which items, buffs, consumables and talents the
  regeneration rows come from (`src/core/fight/mana_breakdown.rs`). It is a list beside the
  rows, which stay as they are. The prepared player carries `mana_regen_sources`.
- A Shaman's Spirit regeneration, from the client's `GetManaRegen()` on a level 40 Shaman (client
  1.60.1.71037, 22 November 2026): out of casting a Shaman regenerates 6.25 mana a second and an
  eighth of its Spirit, as Priests and Mages do, where the reference gives every other class 7.5
  and a tenth. Two gear sets read 23.276 a second at 117 Spirit and 27.526 at 151 Spirit, each
  2.401 while casting (2 MP5 from gear and Warchief's Blessing's 10 MP5, the only mana
  regeneration on the character). Less that, Spirit gives 20.875 and 25.125, which are
  6.25 + 117/8 and 6.25 + 151/8 exactly; the reference's rule gives 19.2 and 22.6
  (`tests/forever_rules_20261122_shaman_spirit_regen.rs`).
- Every class's Spirit regeneration, from Blizzard's Profile API (`statistics`, namespace
  `profile-forever-{region}`) on 92 Forever characters of every mana class, levels 10 to 60, read
  on 5 December 2026: up to 50 Spirit a character regenerates a quarter of its Spirit a second, and
  above 50 Spirit 6.25 and an eighth of it, which meet at 12.5. On the 47 characters with no MP5
  (`mana_regen_combat` 0) the API's `mana_regen`, mana per 5 s rounded down, is that rule on every
  one (Hunter 111 Spirit reads 100, Paladin 90 reads 87, Druid 129 reads 111, Warlock 170 reads
  137; Hunter 30 reads 37, Paladin 38 reads 47), where the reference gives Hunters, Paladins,
  Druids and Warlocks 7.5 and a tenth at any Spirit (93, 82, 102 and 122 for the four above).
  Pets keep the reference's rule (`tests/forever_rules_20261205_spirit_regen.rs`).
- Healing Touch, Rejuvenation ticks and both parts of Regrowth use the full healing power coefficient
  through 17 levels above the learned rank. Each additional level removes 5% of the
  original coefficient, down to 10%. Base healing still comes from the spell row.
  At level 60, rank 3 Healing Touch (learned at 14) gets 10% of its coefficient
  and rank 6 (learned at 32) gets 45%. With logged gear and reference buffs,
  [34 ordinary rank 3 hits](https://forever.warcraftlogs.com/reports/jfL79H3xCycGqJpW?fight=4&type=healing&source=2&ability=5187&view=events)
  averaged 280.50 including overhealing, against 281.74 predicted. Another Druid's
  [seven rank 6 hits](https://forever.warcraftlogs.com/reports/zjW6rKMLXhvkfRm3?fight=1&type=healing&source=9&ability=6778&view=events)
  averaged 1130.14 against 1121.45. Those means include the random base roll.
  At level 60 one Druid's rank 1 and rank 10 Rejuvenation ticked for 27 and 387 on the
  same recipient. Another's rank 4 Regrowth ticked for 61 against 202 from rank 9.
  Normal ticks include effective healing and overhealing. [Rejuvenation events](https://forever.warcraftlogs.com/reports/4vTpyBFhHkAPYqZC?fight=20&type=healing&source=151&view=events)
  and [Regrowth events](https://forever.warcraftlogs.com/reports/xgdmnz7X2JLvhB1r?fight=16&type=healing&source=46&view=events).
  When Swiftmend copies one of these ranks, the copy uses the rank's full periodic
  healing power coefficient, snapshotted when the Druid applies the original heal.
  This accounts for the larger Swiftmend to tick ratios on low-rank Rejuvenation.
  [Rank 1 on Onyxia](https://forever.warcraftlogs.com/reports/NjBWafhZvCXQtbpD?fight=5&type=healing&source=5&view=events),
  [another Onyxia kill](https://forever.warcraftlogs.com/reports/ZqKWwpFN1RnVJ3LP?fight=2&type=healing&source=1&view=events).
- A Restoration Druid with [Insight](https://www.wowhead.com/forever/spell=1248757/enchant-weapon-insight)
  rolls once when Rejuvenation or Wild Growth goes up. Regrowth already rolls on the direct heal.
  Swiftmend and Bloom give no extra roll. The existing 35% chance, 45 second cooldown and
  10 second Spirit buff are unchanged. In [these Onyxia casts](https://forever.warcraftlogs.com/reports/BmQ2nqjb4NdVh3Dr?fight=8&type=casts&source=67&view=events),
  Rejuvenation at 54.210 seconds and Wild Growth at 143.312 seconds match
  [Insight gains](https://forever.warcraftlogs.com/reports/BmQ2nqjb4NdVh3Dr?fight=8&type=auras&source=67&view=events)
  at 54.211 and 143.312. In the first five minutes of 39 Onyxia reports, 77 enchanted
  Druids gained Insight within 50 ms of 209 of 707 Rejuvenations, 6 of 30 Wild Growths,
  0 of 64 Swiftmends and 0 of 807 Blooms. Counted only events at least 45 seconds after
  a previous gain, excluding another cast or a different direct heal within 50 ms.
- Overhealing, from Forever's level 30 beta logs on foreverlogs.gg (1 to 24 October 2026, 74
  public reports): a healer sim counts each heal less the share real Holy and Discipline
  Priests, Holy Paladins and Restoration Druids and Shamans overhealed of it, such as Flash Heal
  1%, Holy Light 10%, Renew 16%, Prayer of Healing 23% and Healing Stream Totem 63%. Heals the
  logs do not hold yet (Greater Heal, Chain Heal, Prayer of Mending and the other heals above
  level 30) take the pooled share of their kind: 5.4% on one player at once, 16.7% over time,
  24.6% on a group. Shields keep their whole absorb. The shares are dungeon play at level 30 and
  will move with level 60 raids. The reference, like Go, counts every heal in full. The prepared
  player carries `overheal`, and each heal's overhealing is reported beside its healing
  (`src/prepare/overheal.rs`, `validation/2026-10-24-healer-overheal.json`).
- For level 60 Holy Priests on Onyxia (10184), rank 7 Flash Heal (10917) uses 49%
  overhealing before 120 seconds and 16% from 120 seconds. Use the time the heal
  lands. Holy must have more points than either other tree. Other ranks, other
  bosses and Discipline builds keep the usual Flash Heal share.

  Across 126 Holy Priests in 49 kills, pool the rank's healing and overhealing
  within each raid, separately for each window. Stop at the kill or 600 seconds.
  The opening had 218 heals in 39 raids and a median raid overhealing share of
  48.96%. After the opening, 1,800 heals in 46 raids gave 15.84%. A raid with no
  healing from this rank in a window contributes no share for that window.
  [Opening events](https://forever.warcraftlogs.com/reports/2H4yzpdaZbmAYhMq?fight=4&type=healing&source=17&ability=10917&view=events)
  and [later events](https://forever.warcraftlogs.com/reports/mna3QBrTvJ9j4D6x?fight=2&type=healing&source=11&ability=10917&view=events).

  On 22 other kills, 27 of 53 Priests landed this rank at least five times in
  the first 300 seconds. Holding their logged gross healing fixed, mean absolute
  error in effective HPS for this rank fell from 16.15 to 4.94 versus the usual
  1.02% overhealing. The estimate uses raid medians. It cannot predict
  which player the Priest will target or that player's missing health.
  [Example from the separate sample](https://forever.warcraftlogs.com/reports/7qmWQPtFvfAkgwdc?fight=3&type=healing&source=6&ability=10917&view=events).
- For level 60 Holy Priests on Onyxia, rank 9 Renew (10929) uses 67%
  overhealing on ticks before 120 seconds. A cast that crosses 120 seconds
  changes share on the first tick at or after the boundary. The same talent
  rule as Flash Heal applies. Other Renew ranks keep their usual share.

  In 90 kills with 231 Holy Priests, 89 raids had this rank in the opening.
  The median raid share of overhealing in 9,569 ticks was 67.13%. Pool healing
  and overhealing within each raid before taking the median.
  [Example opening](https://forever.warcraftlogs.com/reports/C4BWVXrvJfwNFT2G?fight=3&type=healing&source=35&ability=10929&view=events).
  In [a separate sample](https://forever.warcraftlogs.com/reports/NKG1C9nLtawXHkzP?fight=5&type=healing&source=32&ability=10929&view=events)
  of 54 Priests on 20 other kills, 50 landed at least five ticks in the
  opening. At their logged gross healing, mean absolute error for this rank
  fell from 89.91 to 14.33 effective HPS.

  The usual 16.06% still applies from 120 seconds on. It understates
  overhealing. We measured 60.66% on 36,502 later ticks in 89 raids through
  the kill or 600 seconds. Applying that number as well made longer estimates
  worse because the preset also misses casts. This correction covers only
  the opening of longer fights.
- For a level 60 healer fighting Onyxia (10184), rank 3 Prayer of Mending (cast 1240827,
  logged heal 1313381) uses the time each charge lands. During the first 120 seconds of a
  calibration kill, 80 charges healed 35,267 and overhealed 42,476. After that, 320 charges
  healed 205,954 and overhealed 111,107. Six separate kills provided 280 opening charges.
  Mean absolute error in the share that healed fell from 19.72 to 8.30 percentage points
  against the single fraction from the same calibration kill. Across the entire fight the
  error was 5.85 versus 5.64 points, weighted by measured gross healing within each raid.
  [Calibration events](https://forever.warcraftlogs.com/reports/pRMmZV3fN6F9GngH?fight=4&type=healing&ability=1313381&view=events),
  [validation example](https://forever.warcraftlogs.com/reports/bm97gKG2WkrLPYNZ?fight=3&type=healing&ability=1313381&view=events),
  [confirmation example](https://forever.warcraftlogs.com/reports/ZR6JfP7VnLcvkXYy?fight=11&type=healing&ability=1313381&view=events).
- For 55 Restoration Shamans in 27 level 60 Onyxia kills, the amount of Chain Heal
  that landed rose sharply after the first two minutes. For spell 10623, the opening
  healed 73,412 out of 199,988. From 120 seconds to the end of the kill or 600 seconds,
  whichever came first, it healed 1,456,615 out of 2,124,455. The table gives the
  effective share of gross healing for each measured rank, pooled over events and
  rounded to the nearest percent. Each rank had healing in at least five kills in
  each window. Unlisted ranks and other encounters keep their usual fractions.

  | Heal | Spell ID | Before 120 s | From 120 s |
  | --- | ---: | ---: | ---: |
  | Riptide | 1239243 | 38% | 39% |
  | Chain Heal | 10623 | 37% | 69% |
  | Chain Heal | 10622 | 33% | 58% |
  | Chain Heal | 1064 | 47% | 54% |
  | Lesser Healing Wave | 10468 | 47% | 78% |
  | Lesser Healing Wave | 10466 | 47% | 80% |
  | Healing Wave | 10396 | 57% | 65% |
  | Healing Wave | 10395 | 30% | 64% |
  | Healing Wave | 8005 | 34% | 55% |
  | Healing Wave | 959 | 40% | 46% |

  In ten other kills, these ranks covered 96.6% of gross Shaman healing. Applying
  the fractions to the recorded gross amounts reduced mean absolute error across
  22 Shamans from 65.60 to 22.49 HPS in the opening and from 52.55 to 15.95 HPS
  over the measured fight. This checks overhealing alone. A forecast must also
  predict spell choice, time spent healing and the gross amount of each heal.
  [Calibration example](https://forever.warcraftlogs.com/reports/tvLAk2q3NQacJCyn?fight=5&type=healing),
  [validation example](https://forever.warcraftlogs.com/reports/Fn3p728CfvPAtXLb?fight=2&type=healing).
- Onyxia uses 39.74% overhealing for level 60 Flash of Light (19940 through 19943), 32.92%
  for Holy Light (10328 and 10329), and 13.13% for the Holy Shock heal (25903). Each estimate is
  the median across 14 raid reports of total overhealing divided by gross healing for that spell
  family, pooling the Holy Paladins within each raid. These fractions describe a raid assignment.
  With the observed spell cadence and Holy Power's corrected critical bonus, mean absolute error
  was 46 HPS on 15 more Holy Paladins across ten new kills. A constant prediction using the
  training raids' median missed by 51 HPS. See the [training raid](https://forever.warcraftlogs.com/reports/HDfbwnRtTBkXWjF4?fight=5&type=healing)
  and [held-out raid](https://forever.warcraftlogs.com/reports/k6RByYAgPxtp7fNQ?fight=27&type=healing).
- Level 60 Restoration Druid on Onyxia uses 61% overhealing for rank 10 Rejuvenation (9841)
  and 63% for rank 3 Wild Growth (1238215). Each estimate is the whole-percent median of the
  raid-wide overhealing shares in three calibration kills, omitting a kill with no Wild Growth.
  Six further kills recorded 51.65% to 67.92% for Rejuvenation. Four of the six recorded Wild
  Growth, at 54.65% to 60.50%. These are full-fight estimates across mixed healing assignments.
  [Calibration kill](https://forever.warcraftlogs.com/reports/nH9MgKB7brYk4yLp?fight=1&type=healing&ability=9841&by=target),
  [validation kill](https://forever.warcraftlogs.com/reports/Jgqm63kHGTD7nQjt?fight=2&type=healing&ability=1238215&by=target).
- Six Restoration Druids on six Onyxia kills recorded median overhealing of 52.29% for rank 9
  Regrowth (9858), 15.61% for Swiftmend (18562) and 79.86% for Bloom (1328622). The encounter
  originally used the nearest whole percent for each. With gross healing held at its
  logged value on four other kills, mean absolute error per Druid fell from 95.6 to
  17.5 HPS for Regrowth, from 8.4 to 4.1 for Swiftmend (nine users), and from 98.0
  to 7.4 for Bloom (ten users). Predicting the amount cast and each player's
  assignment introduces additional error.
  [Calibration events](https://forever.warcraftlogs.com/reports/DgM16WnKVZxmXpRL?fight=7&type=healing&source=77&view=events),
  [held-out events](https://forever.warcraftlogs.com/reports/4mrbak1XtRCTK89G?fight=6&type=healing&source=12&view=events).
- Swiftmend (18562) on Onyxia now uses 19% overhealing before 120 seconds and 11%
  starting at 120 seconds. Use the instant heal's time even if its periodic heal
  started earlier. Both windows pool rosters. In 616 Restoration Druid builds on
  272 kills the effective share was 80.9% in the opening, 89.1% from 120 to 300
  seconds and 88.2% thereafter through 600 seconds. For 65 users on 40-player
  raids with ten healers the previous roster multiplier predicted 63.6% effective
  healing across the fight. The logs showed 85.4%.
  [Ten-healer example](https://forever.warcraftlogs.com/reports/4fBWTxkbagCRZXnP?fight=1&type=healing&source=21&ability=18562&view=events),
  [second sample](https://forever.warcraftlogs.com/reports/pmzwMyDnKYHx71VZ?fight=5&type=healing&source=106&ability=18562&view=events).

  We recorded predictions before reading healing and casts for 67 and 51 more
  Druids on 29 and 19 separate kills. Through the kill or 600 seconds, whichever
  came first, 112 Druids on 47 kills landed 1,260 Swiftmends. With their logged
  gross healing held fixed, mean absolute Swiftmend error fell from 5.83 to 3.30
  HPS. It fell in both samples. A fixed 84% effective share across rosters
  also performed well. The difference between that simpler estimate and the two
  windows was uncertain. Comparing simulated and logged healing per Swiftmend,
  the mean absolute error across Druids fell from 305 to 236 health.

  The preset can cast Swiftmend too often. With its predicted cast counts and
  all 118 builds, five-minute Swiftmend error rose from 17.98 to 20.13 HPS.
  Total error fell from 57.57 to 56.67 HPS at two minutes, rose from 57.92 to
  58.92 at five minutes and rose from 57.73 to 58.49 through the capped kill.
  These runs used the logged gear, talents, weapon oils and rosters, reference
  buffs, 120 iterations and seed 42. The evidence supports the amount credited
  to an individual heal. Forecasting a player's total remains uncertain.
- Rank 3 Wild Growth uses 13% effective healing in the first 120 seconds on Onyxia,
  before the roster adjustment below. After 120 seconds it uses the existing 37%.
  The opening estimate is the median roster-normalized effective share from 16 raids
  with 1,461 logged ticks. On 12 independently selected guild progression kills,
  31 Restoration Druids took part in 11 kills and eight raids recorded opening ticks.
  Across those eight raids (818 ticks), predicting effective healing from each Druid's
  logged gross Wild Growth reduced equal-raid mean absolute error from 12.22 to
  5.41 HPS. Tank healing ranged from 8% to 72% of each Druid's effective healing
  across the 31 Druids. Individual forecasts still depend on actual casting.
  [Opening Wild Growth events](https://forever.warcraftlogs.com/reports/kjfXTB3zQcmVdvra?fight=1&type=healing&source=15&ability=1238215&view=events),
  [independent kill](https://forever.warcraftlogs.com/reports/vWAbaQJgZjMH13wY?fight=5&type=healing&source=39&ability=1238215&view=events).
- For a level 60 Restoration Druid on Onyxia, the optional encounter inputs
  `onyxiaRaidSize` and `onyxiaHealers` count all players and healers, including the Druid.
  For rank 10 Rejuvenation, rank 9 Regrowth, Bloom and rank 3 Wild Growth,
  multiply the effective share by members per healer divided by
  37/7, the median across six calibration raids. Bound members per healer to the observed
  range of 39/10 to 39/7. The ordinary encounter fractions apply when both inputs are absent.
  Eight other Druids on four new kills had a mean absolute prediction error of 49.7 HPS
  with the roster, versus 82.4 HPS using the same builds and rotation without it. Seven
  Druids improved. One healer in a nine-healer raid produced 405 HPS against a forecast
  of 306 HPS. These inputs describe raid demand and leave individual assignments uncertain.
  [Nine-healer raid](https://forever.warcraftlogs.com/reports/RpcV4wnPFvLC716B?fight=1&type=summary),
  [seven-healer raid](https://forever.warcraftlogs.com/reports/8BNfFJbtz4C6wpPv?fight=5&type=summary).
- On Onyxia, Rejuvenation ranks 1, 7 and 8 (774, 8910, 9839) use 76% overhealing
  on ticks from the pull up to but excluding 120 seconds. Ticks at 120 seconds or
  later use 61%, even on casts made earlier. Both shares pool raid sizes. Rank 10
  keeps its roster adjustment. The rank order comes from the Druid heal registrations
  for client 1.60.1.70425. These percentages estimate encounter demand.

  In 272 calibration kills, effective healing divided by gross healing in the
  opening was about 23%, 24% and 26% respectively. We tested a common 24% on
  separate Warcraft Logs kills. Of 465 Druids on 201 kills, 145 on 109 kills had
  positive gross healing from these ranks in the first two minutes. Including fully
  overhealed ticks and ticks from prepull casts, the observed share was 23.2% over
  10,224 ticks. For each Druid, apply the old and new shares to logged gross healing
  and compare the sum for those ranks with their logged effective healing over 120
  seconds. Mean absolute error fell from 15.60 to 7.94 HPS. It fell on 85 of 109
  kills when averaging the errors within each kill. This checks credit for known
  healing amounts. The rotation still has to predict the casts.
  [Rank 1](https://forever.warcraftlogs.com/reports/97qPJkYxHKjwt8Tv?fight=1&type=healing&source=23&ability=774&view=events),
  [rank 7](https://forever.warcraftlogs.com/reports/vwypa6hM3KD1JgLY?fight=1&type=healing&source=28&ability=8910&view=events)
  and [rank 8](https://forever.warcraftlogs.com/reports/97qPJkYxHKjwt8Tv?fight=1&type=healing&source=31&ability=9839&view=events).
- The original whole-fight estimates for rank 7 Rejuvenation (8910) and rank 6 Regrowth
  (9750) used 61% and 52% overhealing. We checked 41 Druids in 19 additional kills.
  Four Druids cast rank 7 at least five times. Given their logged gross healing, the mean
  absolute error in that spell's effective HPS fell from 61.17 to 10.21. Five Druids used
  rank 6 Regrowth at least five times and its error fell from 45.03 to 5.88 HPS. These
  two fractions apply across rosters. The validation used whole-fight event totals and
  measures the healing credited to a known amount cast. The player's choice of ranks and
  casting pace are separate inputs.
  [Rejuvenation events](https://forever.warcraftlogs.com/reports/4vTpyBFhHkAPYqZC?fight=20&type=healing&source=160&ability=8910&view=events),
  [Regrowth events](https://forever.warcraftlogs.com/reports/X2Kn91QPJdcvmhfg?fight=6&type=healing&source=67&ability=9750&view=events).
- The original rank 1 Rejuvenation estimate used 61% overhealing. Among 47 Druids on 20
  additional kills, six cast the rank at least five times. They healed 8 to 23
  distinct non-tanks and 0 to 3 tanks each with this rank. Given each Druid's
  logged gross healing, mean absolute error fell from 3.26 to 0.89 HPS across the
  six. Their individual overhealing ranged from 32% to 85%.
  [Druid with 32% overhealing](https://forever.warcraftlogs.com/reports/M1wWfhmNdbqVA8jp?fight=1&type=healing&source=14&ability=774&view=events)
  and [Druid with 85% overhealing](https://forever.warcraftlogs.com/reports/H6KYW3bMqNCkBanF?fight=2&type=healing&source=17&ability=774&view=events).
- The whole-fight check used the same Rejuvenation fraction for rank 8 and the same Regrowth
  fraction for rank 7. Across 19 additional kills, five Druids regularly used
  rank 8 and eight used rank 7. Given their logged gross healing, mean absolute
  error fell from 56.57 to 12.04 HPS for rank 8 and from 36.59 to 12.29 HPS for
  rank 7. The Regrowth change improved six of eight cases. Two Druids landed
  over 70% of their gross healing with it.
  [Rank 8 Rejuvenation](https://forever.warcraftlogs.com/reports/DKtmBdFCxgzf6HqW?fight=6&type=healing&source=15&ability=9839&view=events)
  and [rank 7 Regrowth](https://forever.warcraftlogs.com/reports/Ng2X4vT9MFrPALk7?fight=4&type=healing&source=34&ability=9856&view=events).
- Onyxia also uses 61% overhealing for Rejuvenation ranks 4, 5, 6 and 9 and 52%
  for Regrowth ranks 5 and 8. Wild Growth ranks 1 and 2 use 87% before 120 seconds
  and 63% thereafter, by tick time. All eight use fixed shares across rosters.
  [Rejuvenation](https://forever.warcraftlogs.com/reports/3AqGnkJp82YF1wLT?fight=2&type=healing&source=32&ability=9840&view=events),
  [Regrowth](https://forever.warcraftlogs.com/reports/d8jwy7fYL9Zzvcnt?fight=24&type=healing&source=128&ability=8941&view=events)
  and [Wild Growth](https://forever.warcraftlogs.com/reports/YAz2MJpcaxbnyCrv?fight=10&type=healing&source=117&ability=1238214&view=events).

  We checked two disjoint sets of Warcraft Logs reports retrospectively. For each
  Druid, include a rank with at least five successful casts and positive gross
  healing on the kill. Multiply logged gross healing by the effective share, sum
  across qualifying ranks and divide by kill duration. The table compares mean
  absolute error against logged effective HPS for those ranks only. The generic
  overhealing estimates were 17.76%, 11.15% and 24.58% respectively.

  | Eligible kills | Druid observations | Generic error | Onyxia error | Closer |
  | ---: | ---: | ---: | ---: | ---: |
  | 83 | 102 | 42.66 HPS | 7.46 HPS | 96 |
  | 65 | 77 | 40.07 HPS | 7.05 HPS | 75 |

  This checks how much of a known heal lands. Actual spell choice, cast count
  and healing assignment remain separate sources of error. The opening sample
  is small. Across both sets only 12 Druids cast rank 2 Wild Growth five times
  over the fight and landed a tick in the first two minutes.
- Onyxia also uses 61% overhealing for [Rejuvenation rank 3](https://forever.warcraftlogs.com/reports/zjW6rKMLXhvkfRm3?fight=1&type=healing&source=6&ability=1430&view=events)
  and 52% for [Regrowth rank 4](https://forever.warcraftlogs.com/reports/hrPqjcFGWMmVg3BJ?fight=2&type=healing&source=28&ability=8940&view=events).
  Both shares stay fixed across rosters. We screened 984 Druid observations on
  436 kills retrospectively, including the two sets above. Only 23 Druids on
  23 kills cast one of these ranks at least five times with positive gross
  healing. Holding that gross healing fixed, the Onyxia share came closer to
  logged effective HPS than the generic share in all 23 cases.

  | Spell ID | Druids | Casts | Healing events | Generic mean absolute error | Onyxia mean absolute error |
  | --- | ---: | ---: | ---: | ---: | ---: |
  | Rejuvenation 1430 | 11 | 578 | 2,659 | 6.17 HPS | 1.17 HPS |
  | Regrowth 8940 | 12 | 224 | 1,993 | 14.27 HPS | 2.15 HPS |

  These are errors for each rank alone, including the initial Regrowth heal
  and its ticks. The sample is small and the usual Onyxia rotation casts
  neither rank.
- Onyxia uses 51% overhealing for Healing Touch ranks 4, 6, 7 and 8,
  independent of raid size. The usual Onyxia rotation uses rank 10, which
  keeps the generic 5.42% estimate.

  We reviewed 1,201 Restoration Druid performances in 526 Warcraft Logs
  reports. We counted a rank on a kill when the Druid completed at least
  five casts of that rank and recorded positive gross healing. In the
  first 472 performances, we pooled Healing Touch ranks 3, 4, 6, 7 and 8
  within each qualifying report. The median of effective healing divided
  by gross healing across 30 reports was 48.83%, rounded to 49%. Rank 3
  retained the generic estimate because the change increased its error
  in both initial groups. The other lower ranks had too few regular users.

  For each Druid and rank, multiply logged gross healing by the effective
  fraction, subtract logged effective healing, take the absolute value
  and divide by fight length in seconds. The table shows the mean error
  in HPS for that rank alone. Each rank links to an example kill.

  | Healing Touch rank | Druid performances | Casts | Healing events | Generic error | Onyxia error |
  | --- | ---: | ---: | ---: | ---: | ---: |
  | [4](https://forever.warcraftlogs.com/reports/BtrbKXywn3Hxq7z2?fight=8&type=healing&source=85&ability=5188&view=events) | 26 | 491 | 490 | 5.80 | 1.47 |
  | [6](https://forever.warcraftlogs.com/reports/AkvB17wmJhV9cT8g?fight=3&type=healing&source=15&ability=6778&view=events) | 14 | 181 | 181 | 10.56 | 3.86 |
  | [7](https://forever.warcraftlogs.com/reports/QbTNzKmqydAh1avD?fight=1&type=healing&source=9&ability=8903&view=events) | 17 | 171 | 170 | 12.10 | 4.28 |
  | [8](https://forever.warcraftlogs.com/reports/hD2gf7YpZdQbMT9C?fight=1&type=healing&source=25&ability=9758&view=events) | 15 | 181 | 181 | 13.42 | 4.60 |

  Across the remaining 729 performances, 43 Druid and rank combinations
  qualified in 38 reports. Mean error fell from 10.84 to 3.70 HPS and
  improved in 34 reports after averaging within each report. This
  retrospective check isolates overhealing. It cannot predict which
  ranks a healer will choose or how often they will cast.
- Heal over time crits, from Forever's level 30 beta logs on foreverlogs.gg (1 to 24 October
  2026) and the client rows: Renew, Rejuvenation, Regrowth and Healing Stream Totem ticks crit
  for 1.5 times the tick, between normal ticks on the same player (a Holy Priest's Renew ticks
  97 and crits 145 and 146, a Restoration Druid's Rejuvenation ticks 95 and crits 141 and 142).
  Pooled over 104 reports, 7.0% of 8,245 Renew ticks and 5.7% of 7,171 Rejuvenation ticks crit,
  near the casters' direct heal crit (9.4% and 5.9%); a tick that wholly overheals loses its crit
  flag, so heavy overhealers read low. Every heal over time row the healer sims use states
  Periodic Can Crit, the client bit damage ticks already follow. A tick rolls the healing crit on
  spell crit and the spell's crit bonus, as a direct heal does (Improved Regrowth's reaches
  Regrowth's ticks, as the talent names the whole spell), less what a damage tick does not take
  (Inner Focus). The reference, like Go, never crits a heal tick. Each prepared heal over time
  whose row says so carries `tick_can_crit`
  (`validation/2026-10-25-heal-tick-crits.json`).
- Conjured cooldown, from the client's item effects (1.60.1.70532, ItemEffect and
  ItemXItemEffect): every mana gem (Agate, Jade, Citrine, Ruby) is in spell category 1153 with a
  2 minute category cooldown, with Demonic and Dark Rune, the healthstones and Thistle Tea, so a
  mage who uses a gem cannot use a rune for 2 minutes, and the reverse. The reference gives the
  gems a category 30 timer of their own, which no Forever item has, so a gem and a rune went back
  to back. Forever preparation puts the gems on the category 1153 timer.
- A queued spell holds a rotation's move, from MythicSim's Discord (25 October 2026, Bae and
  MuRRRkn on the Survival weave): a player who has pressed a shot or strike in the spell queue
  window does not walk off before it fires. The reference starts the move at once, so a shot
  queued at the end of the global cooldown fired from inside its 10.5 yard minimum range and a
  Strider Kick queued as the weave stepped out fired from outside melee range, and both failed.
  On the Survival light weave that cost a Strider Kick or a shot every few cycles, and 3% haste
  lost 19 DPS because it moved the Auto Shot onto the global cooldown more often. Forever
  preparation writes `move_waits_for_queued_cast`; a spell out of range where the player stands
  does not hold the move.
- A melee swing restarts the Auto Shot timer, as in the reference and the live game: every white
  main or off hand swing and every Raptor Strike restarts it as if a shot had just fired. From
  25 October to 7 December 2026 Forever preparation wrote `melee_keeps_auto_shot_timer`, on a
  Forever developer's answer of 6 October 2026 that the restart is "a Bug with Auto Shot"
  ("Ranged swing timer is reset by melee",
  https://github.com/ClassicWoWCommunity/forever-bugs/issues/14#issuecomment-6025122239), which
  modelled the game as intended: on the Survival weave reference request 39.3 Auto Shots a fight
  against the reference's 32.8. The live game still restarts the timer. In the 150 newest
  dungeon reports listed on forever.warcraftlogs.com on 7 December 2026 (client 1.60.1.71309;
  125 Hunters, whose shots with no melee hit between them come 2.19 sec apart at the median),
  648 Auto Shots had only white swings or only Raptor Strikes since the shot before: 3 of them
  came between 1 and 2 sec after the last swing, 603 came 2 sec or more after it, and the 42 under
  half a second were already in flight. A timer left alone would fire as soon as the Hunter is
  back in range. Mongoose Bite, Strider Kick and Wing Clip are no swings and restart nothing, as
  in the reference; the logs hold only 7 shots with those alone between two shots, too few to
  check. The prepared field stays, unwritten, for the day Blizzard ships the fix
  (`tests/classes/hunter.rs`). A MythicSim Discord report of 7 December 2026 raised it.
- A move arrives when its time is up (`move_arrives_at_destination`, Forever preparation): a
  rotation woken at the instant a move ends, before its end action runs, reads the destination.
  The reference reads the walk rounded to the millisecond, 5.001 yards for a step in to 5, takes
  the Hunter out of melee range with no move left to bring them back, and the rest of the
  iteration has no swings or strikes: the Go golden of the Survival weave
  (`survival-hunter-aspect-of-the-beast-over-hawk`) has iterations at 400 to 510 DPS from it, and
  a held move makes it far more common.
- A rotation with a move keeps looking through the global cooldown: in game moving needs no
  global cooldown, only casting waits on it, so a player watching a swing timer starts a walk
  when its condition turns true. The reference's idle rotation sleeps until the global cooldown
  ends unless a swing or a shot wakes it, so a walk whose condition turned true under the global
  cooldown started at its end. A rotation that looks under the global cooldown queues the spell
  for its end, so it also goes on from a queued instant as it goes off (one that cast; a queued
  spell that fails does not run it again): the reference runs no rotation then, and a step
  out waiting on that spell started a global cooldown late. Forever preparation writes
  `rotation_with_moves_looks_through_gcd`; it acts only on a rotation with a Move in its priority
  list, a group or a schedule, so every other rotation waits as before.
- The off hand's half swing wait counts from the start of the melee attack, from swing probe logs
  on the Forever beta (16 to 17 October 2026, dual wield, 2.72 main hand and 2.33 off hand): an
  Auto Shot turns the melee attack off, and a weave's `/startattack` turns it back on as the step
  in begins. The off hand's first swing came exactly half its swing after the attack went on in
  11 of 19 attack starts, and never half a swing after the Auto Shot turned it off (0 of 17,
  always 0.06 to 0.15 seconds later). On six walks in longer than half the off hand swing, it
  swung within 0.2 seconds of arriving, so the wait runs during the walk, and with the attack
  left on for 21 seconds over five walks out and back in without a shot, both hands swung on
  arrival every time. Forever preparation writes `off_hand_waits_from_attack_start`:
  a walk from outside melee range to a destination inside it starts the attack as it begins, the
  off hand swings no sooner than half its swing after that, and an attack still on adds no wait
  when the Hunter steps back in. The reference adds the half swing on every arrival, so on a dual
  wield weave that steps in after each Auto Shot and out after the main hand swing the off hand
  almost never swung: 0.0 swings a fight on our weave request, now 28.3.
- A critical white hit's rage, from Forever's combat logs of 9 October 2026 (counted in
  wowsims/forever 7c28cfa73): two Warriors' two-hand crits gave exactly twice the swing's rage, 21
  of 21 (16.2 to 32.4 over 13 crits, 14.8 to 29.7 over 8). The reference adds the rage of the
  swing before a two-hander's factor, so a two-hand crit gave 1.77 times its swing: 27.86 rage
  on the Arms production request's 15.75 swing, now 31.5. A one-hander's crit, either hand,
  already gave twice its swing and does not move. A bear's crit follows the same rule (Forever's
  development notes of 1 and 8 October raise the crit rage of warriors and bears alike), and
  moves nothing either: a bear's paw takes no two-hander factor here (8.65 rage a 2.5 second
  swing), so its crit already doubled. The prepared `rage_bar` effect carries
  `crit_multiplies_swing`. Arms gains 0.6% to 1.3% (the production request 703.68 to 708.83 DPS
  at 10,000 iterations); Fury and bears sim the same to the cent.
- Multi-Shot's cast, from our Forever beta combat logs on Warcraft Logs (reports
  Par9kghHbAVYptwm, TBqwNKxVW8H3narp and mJGyPgZAtr2T4YpX, quiver at 15% speed): all 121
  Multi-Shots have a cast start, a median 0.45, 0.45 and 0.44 seconds before the shot, and 0.32
  under Rapid Fire in the third. Its client row (2643) has no cast time, so the reference casts
  it at once.
  Forever preparation gives it a 0.5 second cast, which the ranged haste multiplier divides as it
  does Aimed Shot's (0.5 / 1.15 is 0.435, and 0.5 / (1.15 x 1.4) is 0.31 under Rapid Fire); its
  global cooldown and cooldown are unchanged, and like any cast it cannot start while moving.
- Autocast looks past a cooldown the GCD holds back (`autocast_skips_unready_cooldowns`,
  Forever preparation), as wowsims/forever does since 21 and 22 October 2026 (10b0e65f2,
  fbf5d98e8). Autocast Other Cooldowns took the first ready major cooldown and then applied the
  GCD rule to it alone (an explosive only while the GCD runs, any other only once it is ready),
  so a cooldown waiting for the GCD held back an explosive sorted after it, and through a run of
  hardcasts an explosive held back every cooldown behind it. Now each ready cooldown that fails
  the rule is passed over, and an explosive whose cast fits in the shortest GCD also waits while
  less of the GCD is left than its cast, so it never delays the next spell. The reference stops at
  the first ready cooldown.
- Idol of the Dream (220606) adds 2 seconds to Rip (Improved Rip, 446212, client 1.60.1.70532:
  a flat duration modifier on Rip's class mask), so Rip ticks once more at the same period; ported
  from wowsims/forever 8d879a401. The reference registers no effect for it.
- Jewel of the Guard Captain (270225) and Cleansed Vilebranch Icon (270276) give 8 spell damage
  and healing, tripled in Forest and Grassland areas (Wowhead Forever); the imported data had 32.
- Water Shield gives mana (`water_shield`, Forever preparation), from the client (1.60.1.70532)
  and MythicSim's Discord (26 October 2026, Maro): a critical spell of the shaman's, damage or
  heal, spends one of three globes for 2% of maximum mana, one globe every 3.5 seconds at most,
  and the cast has no cooldown since 70532 (it had 15 seconds). The reference registers the talent
  but no build could cast it.
- Lightning Shield strikes back at a target that tanks the shaman (`lightning_shield.orb`, Forever
  preparation), from the client rows: every rank hears the melee hits the caster takes (ProcFlags
  139944) at 100% with 3 charges and a 3.5 second internal cooldown, so a landed swing spends a
  charge and the rank's orb hits the attacker; the orbs cannot crit. The reference's trigger hears
  only the shield self proc, so its orbs never fire. Improved Stormstrike's reset runs too: a dodge
  or parry of the target's swing rolls the talent's chance and finishes Stormstrike's cooldown, as
  the reference's handler does. Both let MythicSim's "Boss attacks you" sim an Enhancement Shaman in
  front of the boss (Redfall, 12 November 2026).
- Water Shield's globes go to a target that tanks the shaman too (`water_shield`, Forever
  preparation), from the client rows (1.60.1.70938): SpellAuraOptions 223904 of 408510 has
  ProcTypeMask 221864, whose 0x8 bit is a melee hit taken, ProcChance 100, ProcCharges 3 and
  ProcCategoryRecovery 3500, and SpellEffect 1072686 triggers 408511, whose SpellEffect 1072688
  restores 2% of maximum mana. A landed swing spends a globe for that mana on the internal
  cooldown the critical spells share; a miss, dodge or parry spends none. The gate refused a
  shaman with the talent in front of the boss until 14 November 2026
  (`tests/forever_shaman_shields_20261114.rs`).
- The gate knows Lightning Shield's cast by every rank of the client's ladder (324, 325, 905, 945,
  8134, 10431, 10432), not rank 7's id alone: a levelling shaman below 56 registers and runs the
  rank it knows, and its rotation was refused (`rotation reaches spell 8134 without a known
  behavior`, 14 November 2026).
- The racial pass of Forever's development notes of 26 October 2026 (Forever preparation; the
  reference keeps the 16 October racials). Human Ruthless gives 1% crit (was 2%) and Human Spirit
  10% Spirit (was 5%). Dwarf Earth Fury is gone and Artisan's Precision gives 1% hit with
  attacks and spells. Tauren Endurance is 5% health only. Orc Savage is gone and Command gives
  Hunter and Warlock pets 5% more damage. Skyborne Wind Blessed is 2% haste (was 3%). Read
  Ley Line's Energized is 50% more regeneration for 15 seconds (70532 had 100% for 30), cannot
  be cast while an Innervate is up, and an Innervate that lands removes it
  (`read_ley_line.innervate_replaces`). Skysight's Elemental Blessing is 15% movement speed for
  15 seconds (was 10% for 30). Attuned and Charged, which a Ley Line or an elemental convergence
  grants before the pull and which double those two, are not assumed. Client 1.60.1.70532 still
  has the old rows; the notes are the source until a client build carries the new ones. The
  notes' additions of 27 October (post 8): Orc Blood Fury's cooldown is 2 minutes (was 3),
  Troll Berserking lasts 15 seconds (was 10) and Touch of the Grave's internal cooldown is 15
  seconds (was 25); Attuned and Charged end on entering a raid, so they stay unassumed.
- The non-Mage rows of client 1.60.1.70630 that change a number (Forever preparation; the data is
  1.60.1.70425 and the reference keeps its values). Hunter's Mark rank 4 (14325, SpellEffect
  690991) gives every attacker 143 ranged Attack Power (was 71). The Spellstone's damage effects
  (1233765, 1233768, 1233770, "Increase Shadow Dam") name the Shadow school alone (mask 32; was
  Fire and Shadow, 36). Blood Craze (16488) carries the No Threat attribute (Attributes_1 0x400),
  so its heal over time puts out no threat. The Mage Revelation buff (1248808, SpellEffect
  1251976) also names bit 32768 of the second class mask word, which holds Arcane Barrage and
  Arcane Wrath. Rows that need nothing: Bloodthrill's marker aura (1289681) now lasts 5 seconds,
  the window the engine already opens (Overpower's 5 seconds, 1282733); Elemental Focus keeps its
  10% (ProcChance 10 moved to the effect as 100 and base 10); Amplify Curse hands Bane of Agony's
  50% to an aura on the target (a class mask of Agony's own, tooltip `$o1*($w2/100+1)`), which
  the whole tick factor of patch 177 already is. Holy Fire rank 1 (54), Twilight Focus's class
  mask, Fire Nova's line of sight bit and Dark Inspiration's aura type (80 to 137, still 15%
  Spirit) already agree with the data, and the engine starts Elemental Mastery's cooldown at the
  cast, as 70630 has it (the cooldown-on-event bit is gone). Lava Burst rank 3 and Windfury
  Weapon rank 2 are not the ranks cast, Multi-Shot 1289053 is a mob's bolt barrage, Feral
  Swiftness is movement speed, Gore Drinker is not modelled, and the Touch of the Grave
  attribute clears and the Curse, Rogue and Power Word: Shield attribute bits are read by
  nothing the engine computes.
- Winter's Chill is "your next Cone of Cold" (`winters_chill`, Forever preparation), from client
  1.60.1.70630 (talent 11180 and aura 12579): only Frostbolt, Frost Blast and a Fingers of Frost
  empowered Ice Lance can apply it, each stack makes the Cone of Cold deal 5% more damage and
  gain 7% of the mage's spell damage (12579 and 11180 effect 3, a flat share added before the
  hit is worked out), and the Cone of Cold uses every stack up as its cast completes. The stacks
  stay on the mage rather than the target (the client puts 12579 on the target), so rotations
  that test the aura keep working, and an area Cone of Cold gives every target the bonus. The
  reference stacks from any landed Frost damage and never consumes. The rest of the Mage rows
  of that build (Ice Barrier and Frigid Power, Frost Warding's absorb, Frost Blast's 0.271
  coefficient, Arcane Wrath's 6 second cooldown, Missile Barrage ignoring missiles and hearing
  Frost Blast) were already in the imported data and the code through hotfix push 112753.
- The rows of client 1.60.1.70707 (30 October 2026, which also carries the 28 October hotfix) that
  change a number (Forever preparation; the data is 1.60.1.70425 and the reference keeps its
  values). Trueshot Aura ranks 1 to 4 fall to 15, 22, 30 and 40 ranged Attack Power (rank 4, 20905,
  SpellEffect 698474, was 75), below rank 5's (20906) 50, so the aura is rank 5. Improved Fireball
  (11069, SpellEffect 688786) also shortens Arcane Wrath and Arcane Barrage (bit 32768 of the second
  mask word). Efficiency (19416, SpellEffect 696992) also cheapens Flanking Strike and Strider Kick
  (bit 2097152 of the third word). Every "Increased Hit Chance" row (15464 to 15468, 18066) gains a
  spell hit effect beside its melee hit, which gear hit already is under Forever's rules; Black
  Dragon Mail's two piece bonus (15464) now gives both. The Mage tree (TraitTree 1112) moves: Arcane
  Focus (11222, TraitNode 105814) is removed, so the Arcane tree has 18 talents; Improved Channeling
  (105813) takes its square and Arcane Resilience (105802) Improved Channeling's, and Missile
  Barrage and Arcane Resilience swap TraitDefinitions 135332 and 135339, which puts Missile Barrage
  in the second row. Improved Fire Blast (105797) moves from the Fire tree's first row to the third,
  after Pyroblast. Forever preparation reads the talent string in that order (a 19 digit Arcane tree
  is refused) and the reference in Go's. Critical Mass (11115) falls to 3 ranks (TraitNodeEntry
  130513) and Incineration (18459) rises to 5 (130525); their curves (83083, 83095) keep 2% a rank.
  A string with a talent above its ranks in this build is refused, since an old string read in the
  new order can put five points in a two rank talent. Precision (29438, Elemental Precision until
  this build; SpellEffect 704780) turns from a miss chance modifier on Fire and Frost spells into
  spell hit chance (aura 55) for every school, Arcane included. Improved Fireball is renamed
  Accelerant. Frost Blast's three SkillLineAbility rows (1326053 to 1326055) leave the Frost skill
  line without reaching another skill line or the trait tables, while its spell rows and the talent
  tooltips naming it stay; the engine keeps it until the data says whether a level 60 mage still
  learns it. Rows that need nothing: Aspect of the Hawk ranks 1 to 5 fall to 15, 22, 30, 38 and 47
  but the engine casts rank 7 (25296, unchanged 120); Missile Barrage's channel time effect and
  Fengus' Ferocity's effects become dummy auras that keep their amounts (a server script), Lesser
  Intellect (Elixir of Wisdom, 6 to 3) and Well Fed (1249521) are not consumables the engine offers,
  Tauren Endurance's crit damage row names every school (the racial follows Blizzard's 16 October
  notes, health only), and the Bane of Agony marker, Surefooted's new row id and the creature,
  transmute and event rows are read by nothing the engine computes. Ice Lance's new 8 second
  cooldown is on rank 1 (1312002) alone, not the rank cast at level 60.
- Live server hotfix pushes 113531 and 113554, which reached client 1.60.1.70707 on 30 October
  2026 through the DBCache rather than a client build, for every class but Paladin and Priest
  (Forever preparation, `prepare::hotfix_113554`; the reference keeps the frozen rows). The rows
  are wowsims/forever #769 and #770's, regenerated from Raidbots' `forever` DBCache.bin, and the
  trees agree with Wowhead's Forever talent data. The Druid tree is read in the hotfix's order:
  Berserk (417141), Improved Shifting Power (1322670) and Gift of the Earthmother (414673) are
  gone, Furor and Heart of the Wild swap trees, Reflection and Subtlety swap, and the new
  Lacerate (1328617), Predatory Discipline (1328613) and Bloom (1328621) are talents the pinned
  proto has no field for (`prepare::talent_layout` reads them aside). Lacerate needs the talent;
  with Predatory Discipline a landed Ferocious Bite keeps the energy left after its cost; Primal
  Bite's level 60 rank is 1238070 (1238073 is gone, same 77 flat damage); Shifting Power's
  cooldown is 8 seconds; Wild Growth takes a 3 second cast that Naturalist shortens; Naturalist's
  damage and Genesis are 2% a rank. Bloom is modelled from its text alone (below).
  Moonkin Aura and Leader of the Pack are both 3% of every kind of crit, and one counts (the
  `RaidCrit` category, as #769 rules). Mage: Arcane Resilience has 3 ranks, Ice Lance's Frozen
  bonus is 300% and every rank has an 8 second cooldown on Fire Blast's category 19, Winter's
  Chill is 20% a stack, Arcane Blast's buff is 12% of Intellect, 100% more cost and 18 seconds,
  Ice Barrier's Frost damage is 5% and Frigid Power's 15%, and Arctic Reach lengthens Ice Lance.
  Hunter: Pathfinding and Improved Revive Pet swap squares in Beast Mastery, and Freezing Trap
  shares Explosive and Immolation Trap's category 411. Warlock: Improved Drains leaves Wrack out
  (its second effect raises Drain Mana, which the engine does not cast). Greater Blessing of
  Salvation and Greater Blessing of Light are gone from the game and apply nothing. Rows that
  need nothing: Boosted Critical Chance (1229519) and the Minor Speed and Speed boot enchants
  (911, 8737) are not read by the engine, Summon Arcane Elemental's middle spell is not modelled,
  Ferocious Bite's new rank 1 and the two low Lacerate ranks leave the level 60 ranks, and about
  1,400 rows only gain Attributes_14 bit 64.
- Blizzard's development notes of 2 November 2026 for Hunter and Druid (Forever preparation; the
  reference keeps the frozen rows and Go's numbers). Hunter, from the live hotfix cache of 3
  November (still client 1.60.1.70707, regenerated by wowsims/forever #824; the rows are in
  `prepare::hotfix_113554`): every rank of Aimed Shot (rank 6 166 to 350), Arcane Shot (rank 8
  217 to 280), Serpent Sting (rank 8 83 to 100 a tick) and Sniper Shot (rank 3 295 to 590), and
  Aspect of the Hawk ranks 1 to 6 (rank 6, the rank without the Ahn'Qiraj 20 book, 55 to 110).
  Trueshot Aura rank 5 gives 100 ranged Attack Power (was 50) and Barrage is 5/10/15% (was
  3/7/10%). Arcane Shot takes 15% of ranged Attack Power (was 10%) and each Serpent Sting tick
  5% (was 3.5%), the notes' numbers, which no row states. Lightning Reflexes is already 3% a
  rank in the frozen data, and Pathfinding already sits on row 3. Druid, from the notes alone
  (the client has no rows for them yet, as #823 finds): Shred, Claw and Ravage deal 200%, 140%
  and 435% weapon damage (were 155%, 110% and 350%), Rend and Tear is 3% a rank (was 2%), and
  Bear Form's threat bonus is 115% (was 50%). Rip, Rake, Ferocious Bite and Starfire are "about
  25%" and "about 40%" higher in the notes; the live rows of 4 November state them (the bullet
  after Riptide and Poised below). Not modelled: Pounce
  (the engine does not cast it), and the end of the low rank talent proc penalty (the engine
  casts level 60 ranks). Poised is in the last bullet of these notes.
- The same notes for Warrior, Warlock and Shaman (Forever preparation, from the notes alone; the
  rows are in `prepare::hotfix_113554`). Warrior: Defensive Stance's threat bonus 80% (was 30%),
  Slam's cooldown 15 sec (was 18), Two-Handed Weapon Specialization 2/4/6% (was 1/2/3%),
  Improved Slam's cooldown cut 2.5/5 sec (was 3 at either rank) and Defiance 7/13/20% (was
  5/10/15%). Warlock: Wrack's spell damage coefficient doubled (0.143 to 0.286 a tick) and its
  base damage a second growing 2.5 a level from level 40, so 86 at 60 (was 36 at every level),
  and Shadow and Flame's Shadow and Fire bonus 4/8/12/16/20% (was 2/4/6/8/10%; its chance to keep
  Immolate is unchanged). Shaman: Lightning Overload 10/20/30% (was 3/7/10%), Mental Dexterity
  50/100/150% of Intellect (was 33/67/100%), Flurry 6/12/18/24/30% (was 5/10/15/20/25%),
  Stormstrike at 150% weapon damage on a 6 sec cooldown (was 100% and 8 sec) and Maelstrom
  Weapon at 20 procs a minute (was 10). Not yet taken, since the client has no rows or trees for
  them: the Arms and Fury tree changes, pet health and spellstones (Lightning Bolt,
  Chain Lightning, the shocks and Lava Burst are in the next bullet). `tools/dev_notes_check.py`
  checks every number of these bullets against a live client spell store.
- The Enhancement Shaman hotfixes of 10 November 2026 (Blizzard's hotfix post; Forever
  preparation, the reference keeps the frozen rows): Stormstrike back to 100% weapon damage on
  an 8 sec cooldown (the frozen row's; the notes of 2 November had made it 150% on 6), Mental
  Dexterity 33/66/100% of Intellect as attack power (was 50/100/150%), and Maelstrom Weapon's cut
  to Lightning Bolt's cast time and mana 20% a stack at every rank (was 4/8/12/16/20%) with 6, 7,
  8, 9 or 10 procs a minute by rank (was 20 at any rank). "Weapon imbues and Weapon totems can
  now be used at the same time": a main hand Windfury Weapon no longer blocks the party's
  Windfury Totem, nor a main hand Flametongue Weapon the party's Flametongue Totem
  (`blocks_windfury_totem` and `disabled_by_weapon` in the prepared effects). Windfury Totem
  still switches Flametongue Totem off, totem against totem. The curves are in
  `prepare::hotfix_113554` (`TALENT_CURVES_20261102`) and the proc rate in
  `MAELSTROM_PPM_20261110` (`tests/hotfix_20261103.rs`).
- Rules measured on combat logs of client 1.60.1.70862 (Forever preparation only; the reference
  keeps its own; `tests/forever_rules_20261112.rs`):
  - Flametongue Totem casts its hit off landed main hand auto attacks alone. In two raw combat
    logs every swing that brought two Windfury Weapon strikes carries one totem hit, and no
    strike carries one. The reference lets the main hand strike (439440) proc it too.
  - An Execute that misses, is dodged or parried costs its base rage alone: the extra rage
    stays and none of the cost comes back (36 of 36 avoided Executes from 14 warriors). The
    reference spends the extra rage before the roll and refunds its share of the cost.
  - Thunder Clap is a magic hit and spends no Sweeping Strikes charge (7 of 7 landed claps with
    the buff up, where 29 of 30 Whirlwinds spent one). Its share of attack power is 0.07,
    measured on ranks 1 and 4 (rank 4 reads floor(0.99 * (55 + 0.07 * attack power))); ranks 2,
    3, 5 and 6 carry it, unmeasured. The reference's literal is 0.0255.
  - Shield Slam and Shield Bash are main hand specials: Dreadfrost Saber's equip effect fired on
    54 of 80 isolated Shield Slams and 7 of 8 Shield Bashes, and on none of 74 Shield Blocks.
    Their rows still require the shield. Windfury Totem never rolled on them until the hotfixes
    of 13 November 2026, and does since (above). Weapon
    procs (a chance on hit or a weapon enchant) do not hear them either: in combat logs of client
    1.60.1.70888 the Fiery Blaze enchant (36) fired on 0 of 617 Shield Slams and 0 of 78 Shield
    Bashes, and Rock on Stick's chance on hit on 0 of 157 shield strikes. Both carry Suppress
    Weapon Procs under Forever's rules; equip effects, Ironfoe's Fury of Forgewright and Hand of
    Justice among them, still hear them (`tests/forever_rules_20261113.rs`). Shield Slam adds
    twice the block value (at a block value of 28 the mean hit sits about 28 above one block
    value's worth, 481 against 453). Its flat threat is 178 on rank 1 (177.7 measured at levels
    40 to 42); ranks 2 to 4 are not measured and carry rank 1's 4.45 a spell level as whole
    numbers, 214, 240 and 267, where the reference adds 508 on every rank.
  - Maul rolls Omen of Clarity at the full two a minute: 46.5 procs over 431 rolls (10.8%). The
    half chance of 10 November came from a sample of 14 in 342 and is gone.
  - Ferocious Bite takes 0.037 of attack power a combo point: rank 1 fits 0.03683 to 0.03707
    over 157 landed bites, ranks 2 and 3 read 0.0367 to 0.0376, and ranks 4 to 6 carry it,
    unmeasured. It replaces the 0.0375 placeholder of the notes' "about 25%".
  - Rage from damage taken is `2.5 * (1 - A) * damage / c`: the damage before armor,
    resistances, block and absorbs, `c` the rage conversion value at the attacker's level (230.6
    at 60) and `A` an armor reduction the game assumes in place of the defender's own, which the
    game build's notes describe (rage balanced around 20% to 40% armor by level instead of 50%).
    `A` is measured by attacker level: 21.8% up to 38, 23.9% at 42 and 31% at 44 on hundreds of
    hits each, 36% at 46 and 38% at 50 on a few dozen. The 40% a level 63 boss gets is the top
    of the notes' range and is not measured. The defender's health and armor play no part, and a
    hit blocked in full gives none (6 of 6). The reference gives 10 times the damage before armor
    over maximum health. Periodic damage taken gives no rage on either side yet.
- Live item rows read from Wowhead's Forever tooltips on 12 November 2026
  (`data/forever-live-items.jsonl`): Counterattack Lodestone (18537) gives 30 attack power and
  no parry; Briarwood Reed (12930) 15 spell damage and healing (the tooltip doubles it in Marsh
  and Swamp areas, which the live row's area stats give a fight in a Swamp area since 17 December
  2026, below); the Warlock's and the Shaman's Royal Seal of
  Eldre'Thalas (18467, 18471) 18 spell damage and healing, where the rows kept Classic's 23.
- The rest of the hotfixes of 10 November 2026 (Forever preparation only):
  - Beast Mastery: "Melee damage dealt by the Hawk pet increased by about 80%." The hawk's swing
    was fitted on level 30 logs taken before it, so its fixed part and its slope on the owner's
    ranged attack power both take 1.8 (`HAWK_MELEE_HOTFIX_20261110`, 19.3 and 0.0280 at level 60
    after Unleashed Fury 5/5). No client row states the hawk's damage, and Wowhead's Forever page
    of the summon (1293248) carries none, so the factor is the post's 80%. The reference's hawk
    has no guardian. The level 60 raid logs of 19 December 2026 replace the scaled model (see the
    Summon Hawk bullet above).
  - Restoration: "Nature's Swiftness now also makes Wild Growth instant." The talent's cast time
    mod reaches Wild Growth beside Healing Touch and Regrowth; its row still names the two, which
    the reference keeps (`tests/hotfix_20261110.rs`).
- Hotfix push 113718 (`tests/hotfix_113718.rs`, Forever preparation, the reference keeps the frozen
  rows): Wild Growth's periodic heal takes 0.066 of spell power a tick at every rank (was 0.033,
  `WILD_GROWTH_TICK_COEFFICIENTS_113718`). The push is in the client's hotfix file, not in any patch
  note; the rows read from that file at push 114015 carry it.
- Rank 3 Wild Growth (1238215) heals more on its first ticks. Across three further raid
  reports the noncritical ticks fell by about 16.7 healing per second with Gift of Nature
  and Genesis. The sim estimates the drop as one seventh of the unmodified base tick of 97,
  then applies the caster modifiers. Tick four gets the client amount and the healing power
  contribution is constant across the seven ticks. The two lower ranks follow the same
  pattern. At level 60 their middle base ticks are 48 and 70. Across ten further Onyxia
  kills, complete noncritical tick pairs on the same recipient declined by about 8.25
  and 12.15 healing per second with the measured builds. Both tooltips describe stronger
  early ticks. [Rank 1](https://www.wowhead.com/forever/spell=408120/wild-growth),
  [rank 2](https://www.wowhead.com/forever/spell=1238214/wild-growth).
  See `tests/classes/druid/restoration/wild_growth.rs`.
- The Paladin hotfixes of 11 November 2026 (`tests/hotfix_20261111.rs`):
  - "Judgement changed to now be considered a Ranged Attack. This means it no longer counts as a
    Melee attack for the purposes of item and effect procs and uses the Paladin's Ranged Hit
    chance." Under Forever's rules every seal's judgement takes a ranged special's proc mask
    (`judgement_proc_mask`; Go's main hand special in the reference). Melee procs (weapon
    enchants and oils, Dragonbreath Chili, Vindication, Seal of Light and Wisdom, the judgement
    refresh) no longer hear it; its roll adds ranged hit and crit and reads the ranged weapon
    skill, so a weapon skill racial no longer reaches it. Its table is unchanged: no dodge, parry
    or block.
  - Retribution: "Unsealed Fury no longer generates echoes from Windfury Totem attacks." The
    client names the talent Unsealed Wrath (1310735). The totem's extra main hand attack neither
    stores the active seal nor spends the other Echoes; every other landed auto still does. The
    talent exists only under Forever's rules.
- Seal of Righteousness's and Seal of Fury's damage on hit roll every weapon proc (a weapon
  enchant such as Crusader or Fiery Weapon, an oil, an item's chance on hit) as a swing does,
  under both rules (`seal_damage_flags`, `tests/forever_seal_weapon_procs_20261221.rs`). The
  hits stay procs, so auras without Can Proc From Procs never hear them, and Windfury Totem skips
  them. From 5 to 20 December 2026 Forever's rules gave them Suppress Weapon Procs, read from
  Shadow Oil in dungeon logs before the oil's 10 second cooldown was found. Public raid logs
  (foreverlogs.gg, 476 reports from 25 November to 20 December 2026) show the seal hits rolling
  each weapon proc Paladins wear: after a landed white swing with nothing else within a second,
  a proc follows a swing with its seal hit at about the chance of two rolls, against one for a
  lone swing (Crusader 277 against 148 or 289 expected, Fiery Weapon 1,308 against 742 or 1,311,
  Frost Oil 389 against 221 or 421, Shadow Oil after its cooldown 161 against 112 or 208). Over
  whole fights seal hits take 1.05 times a swing's chance for Crusader (0.74 to 1.37) and 1.12
  for Fiery Weapon (0.97 to 1.28). A Windfury Totem attack follows 14.1% of swings with a seal
  hit and 13.4% without. Seal of Command's hit (20424) carries Not a Proc.
- The hotfixes of 13 November 2026 (Blizzard's hotfix post; Forever preparation only, the
  reference keeps its own; `tests/hotfix_20261113.rs`):
  - Shaman: "Windfury Totem is now correctly activated by all melee abilities even if it doesn't
    involve your main hand weapon." Developers' note: "Strikes from abilities that involve your
    offhand weapon like Whirlwind or Mutilate do not have a chance to activate Windfury. The
    main-hand strike from those abilities still does." Every ability's main hand strike rolls
    the totem, whatever its row's flags: Bloodthirst, Overpower, Whirlwind's main hand strike,
    Shield Slam and Shield Bash, Holy Strike, Hammer of the Righteous, Stormstrike's main hand
    strike, Garrote, Strider Kick and the cat's and the bear's abilities, which need no weapon.
    Off hand strikes still never roll it. This replaces the rule measured on logs taken before
    the hotfix (the row needs a main hand weapon or goes off on the next swing), further down.
    Two things the post does not state, both waiting on a combat log taken after the hotfix:
    - A triggered hit is not an ability and stays out: a seal's proc (Seal of Command,
      Righteousness and Fury), Windfury Weapon's strikes and the Sweeping Strikes hit. Each is a
      Passive Spell in the spellbook, which is how the trigger tells them apart
      (`windfury_trigger_spells`). Main hand autos and extra swings roll it as before.
    - An ability rolls the autos' 20%. Before the hotfix Mortal Strike procced it 29 times in
      150 and Maul on 27.2% of its landed hits, so the chance is kept and not measured since.
  - Paladin: "Judgement of Command now activates on-hit effects and counts as a melee attack."
    Developers' note: "All other judgements will continue to be considered Ranged attacks."
    Judgement of Command takes a main hand special's proc mask again
    (`judgement_of_command_proc_mask`), as in the reference: melee procs hear it (weapon
    enchants and oils, chance on hit items, Vindication, the judgement refresh, Windfury Totem
    under the line above) and its roll reads melee hit and crit and the main hand's weapon
    skill. The other seals' judgements keep the ranged special of 11 November.
  - "Blessed Band of Light's Hit stat has been removed." The live row of 272407 drops the 1% hit
    and keeps 10 Stamina, 8 Spirit, 31 healing and 10 spell damage
    (`data/forever-live-items.jsonl`). Wowhead's Forever tooltip and the ItemSparse row of
    client 1.60.1.70938 still showed the hit on 14 November 2026, so the row is the post's.
  - "Darkspear signet rings have had their Mp5 corrected and now match Alliance-equivalent
    rings." The Alliance's rings of the same four item levels are the Militant's Bands (271913
    to 271916, Theramore Expeditionary Force). The live Forever tooltips of both sets read 4, 3,
    3 and 2 mana per 5 sec at item levels 63, 53, 43 and 33 on 15 November 2026, so the live
    rows of the Darkspear Signets (272068 to 272071) and of the two Militant's Bands whose
    reference rows differ (271913 at 3, 271915 at 2) take those in place of 9, 7, 6 and 4.
  - "Channeler's Ring now has Spell Power (was Spirit)" (272406): its live tooltip of 15
    November 2026 reads +14 Intellect, 1% hit and "Increases damage and healing done by magical
    spells and effects by up to 9", so the live row trades the 8 Spirit for 9 spell damage and
    9 healing. "The Bad Hat no longer provides an incorrect amount of spell power" (260212): its
    tooltip states 37 healing and 12 damage and no Shadow damage, so the live row drops the
    reference's 23 Shadow damage. "The Souvenir Sea Shell's stats have been corrected" (274749):
    +10 Stamina, where the reference says 13.
  - Not taken, each waiting on a row or a tooltip that shows the change: "Everstaring
    Abomination Eye's Spirit stats corrected" (284097).
    "Gloves of Holy Might is now only activated by spells and abilities that are harmful and
    deal damage" (867): Wowhead's tooltip names spell 1330855 for its equip effect (ItemEffect
    238916 in client 1.60.1.70938; a 15% chance with a 20 second cooldown), which the pinned
    store does not hold, and the registration read from the pinned rows is a chance on hit of a weapon, which
    never fires from the hands slot. The proc is not modelled yet.
  - No fight changes with the rest: "Fixed a bug incorrectly allowing Wild Growth to be cast
    while moving" (it is a 3 second cast here), "Wild Growth spell healing coefficient increased
    to 6.6% (was 3.3%)" (applied since hotfix push 113718, above), Taran Icebreaker "now
    correctly behaves as a 2-handed Mace" (its live row is one) and Glimmering Mithril Insignia
    "no longer requires the ability to wear Mail armor" (no class is refused it).
- The hotfixes of 17 November 2026 (Blizzard's hotfix post; Forever preparation only, the
  reference keeps its own; `tests/hotfix_20261117.rs`):
  - Shaman: "Fixed an issue where Flurry incorrectly lost stacks when Windfury totem attacks
    landed." A Windfury Totem strike, the party's or the shaman's own, spends no charge of the
    Shaman's Flurry and leaves the 500 ms charge cooldown alone (`totem_strike_spends_none` on
    the prepared `flurry` effect). Until then the strike, a copy of the main hand auto with its
    proc mask, spent one as a white swing does whenever the charge cooldown was ready: right
    after a white crit that had just refreshed Flurry, and after a Stormstrike that fired the
    totem. A white swing that spent a charge itself held the cooldown, so the strike it fired
    spent none. On the Enhancement board request of 15 November 2026 (a two-hand weapon,
    Windfury Weapon and the party's totem) the strike spent 6 of the 41 charges spent in the
    first fight. One thing the post does not state: the strike's crit still starts Flurry, as
    any melee crit does. The post speaks of lost stacks only, and a level 60 Fury warrior's
    combat log of 16 November 2026 shows the same strike's crit starting the Warrior's Flurry 22
    of 22 times. Shaman logs of 23 November 2026 agree: a Stormstrike followed by Windfury
    Totem strikes alone spends a charge 7 of 171 times (below).
  - Shaman Flurry and Windfury Weapon (combat logs, Forever preparation only;
    `tests/forever_flurry_windfury_weapon_20261124.rs`): a Windfury Weapon strike (439440,
    439441) spends a charge as a white swing does, on the same 500 ms charge cooldown, except in
    the instant another Windfury Weapon strike's crit gained the charges (`imbue_strike_spends`
    on the prepared `flurry` effect). Combat logs of 23 November 2026, 36 level 60 Enhancement
    shamans in 35 reports: a Stormstrike that does not crit, with charges up and the cooldown
    ready, spends a charge 160 of 173 times when Windfury Weapon strikes follow it, 45 of 1,507
    times when no hit does and 7 of 171 times when only Windfury Totem strikes do; a white or
    Stormstrike crit followed by Windfury Weapon strikes alone ends on two charges 294 of 367
    times (the engine: every time), against three 2,931 of 3,052 times when no hit follows; a
    second Windfury Weapon strike in the same millisecond as one whose crit gained the charges
    leaves three 293 of 298 times. The reference, where the strike is a special attack, spends
    none.
- The rest of the Shaman changes in the development notes of 2 November 2026 (Forever
  preparation, the reference keeps the frozen rows; the rows are in `prepare::hotfix_113554`).
  The damage rows are Wowhead's Forever tooltips of 4 November 2026 (the live client's, rows the
  launch build encrypts included; each tooltip carries its row as `ppl<level>:<max level>:<base>:
  <points per level x 100>`), which replaced the first pass's derivation of the notes' ratios.
  Lightning Bolt: base 16, 30, 52, 73, 109, 148, 194, 240, 295 and 353 for ranks 1 to 10 (rank 10
  was 196) and 0.1 to 2.1 a level (rank 10: 2.1, was 1.2), so 361 at level 60 (was 200). Chain
  Lightning's primary target damage: base 215, 348, 428 and 510 (rank 4 was 123) and 1.4, 2.2, 2.7
  and 3.3 a level, so 523 at level 60 (was 126). The shocks are Classic Era's: Earth Shock rank 7
  531 (was 301), Flame Shock rank 6 292 and 80 a tick (was 166 and 44) and Frost Shock rank 4 506
  base, 509 at level 60 (was 283 and 286). Chain Lightning's cast time is the notes' 2.5 sec
  (was 2), which Wowhead's live tooltips of 6 November 2026 state on every rank, and its mana is
  those tooltips' 245, 360, 425 and 495 (the notes' "approximately 225%" of the comparable
  Lightning Bolt rank's, which the first pass read as 248, 304, 428 and 495, is replaced by the
  live rows; the frozen rows say 145, 200, 250 and 315), with the coefficient 0.714 (was 0.571),
  which Wowhead's spell pages state on all four ranks. Lightning Overload's copies deal half their
  rank's base and level scaling, since the talent's text says "half damage" ("a second, similar
  spell on the same target at no additional cost that causes half damage and no threat"), where
  Wowhead's tooltips of the copy rows still state the old rows on every rank (rank 10 Lightning
  Bolt 98, rank 4 Chain Lightning 62) while every primary row moved: the top ranks deal 180 and 261
  at level 60, what they dealt before, and the lower ranks follow their new primaries. Lava Burst
  is removed: its talent slot (position 13 of the Elemental tree,
  so saved talent strings keep their positions) gives Call of Thunder, +5% critical strike chance
  for Lightning Bolt, Chain Lightning and their Lightning Overload copies (Wowhead's talent text
  names the two spells), and no Lava Burst spell is registered, so a rotation line naming it finds
  no spell and is dropped, as an unknown spell is. Elemental Mastery's aura reads Lightning
  Mastery (the name only). Chain Lightning applies its jump reduction to the second and third
  target only: the primary hit is the full row (checked against a combat log, first target 1.19
  times Lightning Bolt's with the same coefficient and gear); a report of it hitting for less
  than Lightning Bolt compares the average of all three hits with Lightning Bolt's. Not modelled:
  the Windfury animations, Totemic Call and Elemental Reach's cooldown. Riptide is in the last
  bullet of these notes. `tools/dev_notes_check.py` lists each row.
- The same notes for Rogue, the changes that do not depend on the new talent trees (Forever
  preparation, from the notes alone; the rows are in `prepare::hotfix_113554`, the reference keeps
  the frozen data). Instant Poison takes 1% of attack power (was 0.5%) and Deadly Poison 0.9% a
  tick and stack (was 0.45%), Mutilate deals 90% weapon damage with each hand (was 75%; the flat
  damage each hand adds is multiplied by the same share, which is how the notes' "additional amount
  that was also increased" follows, since no row or note gives the amount on its own), Hemorrhage's
  15% damage taken applies to the rogue's Garrote as well as Rupture, Flawless Execution takes 15
  Energy off Eviscerate (was 10), Aggression is 5/10/15% on Sinister Strike and Eviscerate only
  (was 2/4/6% on those and Backstab), and Efficient Strikes (Improved Sinister Strike) takes 3/5
  Energy off Hemorrhage as well as Sinister Strike. Shank (learned at level 24; a level 60 rogue
  has rank 2) and Poised are new baseline abilities: Shank costs 5 Energy on a 10 sec cooldown and
  strikes with the off hand weapon for 50% weapon damage, generating 25 Energy, and exists only
  while an off hand weapon is held; it cannot miss, so it rolls as each hand of Mutilate does
  (blocked or critical, never missed, dodged or parried), is on the Global Cooldown and takes the
  off hand's damage penalty like the other off hand strikes. Poised is up at the start of every
  fight (out of combat at maximum Energy) and takes 10 Energy off the first Energy ability. The
  client now states both (see the rework bullet below), so Shank is 1329549 and Poised's aura is
  1328826. Already the engine's: Improved Eviscerate, renamed Coup de Grace, is 7/13/20% in the
  client data, and Improved Sinister Strike is 3/5 Energy. Hemorrhage and Ghostly Strike "dealing
  much more damage than intended with a Dagger" is a server side fault the engine does not share:
  it reads the client's dagger effect (145% and 180%) in place of the plain share, never on top of
  it, and the live store of 3 November still states those numbers. Death Mark is in the next bullet. `tools/dev_notes_check.py` checks the rows of the Rogue part too.
- The Rogue rework of hotfix pushes 113351 (Poised) and 113483 (the trees), client 1.60.1.70755
  with hotfixes to push 113583 (wowsims/forever #840's store; Forever preparation, the reference
  keeps the frozen data and `fill_talents`' proto order). The three trees are read in the client's
  own order (`classes::rogue::prepare`, through `prepare::talent_layout`: Assassination 17
  talents, Combat 19, Subtlety 18), so a string written for the old trees that does not fit (a
  talent above its ranks, a tree too long) is refused under `talents` with the talent named, and
  one that happens to fit is read in the new order. Murder, Quietus, Cutthroat, Thousand Cuts and
  Improved Distract are gone; Blood Splatter, Composure, Flash of Steel, Boot Knife, Death Mark
  and Quick Getaway are new, and so are read into the layout's extras, with Relentless Strikes'
  five ranks (its proto field is a bool). Rank counts and values: Lethality 10/20%, Seal Fate
  33/66/100%, Opportunity 4/8/12/16/20% (Backstab, Garrote, Ambush and Mutilate), Dual Wield
  Specialization 25/50%, Relentless Strikes 4% a Combo Point a rank for 25 Energy, Camouflage
  and Setup three ranks (nothing the engine reads). Shank is Shank rank 2 (1329549; rank 1 is
  1329283, level 24, 15 Energy), 5 Energy, a 10 sec cooldown, 50% off hand weapon damage and 25
  Energy; a rotation that names 1329283 or the provisional 1399001 of #200 presses it. Poised's
  aura is 1328826 (the passive is 1328825). Composure adds 5 or 10 to Poised's 10 (15 or 20
  off the opener). Flash of Steel adds 3 a rank to Shank's Energy and takes 0.4 sec a rank off
  its cooldown (the row's effect says 2.5 sec at the top; the trait curve and the calculator say
  2.0, which is used). Boot Knife gives a landed Shank a 20% a rank chance to add two Combo
  Points (1329285; Shank's tooltip says one, its rows and the talent text say two). Venom is no
  finisher: a Shank puts up 1310703 for 6 sec (30% poison damage, 20% poison chance). Blood
  Splatter lengthens Rupture by 6 sec and Garrote by 9 sec, as three more ticks each (the
  spell row and its Wowhead tooltip read 4 and 6; the trait curve, Wowhead's calculator and
  upstream read 6 and 9, which is used). Mutilate's flat damage by rank is 44, 63 and 88 (33,
  48 and 67 before) beside the 90% weapon share. Ghostly Strike's damage is normalized (the
  row's new normalized weapon damage effect), and a Ghostly Strike puts up 1329326 for 7 sec,
  which lets the next Ambush or Garrote out of Stealth (what Cutthroat gave Ambush). Death
  Mark (rank 4 is 1325758; ranks 1 to 3 are 1316709, 1325756 and 1325757, which press it) is a
  finisher for 25 Energy and a Combo Point or more, a 10 sec cooldown and 20 yd range, from
  its rows; its tooltip, which Wowhead's Forever data carries since the morning of 4 November,
  states the rest: 12% a Combo Point of the damage the rogue deals the target for 6 sec is
  stored (twice that for Garrote and Rupture), then dealt up to a cap of (156 + 245 a point +
  0.04 attack power a point) times (1 + melee crit chance), and Coup de Grace's 7/13/20%
  multiplies both the share and the cap. Which damage counts is from Warcraft Logs (in-app report
  of 24 November 2026, report DZCc2gtwhW3FBKyx, 9 of 12 five-point marks within 0.07%): the
  rogue's white swings and physical strikes (Ambush, Eviscerate, Ghostly Strike and Hemorrhage
  seen; Sinister Strike, Backstab, Gouge, Mutilate and Riposte taken alike) at the damage after
  armor, Garrote and Rupture twice; poisons, Windfury's extra attacks, Shank, racials, item procs
  and auras store nothing (`rogue::masks::DEATH_MARK_STORED`). A miss stores nothing, and the
  release is a hit that cannot miss or crit and takes no armor or multiplier again. Approximate:
  a mark still up when the fight ends releases nothing.
  Not modelled: Quick Getaway, and the stat parts of Camouflage and Setup.
  `tools/dev_notes_check.py` checks every row and curve above.
- Riptide and the Druid's Poised, the last numbers of the same notes the client does not state yet
  (Forever preparation, the reference keeps the frozen rows; `prepare::hotfix_113554`). Riptide
  costs what Wowhead's tooltips of 4 November 2026 state: 245, 300 and 230 mana for its three
  ranks (385 before for rank 3, the notes' "about 40%" less; ranks 1 and 2 read their old costs
  there), has a 12 sec cooldown (the notes; was 6 and Wowhead states 12 on all three) and "no
  initial heal, only the heal over time": its heal effect is turned into an inert dummy so the
  heal over time (89, 115 and 161 a tick, the rows Wowhead's buff tooltips state too, five ticks
  over its 15 sec) and the 25% Chain Heal bonus on the holder keep their effects. Only the
  Restoration shaman's healer sims read it. A rotation that casts Riptide on its cooldown keeps it
  on its target (15 sec outlasts the 12 sec cooldown), so the preset needs no edit for the
  cooldown, though each cast now heals only its ticks. Poised for Druids (learned at level 32;
  "when you are not in combat and have your maximum Energy, you will gain Poised"; the next Energy
  ability costs 10 less) is the Rogue's mechanic (`core::fight::poised`, shared by both classes):
  a Cat Form druid starts the fight with the aura up at maximum Energy and the first Claw, Shred,
  Ravage, Rake, Rip or Ferocious Bite that applies its effects spends it, so Ravage from Prowl
  costs 50 (60 before). Its aura is spell 1328827 (the -10 Energy row of hotfix push 113578; the
  level 32 passive that grants it is 1328829), which replaced the provisional id 1399003 the
  notes needed before the client had a row. A druid that shifts into Cat Form during the fight, after the pull,
  gets none. Warrior talent strings that put more points in a talent than it has ranks, or list
  more talents than a tree has (42 of 509 benchmarked community builds: 35 with an 18 talent Fury
  string, the proto's tree having 17, and seven with Improved Execute or Improved Bloodrage above
  their two ranks) are refused under `talents` with the talent named (`prepare::talent_layout`,
  the way the Mage, Hunter and Druid trees are), where the rank ladders used to panic with "rank 5
  in a ladder of 2 ranks"; the Warrior's client order came with the next entry. `tools/dev_notes_check.py`
  checks Riptide's cooldown and mana against a live store.
- The Druid rows of the live client of 4 November 2026 (Forever preparation; the reference keeps
  the frozen rows; `prepare::hotfix_113554`), read from Wowhead's Forever tooltips and spell pages,
  which decode the launch rows the upstream stores still lack. They replace the 1.25 and 1.4
  placeholders of the notes' "about 25%" and "about 40%". Rip rank 6 ticks 19 plus 31.9 a combo
  point every 2 sec (was 15 plus 25.5; the tooltip's 305, 497, 688, 880 and 1071 over 12 sec and
  the buff text "19 + (32 * Combo Points)"). Rake rank 4 hits for 76 and bleeds 42 every 3 sec
  (was 61 and 34). Ferocious Bite rolls 102 spread over 76 (was 82 spread over 60), adds 181 a
  combo point (was 147) and 3.3 a point of extra Energy (was 2.7; the notes left it alone, the
  row did not), reproducing the tooltip's 245 to 321 at one combo point up to 969 to 1045 at five.
  Starfire's base damage and damage per level on every rank are 113, 154, 201, 277, 372, 471 and
  533 with 1.8, 2.1, 2.2, 2.5, 3.0, 3.2 and 3.4 a level (were 81, 110, 144, 198, 266, 337 and 381
  with 1.3, 1.5, 1.6, 1.8, 2.2, 2.3 and 2.4), the row's spread unchanged: rank 7's tooltip reads
  510 to 597 at its level 66 cap, 533 at level 60. Shred, Claw and Ravage read 200%, 140% and
  435% in the rows already. No row or tooltip states the attack power shares of Rip, Rake and
  Ferocious Bite (server side), so they kept the notes' 25% (1.25 times 1%, 5% and 3% a point);
  Rip's and Rake's are now the measured shares in the last bullet of the departures, and Ferocious
  Bite's alone keeps the 25%.
  Rend and Tear stays 3/6/9/12/15%: the live tooltip's "20%" is the row's own base points (20 in
  the frozen data too, beside a per rank curve of 2 to 10), the way Genesis reads "1%" and
  Naturalist "100%". Bear Form's threat stays the notes' 115% (its tooltips state none), and
  Moonfire, Wrath, Insect Swarm, Predatory Strikes, Naturalist and Genesis read as the engine has
  them. Pounce rank 3 now reads 186 over 18 sec (was 150) and is not cast by the engine.
  `tools/dev_notes_check.py` has the rows.
- The rest of the tree independent lines of the same notes, for Paladin and Mage (Forever
  preparation, from the notes alone: no row states them yet, so the reference keeps the frozen
  data). Paladin: Vengeance stacks up to 5 times (was 3; the 1/2/3% a stack is unchanged, and
  its new requirement of Seal of Command is a tree rule) and Two-Handed Weapon Specialization
  raises Holy damage as well as Physical, by the same 2/4/6% while a two-hander is in the main
  hand (a Holy heal is not damage and keeps its value; the threat cut came with push 113554).
  Mage: each missile of Arcane Missiles that lands rolls for Arcane Concentration, with the
  talent's chance and internal cooldown, and an Arcane Missiles cast that finds Missile Barrage
  up beside a Clearcasting from before leaves the Clearcasting standing (the cast's free pass is
  Missile Barrage's). The notes do not say whether the cast or each missile rolls; each missile
  is this engine's reading. Judgement of Fury's 4 to 3 sec is its taunt, which the sim does not
  model. Every other Druid, Hunter, Mage, Paladin, Priest and Warlock line of the notes is
  already in the engine (pushes 113531 and 113554, clients 70630 and 70707, and the first pass
  above) or does nothing in a sim. Not taken: Poised (the next Energy ability after
  the pull costs 10 less, about 10 Energy once a fight); Pounce (the engine does not cast it);
  Frost Blast's removal (a rotation may still cast it); Ignite from Flamestrike's ticks (the
  notes do not say a tick can crit, and only area rotations cast it); Gore Drinker (not
  modelled); and the end of the low rank proc penalty (the engine casts level 60 ranks and never
  applied one).
- The Warrior trees of the same notes, from the client's rows (the hotfix cache of 3 and 4
  November, build 70755 up to push 113596: wowsims/forever #841's regenerated store, which states
  the talent curves, and Wowhead's Forever talent calculator, which lists each tree's order and
  ranks; `prepare::trees_20261104` and `prepare::talent_ranks`). Forever's rules read the client's
  own order and the Go reference keeps the proto's. Arms keeps its order with Improved Tactical
  Mastery at 3 ranks (5/10/15 Rage, the same top value) and Bloodthrill at 2 (10/20%). Fury has 18
  talents, row then column: Booming Voice, Cruelty, Lingering Rage, Unbridled Wrath, Furious
  Precision, Piercing Howl, Blood Craze, Enrage, Dual Wield Specialization, Reckless Swings,
  Improved Execute, Improved Berserker Rage, Death Wish, Gore Drinker, Improved Intercept,
  Improved Whirlwind, Flurry and Bloodthirst. Raging Blows leaves, and its Rage discount on Cleave
  and Whirlwind with it (the engine never had Boundless Rage, Improved Cleave or Precision in
  Fury, and Iron Will is Protection's third talent, as it already was). Bloodthirst now needs
  Death Wish, a tree rule the engine does not check. Protection is unchanged. A string that does
  not fit is refused with the talent named ("Improved Tactical Mastery has 3 ranks, the string
  gives 5"; strings written for the old order that happen to fit are read in the new one, so an
  app must re-encode its Warrior builds when it moves to this layout). Flurry has 3
  ranks of 10/20/30% attack speed for 3 swings (the charge rules of the entry above are
  unchanged). Improved Whirlwind (1310315, the id Raging Blows had): Whirlwind's cooldown 1/2 sec
  shorter and 15/30% more damage to the closest enemy, which is read as the first target of each
  strike, the cast target, for both hands (the `whirlwind` effect's `closest_bonus`; the threat
  follows the damage), as upstream reads it. Reckless Swings (1329555): for 25% of base health,
  a 15 sec cooldown and a 1.5 sec global cooldown (SpellCooldowns row 102442, build 71619),
  the next 4 melee swings within 8 sec give 5 Rage
  (proc 1329554). The row's proc is each melee auto attack, so a landed white swing that dealt
  damage gives the Rage and spends a charge a spell batch window later, and Heroic Strike and
  Cleave do not count, as for Unbridled Wrath; upstream notes no one has checked in game which
  swings spend the charges. A rotation casts it by its id (`castSpell 1329555`), class spell
  `reckless_swings`. Spearing Strike deals 75% weapon damage and 150% against Giants and
  Dragonkin (rows; was 40% and 120%). Furious Precision is unchanged (4/7/10% off hand hit).
  Not simulated: Lingering Rage (the Rage decay out of combat) and Gore Drinker (healing). Not
  taken: Booming Voice's new cut to Piercing Howl's cost (Piercing Howl has no class mask here and
  no rotation casts it), and Defensive Stance's 80% and Defiance's 20% threat, which stay the
  notes' values although the 4 November store and Wowhead's tooltips still state 30% and 15%
  (`tools/dev_notes_check.py`).
- The launch client's Shaman Enhancement tree, Holy Shield's fourth rank, the Orc racial Command
  and the Mage's Clearcasting (the notes of 2 November 2026 and the live data of 4 November,
  Forever preparation; the reference keeps its own order and rows). The Shaman reads talent
  strings in the client's order (`prepare::talent_layout`, as the Druid, Hunter and Mage do), in
  which Wowhead's talent calculator moves Improved Ghost Wolf from the second row's last square
  to the fourth row's last, after Stormstrike, so the seven talents between it and its old place
  shift one square earlier; Elemental (Call of Thunder in Lava Burst's square, Lightning Mastery
  in Elemental Mastery's) and Restoration keep their positions. A string written in the old
  order reads wrongly when it fits the new ranks, so the app has to re-encode its saved
  Enhancement builds (the engine refuses only those that put more points in a talent than it has
  ranks, such as three in Shamanistic Focus, naming it). Holy Shield has a fourth rank
  (1239570, learned at 60, 240 mana, 221 damage and 30% block, the row build 70755 completes):
  a rotation that names it casts it, and one that names rank 3 (20928, 195 mana and 153 damage
  since push 113554) still casts rank 3. Command (20575) now has two effects on Wowhead's spell
  page: all effects of the Tamed Pet Passive +5% (the Hunter's pet, kept as the 5% on its
  damage) and "Modifies Damage/Healing Done" +5% on Firebolt and Lash of Pain alone, so an Orc
  Warlock's Imp and Succubus gain 5% on those two spells, added to their other damage
  modifiers, and its other demons nothing (it was 5% on every pet's damage; hotfix push 113702
  undid this, see below). Clearcasting is
  spent as the cast's effects apply rather than as it completes (wowsims/forever #831): an Arcane
  Missiles cast Missile Barrage pays for leaves it standing, and the check at completion found
  Missile Barrage already spent whenever it had been gained before the Clearcasting, which
  was 23 of 68 such casts in sixty seeded fights on the Arcane board.
- A damage bonus applied after the calculation is threat too (`threat_follows_damage_bonus`,
  Forever preparation), from MythicSim's Discord (26 October 2026, Vrelk: a Shadow Priest with
  no threat talents had less threat than damage). Improved Mind Flay's ramp, Ice Lance on a
  frozen target, Soul Siphon on Drain Life and Wrack, Amplify Curse on Curse of Agony and
  Incinerate on an Immolated target raise a hit's damage after its threat is worked out; the
  reference keeps the threat of the damage before the bonus, so Mind Flay made about 0.82
  threat per damage with no threat talents.
- A failed dot cast waits a reaction time before its recast (`resist_waits_for_reaction`,
  Forever preparation), from MythicSim's Discord (20 November 2026, WizardXeze: a resisted
  spell was cast again back to back). When the player's cast of a spell that keeps a dot on
  its target (Immolate, Corruption, Shadow Word: Pain, Mind Flay, Serpent Sting, Rend and the
  like) misses, is fully resisted, dodged or parried, the rotation cannot cast or queue that
  spell again until the player's reaction time has passed since the result landed, after any
  travel: the player sees the failure only as a dot that does not appear. A spell with no dot is
  left alone, since its next cast was already queued before the miss could be seen (a Smite or
  Searing Pain spammer keeps casting). The lock is the spell's, not the target's, and ticks and
  pets' casts never set it. The reference recasts the instant the result lands, so a missed
  Immolate began again with no gap.
- An auto attack keeps its swing time when the list of attacks is reordered under the pass
  that swings them (`moved_swings_stay_due`, Forever preparation), from a production Best Gear
  run that stopped with "cannot wait negative time" (27 November 2026, a Subtlety Rogue with
  Dragon's Call and Distracting Dagger). The simulation swings every due attack in one pass
  over a list, and taking an attack off the list moves the last one into its place. When the
  player's rotation runs under a swing and stops then restarts the player's own attacks (a
  Rogue's Vanish, then the Hemorrhage that breaks Stealth), the attack that was last, a pet's
  or the target's, lands in a place the pass has gone by. The reference never asks it for its
  time in that pass and forgets it until another attack is next due, so its swing lands late,
  with the player's next one. Dragon's Call's Emerald Dragon Whelp waits for its own swing,
  finds it in the past and stops the run. Under the rule every attack still on the list keeps
  its own time after such a pass, and one already due swings at once.
- A precast lands on the pull (`prepull_casts_finish_on_pull`, Forever preparation), from
  SimulationCraft, which executes its one harmful precombat action at 0:00 with its cast time
  skipped (docs/prepull-damage.md). A cast begun before the pull that haste or an early press
  would finish before 0:00 finishes on 0:00, ahead of the pull's first swings and rotation, as a
  player times a precast to the pull. The reference, like wowsims, finishes it early and drops
  its damage, which lands before 0:00: a Skyborne Balance Druid's 2% haste finished the -3.0 s
  Starfire at -0.06 s and lost its 1,533 damage, and the Hunter turret board's Aimed Shot at
  -2.5 s finished at -0.76 s for every race. Damage before 0:00 is still never counted.
- A prepull item swap stays on (`prepull_swap_stays_in_hand`, Forever preparation). A rotation
  that swaps to Swap1 before the pull (a Retribution Paladin's Manual Crowd Pummeler at -1 s)
  has that weapon in its hand at the pull: its damage and speed feed the first swing and every
  strike from 0:00, and the set stays on until the rotation swaps again, as the game never
  swaps back by itself. The reference keeps the Main set's weapon swinging through the prepull
  and registers a swap back to Main a nanosecond before the pull, so a prepull swap is undone
  before the first swing. A swap after the pull is unchanged.
- A channel is clipped by what the rotation would run with it ended (`channel_clip_walks_rotation`,
  Forever preparation). A channel with an `interruptIf` ends early only when the first action the
  rotation would then run is another spell, or a recast with `allowRecast` on. The look reads the
  rotation as it would run once the channel is gone: a group reference counts as the first ready
  action inside it, a running sequence as its current step, a sequence that is not running as
  nothing, the channel's own dot aura as down, and a cast row goes through the major cooldown gate
  as the rotation does. A Warlock's Wrack channelled from a Cooldowns group, or gated on its own
  dot being down, is therefore held to its sixth tick when nothing else would go first. The
  reference counts any ready group as another action and reads the aura as up, so it clipped that
  Wrack at its second tick and recast it every two seconds. The ticks `Channeled Ticks` reads are
  the ticks the dot has dealt since it was applied, in both rule sets: Missile Barrage's shorter
  missile interval drops when the cast completes, and a total rebuilt from the live interval read
  each missile as its number plus the ticks the buff had taken off.
- A Warlock's assigned curse on every target curses each target that lacks it
  (`assigned_curse_all_targets`, Forever preparation). `castWarlockAssignedCurse` with the target
  `AllTargets` casts the curse, without queueing, on the first target in target order that the
  Warlock's own curse or bane does not already hold in that slot, so a five target fight curses
  all five, one global cooldown each, and then moves on. A target holding the Warlock's other curse
  (Elements and Recklessness share a slot) or other bane (Agony and Doom) is skipped, not
  overwritten, and a raid Curse of the Elements that blocks the Warlock's copy counts as covered,
  so the action never loops on it. The reference builds no action for a set of units, so a cleave
  rotation asking for its curse on every target cast nothing (a player's Demonology five target
  sim, 30 November 2026). `AllPlayers` is still dropped in both rule sets.
- A multidot of a Warlock's bane leaves the Warlock's other bane alone
  (`multidot_keeps_other_bane`, Forever preparation). A target carries one bane of each Warlock,
  so casting Bane of Agony where the Warlock's Bane of Doom sits fades the Doom (`takeBaneSlot`),
  and in both rule sets a cast that names the target still does. A `multidot` or `strictMultidot`
  of a bane, though, passes over a target holding the Warlock's other bane, so Bane of Doom on
  the main target and a multidot of Bane of Agony put Agony on every other target and keep the
  Doom. The reference's multidot reads only its own dot, so a cleave rotation cast Agony over its
  Doom about 13 seconds in, and the Doom never dealt its hit (WizardXeze, 5 December 2026).
- Hellfire never burns the Warlock to death (`hellfire_health_floor`, Forever preparation). Each
  tick burns the Warlock's own health bar, which nothing refills in combat but the Warlock's own
  heals (Classic regenerates no health in combat; only the Troll's Regeneration keeps a tenth of
  it). A tick the health left cannot survive ends the channel before it is dealt, as a player
  stops channelling rather than die, and Hellfire is not cast again while the bar holds a tick or
  less. A solo levelling Warlock pays Life Tap's cost from its own health and skips the cast if
  it would use its last health. At level 60 the raid's healing covers the cost, which is booked
  in the damage taken metrics and leaves the bar where it was. The
  reference burns and taps past zero (Go, community #735), so a back to back Hellfire rotation
  channelled for whole fights at 0 health (a player's five target Demonology sim, 30 November
  2026: about 208 self damage a second against about 4,900 health).
- Healing potions and the Major Healthstone heal the drinker's own health bar (Forever
  preparation, `prepare::consumes::forever_instant_heal`), so a rotation can keep Hellfire going
  by using one at low health (WizardXeze, 4 December 2026). A rotation that uses one by item ID
  registers it as if the request listed it, since the sim lists only the picked potion and
  conjured item. Major, Superior and Greater Healing Potion and Major Rejuvenation Potion's health
  are the client's SpellEffect rows at 1.60.1.71346 (1750, 1000 and 650 with variance 0.5, 0.25
  and 0.25; 2000 with 0.2), which carry the 1 December 2026 hotfix's +25% and match the Wowhead
  Forever tooltips (Major Healing Potion "Restores 1313 to 2188 health"). The Major Healthstone
  restores a flat 1800: the 8 December 2026 hotfix ("All ranks of Healthstone healing increased
  by 25%", hotfix push 114672 moves spell 11732 from 1440 to 1800) and the Wowhead Forever tooltip
  ("Instantly restores 1800 life."); the alchemist's stone does not raise it. A potion shares the potion
  category's 2 minute cooldown, the healthstone the conjured category's with the Demonic Rune. The
  heal is a gain of health, outside healing taken modifiers and the healing metrics. The Major
  Discolored Healing Potion is left out, as 75% of its heal comes back as damage over time. The
  reference drinks a healing potion for nothing and refuses a listed healthstone.
- The Paladin tree and Holy Binding of live server hotfix push 113554 (30 October 2026, applied
  to client 1.60.1.70707 by DBCache, which wago.tools' tables do not carry), from upstream
  wowsims/forever #772 and #773's regenerated rows and Wowhead's Forever talent data (Forever
  preparation; the reference keeps the 70425 tree). The Paladin string reads in the client's order,
  17 talents a tree (`src/classes/paladin/prepare/hotfix_113554.rs`), and a talent above its new
  ranks or a longer tree is refused, so every 70707 string is. Twist of Light, Instrument of Law,
  One-Handed Weapon Specialization, Improved Seal of Fury and Voice of Truth are gone. Unsealed
  Wrath (1310735) stores the active seal in its Echo on each landed melee auto (15 sec, 3 stacks)
  and a swing under a different seal spends every other Echo, each stack a roll of its seal.
  Swift Judgement is a second Judgement on its own 60 sec cooldown. Shieldsworn takes 4 sec off
  Holy Strike, whose landed hits fire the active Holy Shield without a charge and Shield
  Specialization's mana without its cooldown. Conviction is 2/4/6% crit with every spell and
  attack. [Holy Power](https://www.wowhead.com/forever/spell=5923?def=134816&rank=5)
  increases a critical heal's bonus by 10% per rank. At five ranks a heal worth 1,000 before
  overheal crits for 1,750. Two-Handed Weapon Specialization also cuts all
  threat 7/14/20% with a two-hander; Champion of the Light is 5 ranks of 12% of Intellect and 0.2
  sec off Hammer of Wrath; Righteous Fury adds 33% to all threat; Vindication gives the paladin no
  attack power; Sacred Duty's Stamina becomes 5/10 sec off Forbearance; Holy Shield's ranks deal
  and cost what the rank below did (Rank 3: 153 damage for 195 mana). Divine Precision 4/8%,
  Improved Seals 3-15%, Reverence 15/30%, Spiritual Focus 14-70%, Redoubt 6-30%, Shield
  Specialization 15/30% and 50/100%, Improved Righteous Fury 3/6/9%, Iron Creed 10-30% and
  2-6%, Boundless Light 15/30% Holy Shock heal crit. Oath of Light is a castable spell (below), and
  Boundless Light holds on a Holy Shock heal only while the Oath is not on the heal target;
  Light's Vigil, now friendly only, refuses a rotation that reaches it, since its party
  heal is not modelled yet; Shieldsworn's spell block, Stoicism and Turn Evil change nothing
  the sim models. Holy Binding (1328569) takes Binding Heal's field: a healer Priest's Flash Heal
  heals the priest for half its gross amount under spell 1328570. The copy inherits the amount
  of a critical Flash Heal, counts as a hit, and has its own overhealing. Binding Heal's ranks leave the tree.
  [Flash Heal and Holy Binding events](https://forever.warcraftlogs.com/reports/D3RZKywtWmH4dL29?fight=27&type=healing&source=22&view=events).
  The self-heal's default overhealing share uses 142,084 overhealing and 19,721 effective
  healing pooled from the [Onyxia](https://forever.warcraftlogs.com/reports/pRMmZV3fN6F9GngH?fight=4&type=healing),
  [Chillhowl](https://forever.warcraftlogs.com/reports/xDzj7yd9c2BNCbFG?fight=7&type=healing)
  and [Bandalar](https://forever.warcraftlogs.com/reports/cBjFZaygxPNL7dV1?fight=6&type=healing) kills.
  Shadow Word: Death's backlash (10% to 30% of maximum health) is self damage the sim does not
  deal.
- Oath of Light (1328548) and Bloom (1328621), the two healer talents of hotfix pushes 113554 and
  113531, from the client text and the rows the pushes carry (wago.tools has neither, and
  upstream wowsims/forever models only the Oath). Oath of Light is an instant 8% base mana cast
  that swears a 5 minute Oath on the heal target, which is the player in the healer model and
  stands for the tank; while it holds, each Holy Light heal that reaches the tank heals 400 more,
  each Flash of Light 115 and each Holy Shock 229 (the rows' 6.67, 1.92 and 3.83 a level at
  level 60), added to the heal's base amount before healing power. The sim heals "a player who
  needs it". By default a heal reaches the tank with the tank's share of the party's hits under
  `prepare::party_damage` (5 in 9, `party_damage::tank_share`, carried as the effect's
  `holder_share`). Level 60 Holy Paladins on Onyxia use the raid estimate below.
  The rest reach players without the Oath, get no bonus and, for Holy Shock,
  keep Boundless Light's crit, which the aura takes off the tank's. A rotation casts it on the
  player (`castFriendlySpell` before the pull, `castSpell` in the list) and again before it ends.
  Bloom heals the target of a Rejuvenation or Regrowth that ends by its duration for 100% of the
  druid's Spirit. The triggered heal is spell 1328622. In these two Forever reports a normal
  Bloom of 487 or 498 corresponds to a critical heal of 730 or 747. The simulator rolls the
  healing crit at expiration and applies its direct-heal overhealing estimate. When a new
  cast goes to another recipient, the original keeps its own tick and expiration times.
  Forever Swiftmend heals for the full duration of the Druid's own active Rejuvenation
  or Regrowth. When both are active, it copies the larger full-duration heal. The
  snapshot already includes the Druid's healing talents. Swiftmend rolls its own
  crit and applies the recipient's healing modifiers once. Across 18 Onyxia kills,
  all 62 matched noncritical casts with both high ranks active were within 2% of the
  larger total. The original tick clock and natural Bloom continue. Blizzard corrected
  the tooltip in November. Across seven Onyxia kills, individual cast and healing events
  showed the next Rejuvenation tick on schedule in 55 of 55 eligible cases and the next
  Regrowth tick in 48 of 48. Both effects were active for some of the 81 distinct casts.
  [Restoration Druid spell guide](https://www.wowhead.com/forever/guide/classes/druid/restoration/overview-pve-healer),
  [Blizzard's November 2 notes](https://us.forums.blizzard.com/en/wow/t/2360696/1),
  [Rejuvenation and Regrowth on Onyxia](https://forever.warcraftlogs.com/reports/DkhmX7WZzGvdTqY3?fight=13&type=healing&source=8&view=events).
  Only ticks and expirations reached before the fight ends contribute. The sim does
  not model dispels or individual raid assignments.
  [Onyxia healing events](https://forever.warcraftlogs.com/reports/pRMmZV3fN6F9GngH?fight=4&type=healing&source=33&view=events),
  [Chillhowl healing events](https://forever.warcraftlogs.com/reports/xDzj7yd9c2BNCbFG?fight=7&type=healing&source=2&view=events).
- Level 60 rank 3 Prayer of Mending on Onyxia can trigger when its holder takes damage or
  receives a direct heal. Across seven public kills, 1,046 of 1,358 observed triggers on
  rostered players followed a direct heal within 100 ms with no damage in that interval.
  Multiple heals often arrived close together and were followed by long gaps. The sim samples
  the time from a randomly chosen instant to the next qualifying event on the holder. At each
  second up to the buff's 30-second duration it uses the median probability across raids,
  weighting players of the same role equally within each raid. A wait beyond the last bin
  expires the buff. The cast still starts on the tank and jumps within the modeled party.
  [Rank 3 client tooltip](https://www.wowhead.com/forever/spell=1240827/prayer-of-mending),
  [training kill healing](https://forever.warcraftlogs.com/reports/79KnVcdWJhAzrbfR?fight=2&type=healing&view=events),
  [same kill damage](https://forever.warcraftlogs.com/reports/79KnVcdWJhAzrbfR?fight=2&type=damage-taken&view=events).
- The generic healer party has five members. Damage arrives randomly, about once a second
  on the tank and once every five seconds on the other four. Outside the measured rank and
  encounter, Prayer of Mending uses these hits for its triggers and moves to another player
  with a fresh 30 seconds after each heal. At a ten-second recast interval about three of five
  charges heal. Chain Heal lands on the tank and jumps
  only to members hit in the last four seconds, 2.72 players a cast on average. Holy Priest
  healing falls about 13%, Restoration Shaman's about 0.5%. Recalibrate the rates once the logs
  reach these heals. The reference heals every charge and jump at once. The prepared `heals`
  effect carries `party`, and each such heal `smart` (`src/prepare/party_damage.rs`).
- Burst healing, a MythicSim measure rather than a game mechanic: a healer sim reports, beside
  its healing per second over the fight (sustained, which its mana spreads thin), the most it
  heals in any ten seconds of each fight over ten seconds (burst), counted as healing per second
  is: heals, ticks and shields on the healer, less overhealing. Ten seconds is a judgement: a few
  casts and a heal over time's ticks, short enough that mana does not decide it. The fixtures'
  bursts run 3 to 4.7 times their healing per second. The prepared player carries
  `burst_window`, and the report's player `burstHps` (`src/prepare/burst_hps.rs`,
  `src/core/fight/burst.rs`). The reference, like Go, reports none.
- A healer's gear, from the client rows (1.60.1.70425): the reference counts many healing items
  and set bonuses for nothing, as it registers neither them nor their sets, and Rust refused a
  healer wearing a set it registers but whose listener Rust left unclaimed. In a healer sim,
  Forever preparation (`src/prepare/healer_gear.rs`) reads the bonus rows (ItemSetSpell, through
  `tools/forever_set_spells.py`) of every set the reference does not register: healing power,
  spell damage, mana per 5 seconds, spell crit, stats, casting regeneration and spell mods, as
  Vestments of Prophecy's Flash Heal and Prayer of Healing bonuses, Vestments of Faith's Renew
  cost or the PvP sets' healing; procs and conditional bonuses are left out. It adds the healing
  bonuses the reference leaves empty: Stormrage Raiment's Regrowth cast time and Rejuvenation
  duration, The Earthfury's Mana Surge (a 25% chance after Healing Wave or Lesser Healing Wave to
  regain 35% of its base cost) and Healing Wave jumping to two more players at 20% of the heal
  before each, and The Ten Storms' 30% more Chain Heal past the first player. It wires the healing
  idols and totems (Idol of Health, Idol of Longevity, Idol of Swiftness, Totem of Life, Totem of
  Flowing Water, Tidal Totem, Totem of Urgency) and Hazza'rah's Charm of Healing and Wushoolay's
  Charm of Nature, whose use gives their rows' cast time and cost mods for 15 seconds. And it
  claims Sudden Insight (Vestments of the Devout and Magister's Regalia, 5 pieces: a cast's 5%
  chance at 200 mana) and The Furious Storm (The Elements 5, The Five Thunders 4: a cast's 4%
  chance at 65 spell power for 10 seconds), which the reference registers. Totem of Life's 80 is
  added to Lesser Healing Wave's roll, as the reference adds Libram of Light's to Flash of Light.
  More set and item bonuses that need the fight: Vestments of Faith's Armor of Faith (a Greater
  Heal crit shields its player for 500) and Epiphany (a cast's 5% chance at 24 mana per 5
  seconds for 30 seconds), Dreamwalker Raiment's Healing Touch crit returning 30% of its cost,
  Vestments of Transcendence's rank 5 Renew on each Greater Heal, and Idol of Rejuvenation's 5%
  on Regrowth's direct heal while a Rejuvenation of the druid's is up (read as "on a target
  under your Rejuvenation", since heals land on whoever needs them), Garments of the Oracle (3:
  a heal's 20% chance to heal the healer for 10% of it), Rotmender's Raiment (5: a heal's cast
  has a chance, at most every 2 seconds, to put up Rotmending's 40 every 3 seconds for 15
  seconds, counted at once; the chance is 1.6 a minute of the heal's cast time, at least 1.5
  seconds, so 4% for an instant and 8% for a 3 second cast, and a shield rolls nothing. The
  trigger row states 100% beside a tooltip that says "a chance"; the rate is counted from public
  combat logs of 15 to 18 November 2026, 261 procs in 5,230 heal casts of 27 wearers, 1.60 (1.42
  to 1.79), `validation/2026-11-19-rotmending-rate.json`), The Earthshatterer (4: the party's Mana Spring 25% stronger; 8: Lightning Shield's 15
  mana per 5 seconds, read as kept up) and Redemption Armor (4: Lay on Hands 12 minutes sooner).
  [Idol of Synthesis](https://www.wowhead.com/forever/item=272429/idol-of-synthesis)
  takes one second off Swiftmend's cooldown for each of the Druid's periodic heals on
  its target when cast. The sim counts at most one rank each of Rejuvenation, Regrowth
  and Wild Growth. It assumes these spells overlap on the recipient even when the rotation
  spreads heals across players. Wild Growth cannot supply the heal Swiftmend copies.
  On use, Blessed Prayer Beads heal for 648 and Enamored Water Spirit's totem restores 33 mana
  every 2 seconds for 24 seconds; Wushoolay's Charm of Spirits, a Lightning Shield trinket, is
  worn without effect. Bonuses that help only the heal's target (Dreamwalker's Rejuvenation
  mana, Totemic Power, Holy Power, Totemic Power's armor) change nothing the healer heals, and
  The Eye of Divinity has no effect in Forever (its tooltip is flavour text).
  The healer trinkets on use: Talisman of Ascendance, which the reference registers, stacks
  Ascendance on each landed heal; Zandalarian Hero Charm, which it does not, starts at twelve
  stacks of 17 spell damage and 34 healing (its tooltip; the row is a dummy) and loses one each
  spell cast; Scarab Brooch shields the player each direct heal lands on for 15% of the healing
  it did, counted on the item; Natural Alignment Crystal gives heals and their ticks 20% and
  spells 20% more cost. A stacking trinket whose stacks only melee or ranged hits move, as Badge
  of the Swarmguard, is worn without effect. The prepared effects are `mana_on_cast`,
  `spell_mod_aura_on_use`, `stacking_cd_on_use`, `shield_on_heal` and the heals' shapes; a sim
  that is not a healer's keeps the reference's gear (`tests/healer_gear.rs`), except for the set
  rows below.
- Damage and tank sims read the same client bonus rows of the sets that neither the reference
  nor a client set module owns (`src/prepare/client_set_rows.rs`, since 18 December 2026). Before
  then they counted for nothing outside a healer's sim. They include 43 of the 60 Premier PvP
  sets of 16 December 2026: the Threads, Regalia, Raiment and Vestments variants and most
  Sanctuary, Aegis, Refuge, Investiture, Wildhide, Vindication, Earthshaker, Wartide and
  Thunderfist variants. A bonus is applied whole or
  not at all. A plain stat row (stats, spell damage and healing, attack power, ratings,
  resistances, mana per 5, hit and crit) goes through the client parser. A few rows have their own
  handler, because their spell mods name the client's class masks and the engine registers those
  spells with its own: Immolate Cast Time Reduction (23047, 0.2 seconds off Immolate's cast and
  its global cooldown), Shaman Shock Crit Bonus (22804, 2% crit on Earth, Flame and Frost Shock)
  and Feral Move Speed Increase (23218, 15% passive movement speed in Bear Form; Cat Form's own
  25% stays the best). Blink, Gouge, Psychic Scream and Hammer of Justice cooldown and duration
  rows name spells the engine does not register and change nothing. Any other row (procs, dummies,
  class scripts) is not applied, and the app marks it "Not simulated" from the same rule. Every
  bonus of the 43 Premier sets is modelled (`client_set_rows` tests,
  `tests/forever_premier_set_bonuses_20261218.rs`).
- Lesser Heal, Heal, Greater Heal, Flash Heal and Renew keep their full healing power
  coefficient through 17 levels above the rank's spell level. Each further level takes off
  5% of the original coefficient, down to 10%. The base roll or tick stays the same.
  This rule fits level 60 Forever logs. Its use below 60 is an extrapolation.
  In 16 additional Onyxia kills, 31 Holy Priests used lower ranks. Across 51 Priest and
  rank pairs (869 normal hits or ticks in the first 600 seconds), mean absolute error in
  the average amount including overhealing fell from 282 to 11.4. For example,
  [Lesser Heal 1](https://forever.warcraftlogs.com/reports/NYJ3FZhRfPvbWq6T?fight=10&type=healing&source=34&ability=2050&view=events)
  averaged 92.4 against 91.3 expected, and
  [Renew 6](https://forever.warcraftlogs.com/reports/QX6LThJFNAGkapDx?fight=15&type=healing&source=63&ability=6078&view=events)
  ticked for 216.0 against 213.8 expected. The comparison uses the gear worn at the kill
  with assumed buffs. Party heals, shields and Prayer of Mending keep their own rules.
- A healer's spells past its heals, from the client rows (1.60.1.70425): the reference has no
  heal for them. A Discipline priest's Penance heals at once and once a second for two more,
  each the bolt row's heal, and deals no damage. A Restoration druid channels Tranquility, its
  periodic heal on the party of five every 2 seconds for 10 seconds, on a 5 minute cooldown.
  Nature's Swiftness (the Druid's and the Shaman's) makes the next heal with a cast time instant,
  and that cast spends it. Water Shield's three globes are each spent, at most once every 3.5
  seconds, by a direct heal of the shaman's that crits, for 2% of the maximum mana (the 16
  October 2026 beta notes); the globes taken spell hits spend are not modelled, since the healer
  takes none. The prepared effects are `instant_cast_aura`, the shaman's `water_shield` and the
  heals' channel shapes (`tests/healer_spells.rs`).
- Nature's Swiftness on a damage Shaman (client 16188, 1.60.1.70938): a rotation that casts it
  makes the next Lightning Bolt or Chain Lightning instant, and that cast spends it. The row
  lasts until spent (DurationIndex 21, one charge), so under Forever's rules the aura stays up
  for an Elemental or Enhancement Shaman too; before, the gate refused such a rotation
  (`tests/forever_rules_20261117.rs`).
- Healing Wave, Lesser Healing Wave and Chain Heal use the full healing power coefficient
  through 17 levels above the rank's spell level. Each further level takes off 5% of the
  original coefficient, down to 10%. The base roll, Chain Heal's jump multipliers and
  Riptide's first target bonus stay the same. The evidence is from level 60. Lower
  character levels use the same rule by extrapolation.
  In 33 additional Onyxia kills, 37 of 67 Restoration Shamans used affected ranks in
  the first 600 seconds or through the kill. Compare each Shaman's mean normal amount
  per rank including overhealing with the gear at the kill and assumed buffs. Across
  58 comparisons (1,090 events), the rank change alone cut mean absolute error from
  192.8 to 28.5. The gain varied by rank. Nine of the 19 comparisons on Healing
  Wave 7 were worse.
  [Healing Wave 6](https://forever.warcraftlogs.com/reports/RZyKXMprBzwDxPFV?fight=8&type=healing&source=19&ability=959&view=events)
  averaged 917.8 against 892.1 expected and
  [Lesser Healing Wave 2](https://forever.warcraftlogs.com/reports/gPbafHnckJrNZFhD?fight=9&type=healing&source=7&ability=8008&view=events)
  averaged 317.7 against 323.6 expected. For
  [Chain Heal 1](https://forever.warcraftlogs.com/reports/gPbafHnckJrNZFhD?fight=9&type=healing&source=7&ability=1064&view=events),
  count only the cast target within 100 ms, after the first 20 seconds and without a
  Riptide cast by the same Shaman on that player in the previous 20 seconds.
- Healing Way (29206) multiplies the Healing Wave amount including Purification
  (16178). At full ranks the multiplier is 1.25 times 1.10. The client gives the
  individual bonuses. The stacking rule is inferred from normal hits at full
  ranks and applied to the smaller bonuses at lower talent ranks too.
  On 16 further Onyxia kills, 37 Shamans had both talents at full rank. Keeping
  the rank change above, compare mean Healing Wave amounts including overhealing
  for each Shaman and spell rank with at least five normal hits. Mean absolute
  error fell from 43.0 to 21.4 across 20 comparisons (382 hits, 13 kills).
  [Healing Wave 7](https://forever.warcraftlogs.com/reports/Rv7MrhFVgcPNf4p2?fight=5&type=healing&source=25&ability=8005&view=events)
  averaged 1707.0 against 1669.1 expected and
  [Healing Wave 9](https://forever.warcraftlogs.com/reports/d7rg3jz2QybY9X6J?fight=1&type=healing&source=8&ability=10396&view=events)
  averaged 2640.6 against 2607.7 expected. Assumed buffs and variation in the
  base roll limit the comparison. Overall effective HPS error barely changed.
- A healer Priest's talents that read a heal's target or its history, from the client rows and
  tooltips: Divine Aegis (431622) turns each crit of a direct heal, Penance's bolts and Prayer of
  Mending's charges into an absorb of 5%, 10% or 15% of the heal, counted as the absorb aura's
  (431624) shielding; the share is taken before the overhealing share comes off and the absorb
  is full, like Power Word: Shield's. A heal over time never shields. Renewed Hope (425280) gives
  Lesser Heal, Heal, Greater Heal, Flash Heal and Penance 2% crit a point on a member of the
  party with Weakened Soul (6788, 15 seconds) and cuts that debuff by 1 second a point: a heal
  goes to a member at random in proportion to the party's hit rates (the assumption above), and
  Power Word: Shield goes to the first member in the party's order without the debuff. Litany of
  Light (1317006) returns 5% or 10% of a heal's base mana cost when the heal before it was a
  different spell, not another rank of the same one. Desperate Prayer (19243) is a self heal at
  no cost on a 10 minute cooldown that a rotation casts when it names it. The prepared effect is
  `priest_heal_talents`, and a heal's `crit_absorb` (`tests/healer_spells.rs`).
- The Priest part of Blizzard's hotfixes of 15 December 2026, from the live rows (push 115007,
  client 1.60.1.71427): Penance's heal bolts have twice their base points at every rank (850 at
  rank 4, was 425; the 19% coefficient and the damage bolts are unchanged), and Soul Warding
  takes 60% (was 15%) off Power Word: Shield's mana, added to Mental Agility's 10% as cost
  percents are. With the shield that cheap and without its cooldown, Weakened Soul is what limits
  it: a member of the party of five with the debuff takes no shield, so with Soul Warding the
  spell cannot be cast while all five have it, until one runs out or Renewed Hope cuts it away.
  Without Soul Warding the 4 second cooldown leaves at most four members with it. An Onyxia fight
  and a request with more than five players heal a raid, where one priest always finds a player
  without it. The prepared field is `priest_heal_talents.soul_warding`. "Power Word: Shield: This ability now benefits from Power Infusion": a shield
  already took every healing done multiplier here, Power Infusion's 20% included, so nothing
  changes. Power Infusion lands on the priest as well when a raid assigns it to another member
  ([raid.md](raid.md)); cast on the priest, as every single player sim does, it is the one aura
  it was. (`tests/healer_spells.rs`, `tests/raid.rs`.)
- Healer talents past the heals, from the client rows and Forever's tooltips: Riptide's third
  effect makes a Chain Heal cast directly on its target heal 25% more. Both jumps fall off
  from that boosted amount. In one [Onyxia cast sequence](https://forever.warcraftlogs.com/reports/QbfpWYMJrR69Ny7P?fight=2&type=casts&source=34&view=events),
  the shaman cast rank 3 on the same player at 172.458 and 176.821 seconds, applying
  Riptide at 172.829. The [gross heals](https://forever.warcraftlogs.com/reports/QbfpWYMJrR69Ny7P?fight=2&type=healing&source=34&view=events)
  were 1015, 506, 244 before and 1251, 621, 321 after, including 641 overhealing on
  the boosted first player. Across 339 three-player noncritical casts in 66 Onyxia reports
  with the shaman's recent Riptide on the first player alone, median jump amounts were
  49.9% and 24.9% of the first heal. See `tests/healers.rs` and `tests/healer_talents.rs`.
  The sim still assumes Chain Heal starts on the holder while the shaman's Riptide is up.
  This can overstate healing when switching targets. Casting Chain Heal leaves Riptide active.
  The prepared effect is the heal's `hot_bonus`. Genesis (1223081) gives 2% a rank to the periodic healing
  of Rejuvenation, Regrowth and Wild Growth. Swiftmend inherits Genesis through its
  copied periodic snapshot.
- Mana Tide Totem and Light's Vigil, the last two healer talents, from the client rows.
  The Restoration shaman's own Mana Tide Totem (rank 4, 1325256; Forever's rules, the talent
  taken) costs the row's 60 mana, stands 13 seconds on a 5 minute cooldown and gives its Mana
  Tide row's (1325257) 290 mana every 3 seconds to its group; the sim models the shaman's own
  mana, as MP5 the way Mana Spring Totem's ticks are (483.3 MP5 for 13 seconds, 1,257 mana
  against four whole ticks' 1,160), the same MP5 as the raid's external Mana Tide Totem option,
  which it stacks with. It stands in the water totem slot: its cast ends a Healing Stream Totem
  and its heals over time, and a Healing Stream Totem cast ends it, so a rotation recasts neither
  while the other stands. A cast takes no target. Light's Vigil on an ally (rank 3, 1311595 at
  level 60; push 113554, the Holy Paladin healer sim) costs the row's 1,340 mana on a 1.5 second
  cast with a 6 second cooldown and puts a 30 second vigil on the player, one at a time; the next
  Holy Shock heal on the player spends it, triggers no cooldown and heals the player and the four
  others of the party for 704 plus 0.143 of healing power, each with its own roll and crit (Holy
  Power's crit healing reaches it and a group heal's overhealing share comes off; Healing Light
  does not, as its mask omits the vigil, and Illumination does not, since the heal has no cost
  to refund). The enemy strike and the refund are gone. Any other build's rotation that casts it is
  refused as before. The prepared effects are `mana_tide_totem` and `lights_vigil_ally`
  (`tests/healer_talents.rs`).
- Chance on hit items with no stated rate, a MythicSim assumption: Blizzard states no rate for
  them. Their client trigger rows read `ProcChance` 101, the server's "chance on hit" sentinel,
  with no procs per minute, and the reference leaves them unregistered (its generator's "states
  no rate" blocks, and rows it had no constructor for), so a sim wearing Seeping Willow,
  Empyrean Demolisher or Felstriker ran as if the effect did not exist and said nothing. Forever
  preparation registers them from those blocks and the client rows (`CHANCE_ON_HIT_ITEMS`,
  `tools/rust_item_effects.py`) at the rate Classic servers give a `ProcChance` of 101: 1.8% per
  landed hit for each second of the hitting weapon's speed, 1.08 procs a minute. A weapon procs on
  its own hits, special attacks included; any other item on the wearer's landed melee and ranged
  hits; spells never. A damage over time the proc puts on alone rolls the magic hit as it goes on
  where it is magic and its ticks deal their amount, one around the wielder goes on every target,
  and one a missile carries goes on as the hit lands, its flight not modelled.
  `docs/forever-chance-on-hit.md` lists the items by kind and those left out with the reason
  (crowd control, threat, mana, heals, debuffs only a tank feels). A wearer buff that changes
  stats (Destiny's Strength, Quel'Serrar's Armor and Attack Power, Ragehammer's Attack Power) is
  a stat aura, so its stats reach the runtime and a tank's swing rolls are read with it up
  (`chance_on_hit_stat_auras`, `src/prepare/export_items.rs`). Quel'Serrar's Sanctuary (22850)
  also grants 13 Defense (`A_MOD_SKILL` of skill line 95), which the effect parser leaves out;
  it is added to the buff (`src/prepare/forever_items.rs`). A tank's swing rolls read it, and
  the stat aura combinations carry the crit the player takes when one changes it, which the
  runtime sets on a Goblin Sapper Charge's hit on its thrower. Its 36 melee Attack Power against
  Dragonkin (aura 102, creature mask 2) is a `mob_type_bonus` with `melee_attack_power` while the
  buff is up and every target is Dragonkin; ranged attacks do not read it.
- Arcane Concentration at the Arcane Missiles channel start and on Flamestrike's ground ticks,
  from Forever combat logs: Clearcasting came from 8.9% of 347 channel starts, and 45.3% of
  5-missile channels gained it, against 46.9% expected with a roll at the start and 41.0%
  without; and from 13 of 82 Flamestrike ticks, once a tick however many enemies stood in it.
  Under Forever's rules the channel rolls once as it starts, after the cast has spent any
  Clearcasting it found, so a start proc is a fresh one for the next cast, and each ground tick
  rolls once after the first enemy it lands on. Both share the talent's 1 sec cooldown
  (`tests/classes/mage/arcane_concentration.rs`). The reference rolls on neither.
- The WoW: Forever hotfixes of 9 November 2026 (posted 10 November), read line by line. One
  changes a number here: "Arcane Concentration's activation chance now correctly splits across
  the cast and every bolt (was granting 10% on cast and per bolt)", which is the full chance at
  the channel start and on each missile that the combat logs above showed. Under Forever's rules
  the start of an Arcane Missiles channel and each of its missiles now roll an equal share of the
  talent's chance, one over the start and the channel's missiles together (a sixth each on a
  five missile channel), so a channel gains Clearcasting at about the talent's chance where
  nearly half of them did. The notes give no shares; equal ones are assumed until logs after the
  hotfix say otherwise. Every other spell's roll and the Flamestrike ground tick's keep the full
  chance. The other class lines need nothing: Natural Instinct already reaches every Druid
  ability, Lacerate and Pounce included; Incinerate is registered only with its Destruction
  talent; Lightning Overload's Lightning Bolt copies already deal half their rank's damage, as
  the talent says; a Flamestrike ground tick never spent Clearcasting here; and Gloves of Holy
  Might's proc is modelled as its tooltip states.
- A Hunter's pet swings at its owner's melee and attack speed, from Forever combat logs: the pet
  swung every 1.965 s under its owner's 2% Wind Blessed, 1.40 s under Rapid Fire's 40% and 1.08 s
  with its own Frenzy as well, so the two multiply, and the owner's ranged haste (ranged Quick
  Shots) left it at 1.965 s. Each change reached the pet at its next 5.25 s stat heartbeat and
  rescaled the swing under way. Under Forever's rules the owner's speed at the summon (Wind
  Blessed, Battle Squawk's stacks) is in the pet's swing from the pull, and each later change of
  the owner's melee or attack speed (Rapid Fire, Battle Squawk's expiry, Aspect of the Beast's
  Quick Strikes, attack speed procs and trinkets) reaches the pet at its next heartbeat
  (`tests/classes/hunter/pet_melee_speed.rs`). The reference's pet keeps its own speed.
- Stat aura combinations up to 16 bits, where the reference refuses past 14: an Orc
  Enhancement Shaman with Jom Gabbar takes 15 (the totems, the swap, the imbues and the potion
  10, Blood Fury 1, Jom Gabbar's stacks 4). Each bit doubles the reset simulations: 15 bits
  prepare in about 5 seconds (`src/prepare/stat_auras.rs`).
- The Black Book (19337) as the Forever client states it: Blessing of the Black Book (23720)
  lands on the demon that is out, every effect of its row on the pet, 100% more damage done in
  every school (aura 79) and 100% more armor (aura 101) for 30 sec, and the item's use is on a 5
  minute cooldown and its category's 30 seconds (client 70707 ItemEffect 102765). The pinned
  reference registers Classic's book instead (200 spell damage, 325 attack power and 1600 armor
  on each demon, a 3 minute cooldown, a warlock aura no effect describes), which the reference
  rules keep and still refuse. Under Forever's rules the use waits for a demon out and doubles its
  damage (`black_book`, `src/classes/warlock/prepare/items.rs`); the armor is read by nothing, as
  nothing swings at the demon.
- Forever's Engineering ammo, from the Wowhead Forever tooltips: Swiftfeather Arrow (274387) and
  Swiftstrike Shot (274388), item level 65 and requiring level 60, each "Adds 24.5 damage per
  second". The reference's ammo stops at Miniature Cannon Balls, so the request schema adds them
  to `HunterOptions.Ammo` as `SwiftfeatherArrow` (13) and `SwiftstrikeShot` (14)
  (`src/contracts/request/schema.rs`), leaving `data/proto-schema.json` as the pinned reference
  wrote it. They are data, not a departure, so both rule sets add the 24.5.
- Shadow Oil, from the client 1.60.1.70707 data: item 3824 (use spell 3594, level 24) puts
  temporary enchantment 25 on a melee weapon, a proc effect at the 15% its `EffectPointsMin`
  states, casting spell 350026, a Shadow Bolt of Shadow damage that rolls 52 plus 0.9 a level with
  0.15 variance and takes 0.56 of spell power. It is Frost Oil's twin (item 3829, use spell 3595,
  enchantment 26, 10% of Frostbolt 350025, the fork's patch 126): a flat chance on each landed hit
  of the oiled hand, not procs per minute, with no proc manager, so `mhImbueId` and `ohImbueId`
  take 3594 or 3824 as they take 3595 or 3829, the oil on the main hand's swap weapon follows the
  item swap as Frost Oil does, and each oiled hand has its own listener (`Shadow Oil (main hand)`,
  `Shadow Oil (off hand)`) with the bolt's row `ProcChance` as its chance. Each listener has a 10
  second internal cooldown the client rows do not state: in public Forever combat logs (dungeon
  zone 3000, six Paladins with Shadow Oil, read 5 December 2026) none of 262 gaps between two of
  its Shadow Bolts is under 10 seconds (shortest 10.09, median 23.0), while Frost Oil's Frostbolt
  has 224 of 356 gaps under 10 seconds, so Frost Oil keeps none. The Go reference has no
  Shadow Oil and ignores the id, so both rule sets register it, as with the ammo above
  (`src/prepare/proc_oil.rs`, `tests/classes/proc_oil.rs`). Forever's rules give neither oil's
  bolt a share of spell power since 22 December 2026 (below).
- [Minor Mana Oil](https://www.wowhead.com/forever/spell=25118/minor-mana-oil)
  applies weapon enchant 2624. The [Forever item](https://foreverdb.net/item/20745-minor-mana-oil)
  requires level 20 and grants 10 healing power and 5 mana per five seconds. Use spell 25118
  and item 20745 identify the oil in a request, including on a swapped main-hand weapon.
- [Lesser Wizard Oil](https://www.wowhead.com/forever/spell=25119/lesser-wizard-oil)
  applies [weapon enchant 2626](https://zephras.com/forever/enUS/enchantment/2626/).
  In Forever it grants 16 spell damage and 16 healing power while the weapon is equipped.
  Both [the crafted oil](https://zephras.com/forever/enUS/item/20746/) and
  [item 287979](https://zephras.com/forever/enUS/item/287979/) apply this enchant.
- Wizard Oil and Lesser Mana Oil, from the client 1.60.1.71139 data. Wizard Oil (item 20750, use
  spell 25121) puts enchantment 2627 on the weapon, whose spell 25111 raises damage done (aura 13)
  and healing done (aura 135) by 24 each, schools 126; the reference adds the 24 spell damage alone.
  Lesser Mana Oil (item 20747, use spell 25120) puts enchantment 2625, whose spell 25115 restores 10
  mana every 5 seconds (aura 85) and raises healing done by 20 (aura 135); the reference does not
  register it. Under Forever's rules Wizard Oil adds the 24 healing as well and `mhImbueId` takes
  25120 or 20747 for Lesser Mana Oil; the Go reference keeps its own rows. Brilliant Wizard Oil and
  Brilliant Mana Oil stay as they were: their recipes need the Zandalar Tribe, which Forever does
  not offer yet, so these two are the oils a healer can make (`src/prepare/consumes.rs`,
  `tests/forever_rules_20261205_oils.rs`).
- Oil of Immolation, from the client 1.60.1.70707 data: item 8956 (level 31) uses spell 11350
  "Fire Shield", a 15 second aura with a periodic trigger spell effect every 3 seconds that casts
  spell 11351 on the user, a Fire school damage effect of 50 base points (a flat 50, no spell
  power) on the enemies within 5 yards of the caster. The use has no cooldown and no global
  cooldown, and its category (79, 3 seconds) is not the potion category (4), so it shares nothing
  with the potions. Neither row is in the pinned game data, so `src/prepare/oil_of_immolation.rs`
  restates them as literals. A request opts in with `consumables.oilOfImmolation: true`, a
  Rust-only boolean of the consumables message (`FOREVER_FIELDS` in
  `src/contracts/request/schema.rs`, field 1000; the Go reference refuses it as an unknown
  field). The character uses the oil 0.5 s before the pull, so the shield is up at the pull, and
  again each time the shield ends, all fight. Every 3 seconds from each use (the first tick 2.5 s
  into the fight), the fifth on the moment the shield ends, spell 11351 deals its 50 as a magic
  hit with a crit to every target, rolled for each target in turn, and shows in the actions as
  spell 11351; the shield's uptime shows as aura 11350 ("Oil of Immolation"). The client rows
  have no tick at the moment of the use (no `START_PERIODIC_AT_APPLY` on spell 11350), so a use
  loses no tick. Using the oil while a swing timer is running stalls the auto attack for 0.5 s,
  which is why players use it before the pull, where none is running (a report from Bae, a
  Classic player on the project's Discord, not a client row: "0.5 sec swingtime stunt when using
  it during swings"). Each use in combat therefore pushes the player's running melee swings, the
  main hand and a dual wielder's off hand, back by 0.5 s (`swing_delay_ns` on the effect); a hand
  that is not swinging (out of melee range, or before the pull) loses nothing and the ranged auto
  is not delayed. Bae also said a prepot "loses 1 of the 5 ticks"; with the client's timing a use
  at -0.5 s loses none, so the rules do not drop one. The fight models one distance between the player and the targets
  (`distanceFromTarget`), so the tick reaches all of the targets or none: a character beyond 5
  yards, such as a ranged character at range, takes none. Nothing changes without the field
  (the prepared effect is `oil_of_immolation`, `src/core/fight/oil_of_immolation.rs`,
  `tests/classes/oil_of_immolation.rs`).
- A Shadow Priest's Dark Inspiration in the party, from wowsims/forever at ce4dd1a69
  (`darkInspirationMeta`, `PartyBuffs.dark_inspiration`) and the client 70425 rows: the talent
  (1326159, 5 ranks) has Mind Blast and a full Mind Flay channel raise the Spirit of the priest's
  party by the buff row's 15% (1326168, `A_MOD_PERCENT_STAT`) priced by rank, round(15 * rank /
  5)%: 3, 6, 9, 12 and 15. A request sets the priest's rank with `partyBuffs.darkInspiration`, a
  Rust-only int32 of the party buffs (`FOREVER_FIELDS`, field 1001, as upstream's field 15 is
  Grace of Air Totem in the pinned schema), held to 5. The party's copy is up all fight on the
  player, never its pets, as upstream's is. Under Forever's rules a Shadow Priest's own copy bids
  in the party copy's Spirit category and yields ties (upstream `NewSpellDataDarkInspirationAuraFor`, `YieldsTies`),
  so the two never stack: the stronger holds the Spirit, the party's on a tie
  (`src/prepare/buffs/dark_inspiration.rs`, `tests/classes/dark_inspiration.rs`). Nothing changes
  without the field.
- A Rogue's swap set of poisons, from a player request (Discord #feature-requests, 5 November
  2026: Ambiwar's Deadly Poison on both hands until it has five stacks, then a second main hand
  carrying Instant Poison). Under Forever's rules a Rogue's item swap is a copy of each swapped
  weapon, the same item, random suffix and enchant, carrying a poison of its own: the request
  names it with `consumables.mhImbueSwapId` (the reference's field) and
  `consumables.ohImbueSwapId`, a Rust-only int32 of the consumables message (`FOREVER_FIELDS`,
  field 1002). Each poison is registered once for both sets and its proc mask follows the set
  worn: the export gives the reset's, the item swap's changes give the swap set's, and the
  Rogue's runtime switches each poison's hands at the swap. The swap costs what every class's
  item swap costs in the engine, Go `ItemSwap.SwapItems`: the global cooldown extends to at
  least 1.5 seconds (`GCDDefault`) and both swings restart a full swing after it
  (`StopMeleeUntil`), as Bae checked in game for a Warrior (Discord #warrior, 23 October 2026);
  neither is checked for a Rogue in game yet. A rotation swaps sets once a timestep, as it
  changes target once a timestep: a swap takes no time of its own, so lines to Main and to Swap1
  whose conditions both hold swapped back and forth in one moment until the rotation's loop
  guard panicked (the shape that reproduces five failed Quick Sims of 10 November 2026). The
  second swap now waits for the rotation's next look, after the first one's global cooldown
  (`tests/item_swap_rotation_loop_20261112.rs`). Another weapon, a stone or oil the sets differ in,
  and the reference's rules, whose Rogue reads the request's poisons alone, are refused
  (`src/classes/rogue/prepare/poisons.rs`, `tests/classes/rogue/item_swap.rs`). Nothing changes
  without an item swap.
- A Mage's staff imbue scrolls, from player requests (Discord #general, 5 and 22 December 2026) and
  the client 1.60.1.71542 rows (wago.tools product wowf; Wowhead Forever's tooltips agree). The
  scrolls are Mage only (AllowableClass 128), found in the Bundle of Scrolls the Mage's Study
  spell (1302508) creates. Each use spell (a 3 second cast) has one effect of type 360, the class
  imbue effect of a Rogue's poisons, a Shaman's weapon imbues and a Warlock's Firestone and
  Spellstone, on a staff alone (SpellEquippedItems weapon subclass mask 1024). So the scroll takes
  the class imbue slot: it stacks with the staff's permanent enchant (Revelation, say) and with a
  stone or oil in the temporary enchant slot (effect 54, Wizard Oil), and one scroll replaces
  another, so a Mage has one of them. The enchantments last an hour:

  | Scroll of Imbue | Item | Level | Use spell | Enchantment | Gives |
  | --- | --- | --- | --- | --- | --- |
  | Accuracy | 277494 | 25 | 1302306 | 8711 | 5 hit rating (stat 31), "increasing your chance to hit with spells by 0.5%" |
  | Precision | 277502 | 46 | 1302310 | 8718 | 14 crit rating (stat 32), "increasing your chance to critically hit by 1.0%" |
  | Greater Flame | 277500 | 46 | 1302311 | 8716 | 20 Fire spell damage (equip spell 1306581: Mod Damage Done, school mask 4), "increasing damage done with Fire spells and effects by up to 20" |
  | Greater Frost | 277501 | 46 | 1302312 | 8717 | 20 Frost spell damage (spell 1306582, school mask 16) |
  | Flame | 277497 | 25 | 1302304 | 8713 | 12 Fire spell damage (spell 1306579) |
  | Frost | 277485 | 16 | 1302283 | 8709 | 8 Frost spell damage (spell 1306518) |
  | Lesser Flame | 274947 | 5 | 1295720 | 8700 | 4 Fire spell damage (stat 85) |

  As with gear, Forever counts the hit and crit rating for melee and spells alike. A school scroll
  gives the stat a Fire Power enchant or an Elixir of Frost Power gives, so it reaches that
  school's spells and effects and nothing else. The client has no staff scroll for the Arcane,
  Shadow, Nature or Holy school. Its other Mage scrolls are not modelled and are refused:
  Striking (277486), Quickening (277495) and Spark (277489) carry procs, Baleflame (277487) and
  Balefrost (277496) carry stats the sim has no row for, Chillknife (275067), Iceknife (277488)
  and Manablade (277498) go on a dagger, and Spellbreak (277503) still points at Lesser Flame's
  use spell. None of the rows is in the pinned game data, so the values are client literals. A
  request names the scroll with `mage.options.classOptions.staffImbueId`, a Rust-only int32 of
  `MageOptions` (`FOREVER_FIELDS`, field 1006); any other item is refused. It counts all fight
  while a staff is in the main hand at the pull and adds nothing on another weapon, and an item
  swap that changes the main hand is not ported (`src/classes/mage/prepare/staff_imbues.rs`,
  `tests/classes/mage/staff_imbues.rs`). Nothing changes without the field.
- Juju Flurry, from a player request (Discord #tier-list-feedback-and-suggestions, 9 December
  2026: the live client's stat panel shows haste, which Juju Flurry raises) and the live client's
  rows as Wowhead Forever shows them (client 1.60.1, 9 December 2026): item 12450 (item level
  60, binds when picked up) uses spell 16322 "Juju Flurry", Apply Aura: Mod Attack Speed (aura 9)
  of 3 for 20 seconds, a Magic buff, instant, no global cooldown and no cost, flagged "Cannot be
  used while shapeshifted". The item's cooldown is 60,000 ms and it names no cooldown category,
  as Juju Power and Juju Might name none (`data/consumables.jsonl` gives them a 60 second
  cooldown and no `category_id`, where the Zanzas share category 103), so it shares no timer with
  another Juju or the potions. Aura 9 is melee attack speed alone, as the engine maps it for
  every client row (`spelldata::speed`): Auto Shot and casts are unchanged, and it multiplies with
  the other attack speed effects (Flurry, Windfury, enchants, Berserking), as the row names no
  exclusive group. Neither row is in the pinned game data, so `src/prepare/juju_flurry.rs`
  restates them as literals. A request opts in with `consumables.jujuFlurry: true`, a Rust-only
  boolean of the consumables message (`FOREVER_FIELDS`, field 1007; the Go reference refuses
  it). The use is a DPS major cooldown on its own one minute timer, prepared as an item use whose
  self buff multiplies melee speed by 1.03 (`speed_on_use`), so a rotation that autocasts its
  cooldowns uses it at the pull and again whenever the minute is up, as a player who keeps it on
  cooldown does (it binds when picked up, so it is farmed rather than bought). A Druid registers
  nothing: it fights in a form, where the item cannot be used (`tests/classes/juju_flurry.rs`).
  Nothing changes without the field.
- More than one school elixir, from a player report (Discord, 9 and 12 December 2026: Greater
  Arcane, Shadow Power and Fire Power all stack in game, as in Era) and the live client's rows
  (1.60.1.71346 on wago.tools, product wowf). Elixir of Fire Power 6373 (spell 7844, fire, +10),
  Frost Power 17708 (21920, frost, +15), Shadow Power 9264 (11474, shadow, +40), Holy Power 21546
  (1310077, holy, +40) and Nature Power 250343 (1250972, nature, +40) each apply their own Mod
  Damage Done aura (aura 13) of one school. None has a SpellAuraOptions row, their only shared
  SpellCategories value is category 99 "Instant Spell" (also on Flask of Supreme Power, Greater
  Arcane Elixir, Slice and Dice and Thorns), and their items share category 2593 "Item - Elixir /
  Flask" for the 3 second use cooldown alone. Nothing marks them exclusive, so they stack.
  `consumables.schoolElixirIds`, a repeated Rust-only int32 of the consumables message
  (`FOREVER_FIELDS`, field 1008; the Go reference refuses it), lists the school elixirs drunk
  beside `schoolElixirId`. Each adds its client stats once (one named again, or the slot's own,
  adds nothing), and an item that is not a school elixir is refused (`src/prepare/consumes.rs`).
  Nothing changes without the field.
- Two elixirs' Strength, from a player report (Discord, December 2026) checked against the pull
  snapshots of public raid reports on foreverlogs.gg (22 December 2026): of Elixir of Ferocity
  250350 (18 Strength, 18 Agility), Elixir of the Grizzly 250351 (25 Strength, crit) and Elixir of
  Greater Strength 9206 (25, buff 11405) drunk together, only the larger Strength applies, and
  the other keeps its remaining stats (`consumes::FOREVER_STRENGTH_ELIXIRS`, which lists the
  pulls). So Ferocity beside the Grizzly or Greater Strength is its 18 Agility alone. In a
  request that is the battle elixir beside `strengthBuffId`; nothing changes for a request with
  one of them or none.
  - Seen directly: Ferocity beside the Grizzly on one character (report 4045: 291 Strength with
    the Grizzly on six pulls, 291 with both on two, Agility up by Ferocity's), Greater Strength
    beside the Grizzly on three (reports 3488, 3354, 4018), Elixir of Brute Force beside the
    Grizzly on one (reports 3339, 3340, 3344). Ferocity beside Greater Strength is in no report
    and follows from the two sharing the Grizzly's rule.
  - Not changed: Juju Power 12451, whose buff is in none of the 560 reports listed and so could
    not be read, still adds to Ferocity, as do Elixir of Ogre's Strength and R.O.I.D.S. (which
    is seen stacking with Greater Strength, report 4195).
  - Agility behaves the same (Ferocity adds none beside Elixir of the Mongoose on seven
    characters), but a request holds one battle elixir and every Agility elixir is one.
- The Hyjal flasks, asked for by a player (Discord, 15 December 2026): Flask of Natural Accuracy
  274273, Aggression 274274, Precision 274275 and Swiftness 274276 (use spells 1293740 to
  1293743). The live client's rows (1.60.1.71427 on wago.tools, product wowf, 15 December 2026)
  and the Wowhead Forever tooltips of the same day agree: "Increases your Stamina by 30. While in
  Mount Hyjal, Hyjal Summit, and the Barrow Deeps, you also gain 2% Hit Chance" (Aggression "2%
  Critical Strike Chance", Precision "2% reduced chance to be dodged or parried", Swiftness "2%
  Haste"). Each spell has a Mod Stat row of 30 Stamina (aura 29, misc 2), a dummy row of 2 (aura
  4) and its zone effect's rows at zero base points, which the game fills in those zones: Mod Hit
  Chance and Mod Spell Hit Chance (auras 54 and 55) on Accuracy, Mod Crit Pct (aura 290) on
  Aggression, Mod Expertise (aura 240) on Precision, and melee and ranged haste with casting
  speed (auras 342 and 65) on Swiftness. The pinned rows (1.60.1.70425) are 60 Stamina with a
  dummy of 5, 4, 5 and 5, which the reference reads as 60 Stamina alone and keeps.
  `encounter.inHyjal`, a Rust-only bool of the encounter message (`FOREVER_FIELDS`, field 1010;
  the Go reference refuses it), puts the fight in one of the three zones. Under Forever's rules a
  flask is then 30 Stamina and 2% of its stat (melee, ranged and spell alike for hit, crit and
  haste), and 30 Stamina alone without the field (`forever_natural_flask_stats` in
  `src/prepare/consumes.rs`). Nothing changes for a request that drinks none of the four.
- The Zul'Gurub crafted sets, from the client 1.60.1.70425 ItemSet and ItemSetSpell rows: Blood
  Tiger Harness needs Leatherworking and The Darksoul Blacksmithing (RequiredSkill 165 and 164
  at 300), as Bloodvine Garb needs Tailoring, and Bloodsoul Embrace and The Darksoul give their
  bonus at 3 pieces, not the reference's 2 (`data/go-tables.json` carries the 3). They are data,
  so both rule sets follow them; no Go golden wears enough pieces to reach either count
  (`src/prepare/forever_item_sets.rs`).
- Beaststalker Armor (Dungeon Set 1) on a class other than a Hunter: Forever does not lock the
  set to its class (classMask 0), and its five piece bonus reads "Your normal ranged and melee
  attacks have a chance of restoring 200 mana" (trigger row 450577, 5% on landed autoattacks).
  The reference attaches the trigger to any wearer but its handler only in the Hunter package, so
  on anyone else the listener did nothing and Rust refused it. Under Forever's rules it restores
  the 200 mana to any wearer with a mana bar, a spell batch window after the hit, as the Hunter's
  does (the prepared effect is `mana_proc`, `src/prepare/export_items.rs`); a Hunter keeps
  `hunter_set_mana_proc`, and the reference rules still refuse it.
- Fire totem reach, from the client 1.60.1.70755 rows and tooltips: a fire totem stands where
  the shaman drops it, "at the feet of the caster", which the fight models as the shaman's
  distance from the targets at the cast (one distance for every target, so a totem reaches all
  of them or none). Magma Totem's pulse burns enemies within 8 yards of it (10581's area), Fire
  Nova hits "enemies within 10 yd of your active Fire totem" (408428's area) and Searing Totem
  attacks an enemy within 20 yards (10436's range). Out of reach the totem is still dropped and
  the nova still cast, for their mana and global cooldown, and deal nothing; moving after the
  drop does not move the totem. The reference hits every target from any distance, as upstream
  wowsims does (`radius_yards` and `attack_range_yards` on the prepared effects,
  `tests/forever_totems_20261104.rs`).
- The shaman's own Windfury Totem beside the party's or a main hand Windfury Weapon: both totems
  give the same party aura, 10612, which neither stacks (no cumulative aura) nor stacks for
  different casters, and every rank of Windfury Weapon "disables any benefit you personally
  receive from Windfury Totem" when applied to the main hand. Under Forever's rules the own
  totem is cast (air slot, mana, global cooldown) and its trigger stays off while the party's
  totem stands or the imbue is up; an item swap that takes the imbue off lets it back on at
  once. The reference refuses the request, as before (`one_aura` on `windfury_totem_self`).
- Windfury Totem's triggers and charges, from Forever combat logs. Since the hotfixes of 13
  November 2026 every ability's main hand strike rolls the totem (above); until then an ability
  rolled it only when its client row needs a main hand weapon (`Attributes[3]` 0x400) or goes off on the
  next swing (`Attributes[0]` 0x4); main hand autos and extra swings always roll it. Unflagged
  abilities never procced it then: Bloodthirst 0 of 45, Whirlwind 0 of 55 and 0 of 279, Overpower 0 of
  97, Holy Strike 0 of 78. Flagged ones proc it at the swing rate (Mortal Strike 29 of 150), and
  Maul, which goes off on the next swing, on 27.2% of its landed hits. No off hand special rolls
  it. A landed hit rolls it without dealing damage (Sunder Armor
  applications at 15%); a miss still does not. The proc grants every charge and the auto that
  fired it spends none, so the next off hand auto keeps the attack power (46 of 47), and every
  outcome of a later auto spends one (8 of 8 missed swings). The reference rolls it off every
  main hand melee spell (and off hand specials without an off hand weapon), wants damage, takes
  a charge off for the triggering auto and spends charges on landed autos only. The shaman's own
  totem gives the same aura and follows the same rules (`trigger_spends_no_charge` and
  `any_outcome_spends` on `windfury_totem` and `windfury_totem_self`, `trigger_without_damage`
  on the latter, `tests/classes/warrior/windfury_totem.rs`).
- Sword Specialization (Weaponmaster with a sword), from Forever combat logs with a two-hand
  sword at 5/5: a roll off a Windfury Totem swing brings no extra swing (0 of 6), so the
  totem's swing does not roll it (a queued Heroic Strike that replaces that swing still does);
  Sweeping Strikes' hits never roll it (0 of 336 over two logs); and Whirlwind and Cleave roll
  it once a cast on their first landed hit, not once a target (Whirlwind 7 procs on 100 casts
  and 283 landed hits). Whirlwind's off hand strike keeps a roll of its own. The reference rolls
  every one of those hits (`skips_windfury_totem_swing`, `once_a_cast_class_spells` and the
  Sweeping Strikes hits in `excluded_class_spells` on `weaponmaster_sword`,
  `tests/classes/warrior/sword_specialization.rs`).
- Soul Siphon counts the named effects active at each tick. Its text since the class tuning of
  11 November 2026: Drain Life, Drain Soul and Wrack deal "12% per each of your Corruption,
  Siphon Life, and Bane of Agony effects active on the target, up to a maximum increase of 36%"
  (before it "your other Affliction effects", which also counted Bane of Doom and the warlock's
  own curse). The talent is a dummy aura, so the server counts, and Forever's damage over time
  reads the caster's modifiers at each tick, so each Drain Life and Wrack tick counts which of
  the three are up then. The reference counts every registered Affliction aura on the target,
  active or not (Go `AfflictionCount`), which is the full 36% on every tick (`soul_siphon_live`
  on `drain_life` and `wrack`, `tests/forever_soul_siphon_20261104.rs`).
- The Warlock and Hunter class tuning live since 11 November 2026 (Forever preparation; Blizzard
  announced it on 6 November without numbers, so the numbers are the live rows as Wowhead's
  Forever pages had them that morning; `tests/forever_class_tuning_20261111.rs`). Wrack deals 60
  a second at level 60 (25.2 at its level 40 growing 1.75 a level, 0.2002 of spell power a tick;
  was 86 with 0.286) and no longer raises the damage of the warlock's other Shadow dots by 10%.
  Instead, "While channeling, your Siphon Life, Corruption, and Bane of Agony effects on the
  target deal their periodic damage 100% faster", a dummy effect of 100 with a server-side
  script. **Provisional reading:** a dot under the channel ticks twice as often and lasts as
  long, so it deals twice the ticks while the channel is on it (`dot_rate` on `wrack`,
  `Fight::set_dot_tick_rate`); Bane of Agony's ramp ends with its own twelve ticks. The other
  reading, a dot that runs out in half the time with the ticks it had (as Creeping Death and
  Exsanguinate do in the modern client), costs Affliction about 14% on its best rotation, where
  Blizzard's post says the change comes "without affecting Affliction Warlocks' total damage
  output"; this one stays within a few percent. Combat logs of a dot under the channel settle it.
  Summon Hawk
  and Arcane Shot cost 11% of base mana at every rank (Summon Hawk rank 4's spell page; Arcane
  Shot's pages still showed the old flat cost that morning, so its cost follows Wowhead's news
  post). The Imp's Firebolt ranks 1 to 4 deal more (6 + 0.3, 11 + 0.4, 15 + 0.4 and 18 + 0.4 a
  level; ranks 5 to 7 are unchanged). The reference keeps the frozen rows and its 10%.
- Feral druid attack power shares, measured in game: a Tauren druid's combat log at levels 22 to 25
  on client 1.60.1.70862 (7 November 2026), against client rows that state none of them. Rake's
  hit takes 6.5% of attack power (0.0648 fitted) and each tick the same share (0.0652 fitted): at
  221 attack power with Savage Fury 2/2 the hit read 45 on 26 of 26 hits and the tick 37 on 55 of
  55, where 0.06875 gives a tick of 38, and a weapon damage buff moved neither, so neither has a
  weapon term. Rip takes 0.0114 of attack power a tick for each combo point (up to four, the cap
  kept), read at each tick and not snapshotted: 17 ticks at 3 and 4 combo points and 192 to 239
  attack power fit floor(4 + 5.5 x points + k x attack power x points) for k from 0.0113 to
  0.0115. Swipe takes 3% of attack power on each hit (0.0301 fitted on 457 rank 2 hits), the same
  share on every rank. Rake and Rip were measured on rank 1 and Swipe on ranks 1 and 2; the other
  ranks carry the share, unmeasured, and the engine reads one share for whichever rank it casts.
  Swipe's rank 5 took 5% until now (a fit of the beta logs) and takes 3% too: the
  Bear board's rotation never casts Swipe and does not move, a Bear with Swipe as a filler loses
  3.3% (364.1 to 352.0 DPS), and the production Cat goes from 706.6 to 701.2 (-0.8%). Forever's rules take Rake 0.065 (was the
  notes' 1.25 times the reference's 5%, 0.0625), Rip 0.0114 (was 0.0125, the notes' 1.25 times 1%)
  and Swipe 0.03; the reference keeps 5%, 1% and 5% (`attack_power_share` and
  `attack_power_share_per_combo_point` on `rake` and `rip`, `attack_power_coefficient` on `swipe`;
  no new field). Ferocious Bite's 3% a combo point was not measured and keeps the notes' 25%. An
  avoided Ferocious Bite (miss, dodge or parry) gets back 80% of its 35 base energy, as its row's
  Discount Power On Miss attribute states, and keeps the extra energy and the combo points: five
  avoided bites in the log cost 6.1 to 6.7 energy. Both rule sets already did, from the row's
  attribute, so nothing changes there; the test pins it
  (`tests/forever_feral_measured_20261107.rs`).
- Eclipse banks its two charges only when a Wrath lands. Eclipse 408248 (client 1.60.1.70790)
  has SpellAuraOptions ProcTypeMask_0 65536, a harmful spell's damage, so a Wrath that misses
  triggers nothing, as Sildor (#druid) tested on the beta; the charges land with the Wrath, after
  its travel. The reference banks them on every completed Wrath cast (`bank_on_landed_hit` on
  `eclipse`, `tests/forever_eclipse_on_hit_20261105.rs`).
- Low level weapons and armor the reference database lacks: about 400 rows of the live
  client as of 6 November 2026 (wago.tools ItemSparse and Item, with Wowhead Forever tooltips for
  armor, damage, speed and block), such as Worn Cloak (1733) or Crude Bastard Sword (1412), which a
  leveling character wears. The reference refuses them as an unknown item. Forever's rules read
  them from `data/forever-client-items.jsonl` for an id `data/items.jsonl` lacks; the pinned
  import is untouched and the reference's rules still refuse them. Since 8 November 2026 the file
  also holds the items the Forever client adds whose ItemSparse rows the client ships encrypted
  (wago.tools cannot read them), from their Item row and Wowhead Forever tooltip alone, such as
  Berserker Shackles (274600), and equip lines that are a plain stat (Defense, Attack Power,
  spell power, hit, crit, mana per 5 sec, dodge, parry, block) read as `data/items.jsonl` holds
  the same line of a Classic item. Since 10 November 2026 it holds the five pieces of Krol'dok
  Battlegear, a Forever set the reference does not register: fewer pieces than its first bonus
  needs are plain items, and an equipment that reaches a bonus is refused by name until the bonus
  is applied (`tests/forever_client_items_sets_20261110.rs`). Since 12 November 2026 a client
  set's bonuses of plain stats are applied and only the others refuse
  (`src/prepare/forever_client_sets.rs`, `CLIENT_ITEM_SETS`). Items
  with a use, chance on hit or other equip effect, a piece of any other set or a line the
  generator does not read are left out and stay refused
  (`tools/rust_client_items.py`, `tests/forever_client_items_20261106.rs`,
  `tests/forever_client_items_20261108.rs`). The rerun of 9 November 2026 added the 71 items whose
  tooltips Wowhead decoded since, 14 of them with a creature type attack power line written to
  `data/forever-client-item-bonuses.jsonl` as the Ceremonial Mallet's is, such as Nama's
  Cherished Necklace (279893); Wowhead's notes on where an item drops ("Dropped by", "Drop
  Chance") are not item lines (`tests/forever_client_items_20261109.rs`). Since 10 November 2026
  39 more items are taken whose other lines were unread: a line that changes nothing in a fight
  (mount, travel and swim speed, a zone, falling, stealth detection, a profession, quest text, a
  use or proc that only controls or dispels an enemy) is left out of the row, and expertise
  ("Reduces chance to be Dodged or Parried by 1.0%": 10 ExpertiseRating), "+N Weapon Damage"
  (PhysicalDamage), a weapon skill (`pseudo_stats`) and "+N to All Resistances" read as the
  reference rows hold them. "Increases damage done to <creature type> by magical spells and
  effects by up to N" is spell damage against that type in the bonus file, which the export turns
  into a `mob_type_bonus` as Mark of the Champion's (`tests/forever_client_items_lines_20261110.rs`).
- Random enchantments, from the client 1.60.1.70938 data: the Forever client has no
  ItemRandomProperties table, so the reference database's suffixes ("of the Monkey" 611, a fixed
  +10 Agility and +10 Stamina) are not what an item rolls. An item that reads "<Random
  enchantment>" names an item bonus tree (ItemXBonusTree, ItemBonusTreeNode) of item bonus lists,
  each a suffix name and shares of the item's random property points in ten thousandths, rounded
  half up. The client rolls 17 names the reference has none of: of the Sorcerer, Elder, Channeler,
  Physician, Prophet, Hierophant, Bandit, Beast, Champion, Defender and Knight, of Magic, and the
  five "of Fire Protection" kind. Potent Boots (15171, item level 50, 16 points) of the Sorcerer
  (bonus list 12745: Intellect 7266, Stamina 4106, spell power 3725) reads +12 Intellect, +7
  Stamina and 6 damage and healing, and of the Monkey (12721, 6666 each) +11 and +11, as Wowhead's
  Forever tooltips of the item with each bonus do (16 November 2026). A request states the bonus
  list as the item's random suffix; the lists start at 12688, above every reference suffix, which
  still read as before. An item takes only the lists its own tree rolls, and any other is refused.
  Attack power counts for melee and ranged, spell power for damage and healing, "of Healing" its
  healing and its third as damage, "of Eluding" its Agility and 12 dodge rating (item effect
  213334, spell 13669, 1%). "of Regeneration" is health per 5 sec, which the sim has no stat for.
  A resistance share is read as the client's stat type states it; Wowhead's tooltips do not show
  the line, so those values are not checked against a tooltip. 35 rolling items' rows state no
  points (dungeon blues such as Dire Nail 10828): theirs are the RandPropPoints cell of the row's
  item level and slot and the quality of Wowhead's tooltip, 14 for Dire Nail, whose "of the
  Sorcerer" 66.5 spell power reads 67. Astral Guard (13254) and Ragnaros Core (17982) have no
  Forever tooltip and are left out. `tools/forever_random_enchantments.py` writes
  `data/forever-random-enchantments.jsonl` and `data/forever-random-enchantment-items.jsonl`;
  `src/prepare/forever_random_enchantments.rs` reads them
  (`tests/forever_random_enchantments_20261116.rs`).
- Items whose live row differs from the reference database: Forever's rules read
  `data/forever-live-items.jsonl` before `data/items.jsonl`, and the reference's rules keep the
  pinned rows. The first rows are the Alterac Valley reputation off hands and shield, which the
  live game moved from item level 65 to 60 while the reference rows kept the item level 65 budget
  (Wowhead's Forever tooltips and gear planner, 6 November 2026, sold by Thanthaldis Snowgleam
  and Jekyll Flandring): Tome of Arcane Domination, Tome of Shadow Force and Tome of the Ice Lord
  31 of their school (was 34), Tome of Fiery Arcana 37 Fire (was 40), Lei of the Lifegiver 37
  healing and 12 damage (was 40 and 13), Therazane's Touch 29 (was 31) and The Immovable Object
  66 block value, its 41 Block and 25 Block Value (was 71). A live row keeps its reference row's
  name and kind (`src/data.rs`, `tests/forever_av_vendor_items_20261106.rs`).
  The second batch (Wowhead's Forever tooltips of 7 November 2026) comes from reading the tooltip
  of every item the reference rows state differently from Wowhead's gear planner or from the
  client's item data, every item a reference, trinket board or race request wears, and every
  armor bearing item whose reference row has no Armor (910 rows, 908 of which the live tooltip
  gives an armor). It adds 1,004 rows: 931 state only an Armor the row lacked or had wrong, 31
  change the weapon damage (a caster weapon rolls lower damage live, Witching Stave 40 - 61 not
  55 - 83, Elemental Mage Staff 109 - 164 not 147 - 221, Mograine's Might 105 - 159 at 3.40 not
  87 - 131 at 2.80, and the thrown knives roll a wider range around the same average), 20
  change a shield's block value (the Premier shields and Evergreen Shield 44, was 58, Wormscale
  Blocker 57, was 75, Blessed Qiraji Bulwark 70, was 88), 14 state a spell power the reference
  scaled otherwise (Atiesh 150, 300 healing on the healing version, was 216 and 424, Spellshifter
  Rod 40, was 54), and the rest fix a primary stat: Gemshale Pauldrons, Dragonclaw Ring,
  Stonerender Gauntlets, Runemender's Seal and a few more. Two stat-bearing equip effects change
  too: Mace of Unending Life gives 140 feral attack power (was 280), Hammer of Bestial Fury
  carries none (its tooltip lists no effect; the reference row had 154), and Shard of the
  Defiler's "Improves your chance to get a critical strike by 15.0%" and "Increases your attack
  speed and casting speed by 15.0%" become 210 melee crit rating and 150 melee and spell haste
  rating, which the reference row left to an effect the engine does not model. Items whose
  tooltip lists a resistance, mana per 5 sec or spell piercing figure as a base plus an extra for
  Forest and Grassland areas (Rune of Duty, the Volunteer's and Relentless Raider's seals)
  already match: the row states the base and an area stat. Tooltips are missing for the hidden
  stat items (`statsHidden` in the gear catalog) and those rows are left as they were
  (`tests/forever_live_item_stats_20261106.rs`).
  The third batch (Wowhead's Forever tooltips of 8 and 9 November 2026, every weapon and armor
  row of `data/items.jsonl` without a live row: 10,909 asked, 10,307 revealed)
  adds 421 rows with `tools/rust_live_items.py`, which keeps the reference row and changes only
  what the tooltip states otherwise (its docstring has the rules). Most change a primary stat or
  spell power the live game retuned: Tarnished Elven Ring 10 Agility and 10 Arcane Resistance
  (was 15 Agility), Hand of Justice 12 Attack Power (was 20), Crimson Felt Hat 10 Intellect and
  10 Spirit (was 8 and 8), Barbarous Blade 50 Attack Power (was 60), Skyshroud Leggings 11
  Stamina, 12 Intellect and 30 spell power (was 8, 8 and 34), Second Wind 15 healing and 5
  damage (was 22 healing), Blood-etched Blade 66 spell power at 26 - 49 (was 6 at 39 - 74); 55
  change a weapon's damage and 6 its speed. Rerun `fetch` then `build` to pick up later reveals
  (`tests/forever_live_item_stats_20261109.rs`). Tests that sim one request under both rules
  and compare the rolls take the live items off first (`tests/support/live_items.rs`). The same
  tooltips add seven client items (`tools/rust_client_items.py build`, 576 rows): Forever's own
  copies of Choker of the Fire Lord, Quick Strike Ring, Heavy Dark Iron Ring, Band of Sulfuras,
  Cauterizing Band and Ring of Spell Power (288926 to 288931) and of Hammer of Bestial Fury
  (289292).
  The fourth batch (Wowhead's Forever tooltips of 11 November 2026, all 11,920 reference weapon
  and armor rows asked again; 318 still unrevealed) adds 181 rows for items revealed since 9
  November, and no item revealed before had new stats. Three rules join the tool and also reach
  existing live rows: weapon skill lines replace the row's weapon skill pseudo stats (Edgemaster's
  Handguards +1 Axes, Swords and Daggers, was +7; Mugger's Belt, Distracting Dagger, Skilled
  Fighting Blade and Expert Goldminer's Helmet +1); a tooltip that states only one kind of hit or
  crit drops the row's other kind, since Forever's preparation adds an item's melee and spell hit
  and crit together (23 rows, Tempest Talisman and Crown of the Ogre King among them, simmed 2%
  crit for their 1%); and "Your spells pierce N Magical Resistance", Wowhead's new wording, is
  spell penetration. The client items gain 61 rows for Forever items revealed since 9 November
  (`tools/rust_client_items.py add`; 5,022 unrevealed client ids asked again, 73 revealed, 12 left
  for hand modelling).
  Classes follow the tooltip too (the same tooltips of 12 November 2026): its "Classes: Priest,
  Mage, Warlock" line is the row's class allowlist, and a tooltip without that line lifts it.
  22 reference rows lose a list the live items do not carry: Plaguerot Sprig (Mage only in the
  reference and in Classic, ilvl 42 and level 37 in Forever with no class line), Eye of the Beast
  and 20 quest rewards such as Woestave, Circle of Hope, Soul Harvester and Moonshadow Stave,
  which Classic itself gives every class. 11 gain the tooltip's class: the seven Bonescythe Armor
  pieces (Rogue) and the four Atiesh, Greatstaff of the Guardian (Mage, Warlock, Priest, Druid).
  An allowlist decides whether the item's effects reach the wearer
  (`src/prepare/item_effects.rs`, `src/prepare/healer_gear.rs`).
- Command on a Warlock's demons since the hotfixes of 6 November 2026 ("Fixes an issue where some
  Warlock pet abilities were benefitting too much from the Orc Command racial ability", Forever
  preparation; the reference has no Command). In client 1.60.1.70862 Command (20575) has two
  effects: SpellEffect 697942 adds 5 to all effect points (aura 107, misc 8) of the Tamed Pet
  Passive (DND) (18727 to 18730, class set 5 mask 0x4000000), whose one effect is damage done
  percent on all schools at 0, so the demon deals 5% more damage of every kind, melee included;
  SpellEffect 697943 (aura 108, 5% damage on Firebolt and Lash of Pain, mask 0x3000) is rewritten
  to 0 by hotfix push 113702, the fix for those two spells taking it on top of the first. An Orc
  Warlock's four demons now deal 5% more of all their damage and Firebolt and Lash of Pain
  nothing more; a gear guardian such as the Emerald Dragon Whelp gets nothing
  (`tests/orc_command_20261106.rs`). The Hunter's pet keeps its 5%.
- Command on a Hunter's guardians (12 December 2026, Forever preparation). A Hunter's Command is
  20576 (SkillLineAbility 59880, class mask 4), whose one effect in client 1.60.1.71346
  (SpellEffect 697944) adds 5 to all effect points of class set 9 mask_0 0x2000000, which names
  the tamed pet's Tamed Pet Passive (DND) 8875 alone (aura 79, all schools, base 0). A guardian
  has no such passive, so an Orc Hunter's Emerald Dragon Whelp (Dragon's Call) no longer takes
  the 5% the tamed pet takes (`tests/orc_command_guardians_20261212.rs`). Summon Hawk's hawks are
  the Hunter's own spells, never a pet, and never took it; Gnomish Battle Chicken, the
  Dragonlings and the Summon Skeleton off hands (Book of the Dead, Ancient Cornerstone Grimoire)
  summon nothing in a fight here, their uses having no effect prepared.
- Warrior threat measurements at levels 20 to 24 (in game, 7 November 2026). The rage of an
  avoided hit, Shield Specialization's on a block and Master of Defense's on a dodge or parry,
  makes 5 threat a point in Battle and Defensive Stance alike and Defiance does not scale it, so
  its energize resource is marked unscaled (`unscaled_threat` on the `rage_on_avoid` trigger),
  where the reference takes the warrior's threat multiplier at the gain. Whether a threat buff
  scales it is not measured. Cleave rank 1 adds 30 threat beyond its damage on one target (about
  15 on each of two), times the stance, where the per level figure of the other ranks (1.53)
  would give 30.6. Victory Rush's heal, which makes healing threat, is not modelled: Victorious
  comes up on a kill and nothing in a fight dies, so the spell is never cast
  (`tests/forever_warrior_threat_20261107.rs`).
- Hamstring and Shield Bash threat, from the same measurements. Hamstring is 1.25 times its
  damage (its crits for 8 make 10, where a flat +1 would make 9) and Shield Bash 1.5 times (crits
  for 8, 8, 9, 10 and 11 read 12.0, 12.2, 13.5, 15.0 and 16.7), with nothing flat. The reference
  adds 135 to every rank of Hamstring and gives Shield Bash its damage
  (`tests/forever_warrior_threat_20261107.rs`).
- Forever's rules of 15 November 2026 (`tests/forever_rules_20261115.rs`):
  - Windfury Totem's proc is a weapon strike. The live rows (Wowhead Forever, 15 November 2026):
    10610 now deals weapon damage, with a 100 ms cooldown, and applies no attack power aura; the
    party aura 10612 holds the 246 attack power as a dummy beside its 20% proc. So under
    Forever's rules a proc casts one main hand strike at once: the main hand's weapon damage with
    the totem's attack power added, on the special attack table (it never glances), with no
    charges of attack power and no Heroic Strike in its place. It keeps the main hand auto's
    listeners: seals, chance on hit items, Sword Specialization and rage hear it as a swing.
    Combat logs taken after the hotfix of 14 November 2026, counted on strikes with nothing else
    within 150 ms: Sword Specialization 8 of 198 (white swings 4.8%), Hand of Justice 4 of 272,
    Seal of Command 29 of 136, Seal of Fury 88 of 97, Seal of Righteousness 32 of 38, and Echo
    of Command 0 of 64 (the Unsealed Wrath rule above holds). Maelstrom Weapon takes no stack
    from it: 0 of 140 landed strikes of ranks 1 and 2 and 0 of 121 of rank 3. An Execute's cast
    makes an attack of its own before the damage, and a landed one rolls the totem: the strike
    followed 267 of 846 landed Executes (31.6%, where one roll gives 20%) and 35 of 185 dodged
    ones (18.9%). The hotfixes of 16 November 2026 took the cast's roll away and live hotfix
    push 114313 of 20 November brought it back: in public logs of 6 and 7 December 2026 (client
    1.60.1.71309, 101 warriors in 76 reports, strikes with nothing else within 150 ms) the
    totem's strike followed 1,300 of 4,762 landed Executes, where each warrior's own Mortal
    Strikes and Bloodthirsts (1,398 of 10,531) predict 708 for one roll and 1,295 for two, and 44
    of 353 avoided ones (55 for one roll). So Execute's cast attack rolls the totem again
    (`tests/forever_rules_20261207.rs`). The Sweeping Strikes copy still never rolls it (0 of
    490).
  - A damage shield (Thorns, Retribution Aura, an item's) answers no hit blocked in full. A
    protection warrior's logs of levels 45 to 59: Thorns answered 1 of 8,334 full blocks, and
    Razorsteel Shoulders' shield 34 of 5,281, against 3,835 of 3,840 partial blocks and 15,042
    of 15,069 hits. A block whose remainder an absorb takes still brings one.
  - A direct hit taken of a school other than Physical gives twice the rage of a physical one: a
    warrior's logs of levels 27 to 38, hits from rage-using mobs with Defensive Stance divided out,
    read 3.85 on 26 arcane swings and 3.83 on 9 fire swings against 1.96 on 3,702 physical ones
    (periodic ticks read the same double, but a tick taken gives no rage here yet). Rage from
    damage taken holds near 38% assumed armor from attackers of level 47 to 59 (a protection
    warrior's logs: 281, 233, 186, 180 and 38 hits from levels 55 to 59), then takes the line to
    the notes' 40% at 63, so a level 63 boss is unchanged (`src/prepare/rage.rs`).
  - Live item rows (Wowhead Forever tooltips, 15 November 2026): Diabolic Mantle (18757) +16
    Stamina, 5 mana per 5 sec and 17 Fire damage; the Darkspear Signets, Militant's Bands,
    Channeler's Ring, Bad Hat and Souvenir Sea Shell under the hotfixes of 13 November 2026
    above.
- Forever's rules of 16 November 2026 (`tests/forever_rules_20261116_judgement_rates.rs`):
  - Only a landed white swing or Windfury Totem's weapon strike refreshes a paladin's
    judgement debuffs (Judgement of the Crusader, of Light, of Wisdom). Combat logs of a
    Retribution paladin of levels 43 to 46 (client 1.60.1.70938, after the hotfix of 14 November
    2026), counting a refresh line within 120 ms of a hit with no other hit of the paladin's
    within 150 ms: 396 of 404 white swings and 12 of 12 in a second log, 13 of 13 totem strikes,
    and none of 173 Holy Strikes, 69 Judgements of Command, 75 Judgements of Righteousness, 23
    Judgements of Fury or 2 Hammers of Wrath. A swing whose Seal of Command hit follows logs one
    refresh, not two. Sacred Arbiter's Holy Strike refresh is its own listener and is unchanged.
    The reference refreshes on every landed melee hit that is not a proc.
  - Measured chance on hit rates, from public Forever logs (709 reports of 14 and 15 November
    2026, client 1.60.1.70938), counted on isolated hits: a landed hit of a wearer with no
    off-hand weapon and no other landed hit close enough to have rolled the proc, white swings
    and abilities pooled, the pooled rate rounded to the nearest 0.05 a minute of the weapon's
    speed: Stinging Viper 1.75 (1,328 procs in 16,295 hits, in place of the reference's 3.2),
    Toxic Revenger 1.8 (601 in 10,607), Meteor Shard 1.55 (192 in 4,152), Bite of Serra'kis 1.45
    (99 in 3,101), Stoneslayer 1.95 (537 in 4,200), The Black Knight 0.6 (47 in 2,490) and
    Heartseeking Crossbow 2.7 (105 in 747 ranged shots). The other rateless chance on hit items
    keep the assumed 1.08.
  - Waveslicer (18324) rolls 1.95 times a minute: 910 procs in 9,170 landed physical hits of 4
    shamans and a paladin on its 3.1 s speed, 1.92, every wearer 1.81 to 2.06 (reports
    AyTmpNtxB9jbnJ2H, q23Tz8hnZGkvbLx6, NrpM7DJQBKWqbzVF, DpVmH4WRxL72nGwd, H2Zg1jRm93PpTqK4 of
    13 to 17 November 2026).
  - Drakefang Butcher's Rend (14118) deals twice its damage to Dragonkin: the tooltip's "Deals 2
    times as much damage to Dragonkin." is the row's second effect, a dummy of 2 (SpellEffect
    1324263, client 1.60.1.70938), applied as Lightcrest Hammer's against Undead is
    (`CREATURE_TYPE_DAMAGE_ITEMS`).
- Blizzard's WoW Forever hotfixes of 1 December 2026 (`tests/forever_hotfixes_20261201.rs`):
  - "Stamina now provides 15 health per point (was 10 health per point) of Stamina above 20
    points of Stamina." A player's health is 20 plus 15 a point above 20; a levelling sheet's
    base health is solved at the same rate. Pets keep 10: their health plays no part in a fight.
    The health matters where the fight reads it, such as Hellfire's health floor.
  - "Fixed an issue where Blizzard was still rolling for Clearcasting activations at lower ranks
    and rolling twice on max rank." A Blizzard cast rolls Arcane Concentration once, on the first
    enemy its dummy lands on, however many it hits, at the share of the chance its rank keeps for
    its level: all of it down to 12 levels under the mage, none from 32 under, a straight line
    between. Level 60 combat logs settle the ends (rank 6 gained Clearcasting on 8.76% of casts
    at 5 points, rank 1 on none); the line between is not measured. The reference rolls the
    whole chance on each enemy.
  - "Fingers of Frost no longer rolls 1 time for every target struck by an Area of Effect. It
    now rolls 1 time per wave of Blizzard." Improved Blizzard's chills of one wave, and a Cone of
    Cold's hits, roll once, on the first enemy they land on.
  - "Fixed an issue where succubus and incubus were not getting the correct spell critical
    strike chance." The Succubus keeps no spell crit of her own (the 25 November hotfix had left
    1.2% of her 6.2%): her spell crit is her master's, which Forever's developers gave on their
    tracker on 14 October 2026 as the intended chance for every demon.
  - Already modelled, no change: Frostfire Bolt takes Arcane Blast's spell damage once (the
    stacks add generic spell damage, not one bonus per school); a Pyroblast spends every Heating
    Up stack, so a second one back to back has none; Windfury Totem's strike carries the
    totem's attack power (since the hotfixes of 13 November); every physical periodic effect,
    item bleeds such as Barman Shanker's Rend included, ignores armor.
  - Not modelled: health from bandages and food and mana from drinks (drinks are seated;
    healing potions are, see Hellfire's health floor above), enemy damage in dungeons (the
    request sets the target's damage), item class lists and unique categories (the application
    picks the gear) and the Plated Armorfish food, which the consumable table lacks.
- Blizzard's level 60 item pass of 14 December 2026 ("WoW Forever Raid Items Update Incoming";
  the hotfix notes of that day: raid loot "modestly improved"), live hotfix push 114977, which no
  client build carries (the items' ItemSparse rows ship encrypted): 342 rows of
  `data/forever-client-items.jsonl` and `data/forever-live-items.jsonl` and 34 creature type
  bonuses hold the new values. Most raid and tier pieces rise from item level 65 to 68, 70 or 72
  with the stats, armor and weapon damage of the new level; others keep their level with other
  stats.
  - 56 rows are the level 60 Wowhead Forever tooltips of 15 December
    (`tests/forever_raid_items_20261214.rs`). The other 286 are Wowhead's Forever planner of the
    same day (`https://nether.wowhead.com/forever/data/gear-planner?dv=100`), whose values the 56
    tooltip rows match on every field; a tooltip that still shows item level 65 already shows the
    new stat lines (`tests/forever_raid_items_20261214_rest.rs`).
  - Five weapons swing slower: Dreampiercer 3.2, Wyr'raendor 3.7, Temerabor 3.5, Hexcalibur 3.4
    and Blackmaw Chopper 3.3. Regent's Veil trades its 15 health per 5 sec for 1% hit. Quel'Serrar's
    Sanctuary also grants 13 Defense.
  - Not carried: the pass's proc lines (Quel'Serrar's attack power against Dragonkin, Abysswalker
    Greathammer's Holy damage) and 18 items of the pass the item data does not hold. Hexcalibur's
    proc is modelled since 21 December 2026 (below).
- The item absorbs of Blizzard's WoW Forever hotfixes of 8 December 2026 ("to correct for the
  impact of the previously implemented increase in player stamina") hold 25% more under Forever's
  rules (`prepare::hotfix_113554::ITEM_ABSORBS_20261208`, `tests/forever_item_absorbs_20261208.rs`):
  Arena Grand Master 1350 (was 1080), Mark of the Red Flight 713 Fire (was 570), Gnomish Harm
  Prevention Belt 625 (was 500) and the Talisman of Arathor and Defiler's Talisman 770, 630, 490
  and 385 by version (were 616, 504, 392 and 308). The values are client 1.60.1.71427's rows, the
  first build to carry them. The reference keeps the frozen rows.
  - Not modelled: Blazing Emblem's and Jang'thraze the Protector's absorbs, Ankh of Life, the
    Recombobulators, the two Orbs, the lower Healthstone ranks and the food and drink of the same
    post, none of which a sim uses.
- Blizzard's WoW Forever hotfixes of 11 December 2026, live hotfix push 114997: lower ranks
  absorb and drain more "to improve leveling gameplay without increasing player power at level
  60" (`prepare::hotfix_113554::LOWER_RANKS_114997`, `tests/forever_drift_20261213.rs`). The
  reference keeps the frozen rows.
  - Power Word: Shield ranks 1 to 6 absorb 30% more, rank 7 20%, rank 8 15% and rank 9 7%; rank
    10 is unchanged. A level 38 priest's rank 6 holds 484 (was 373).
  - Ice Barrier ranks 1 and 2 absorb 20% more and rank 3 10%; Mana Shield ranks 1 to 4 20% and
    rank 5 8%; Fire Ward and Frost Ward ranks 1 to 3 30% and rank 4 15%. Mana Shield and the
    wards are not cast in a sim.
  - Drain Life ranks 1 to 4 drain 20% more a tick and rank 5 9%; rank 6 is unchanged. A level 30
    warlock's rank 3 drains 26 a tick (was 22).
  - Not modelled: elixir and Firewater durations (60 and 30 min) outlast every fight already.
- Blizzard's WoW Forever Hunter tuning of 4 December 2026 ("Class Tuning Incoming - December 4,
  7"), live hotfix push 114597 on client 1.60.1.71139, whose rows wago.tools carries for product
  wowf (`prepare::hotfix_113554`, `tests/forever_hunter_tuning_20261204.rs`). The reference keeps
  the frozen rows.
  - Arcane Shot ranks 1 to 8 deal 18, 25, 35, 60, 84, 122, 154 and 196 (were 25 to 280, "about
    30%" less). Its share of ranged Attack Power falls from 15% to
    10.5%: one level 60 Hunter's 188 normal hits (30 before, 158 after) sit at 340 to 346 after.
  - Summon Hawk's dive bomb deals 24, 35, 64 and 81 by rank (were 32, 47, 85 and 108) plus 4% of
    ranged Attack Power (was 5%, the row's fourth effect). No row states the hawk's own swings,
    so they kept the 10 November rate until the logs of 19 December 2026.
  - Hunter's Mark grants 15, 35, 60 and 90 ranged Attack Power by rank (rank 4 was 143), and
    Trueshot Aura 15, 30, 45, 65 and 90 (rank 5 was 100).
  - Lone Wolf is 15% damage done with no pet out (was 20%).
  - Volley's three ranks have a 30 sec cooldown on their own category 2521.
  - Strider Kick joins Aimed Shot's and Multi-Shot's cooldown category 2 with an 8 sec category
    cooldown, so it shares their timer: a cast of any of the three holds the other two for the
    caster's own category cooldown, 8 sec after Strider Kick and 6 sec after either shot.
- A Hunter's pet dying part way through the fight under Forever's rules
  (`tests/forever_lone_wolf_pet_death.rs`). `pet_uptime` below 1 disables the pet once less than
  that share of the fight remains, as the reference does; under Forever's rules the Hunter's damage
  done then gains Lone Wolf and loses Focused Fire (`owner_damage_at_death` on `hunter_pet`).
  Lone Wolf (415370) is "15% increased damage with all attacks while you do not have an active
  pet", and the pet carries an owner aura, Lone Wolf 415372 (APPLY_AREA_AURA_OWNER, 100 yards, no
  duration), that takes it back while the pet lives; every hotfix moved the two together. Focused
  Fire (1223755) is 2% "while your pet is active". With the pet kept for the whole fight Lone Wolf
  adds nothing, as before. The reference's rules change nothing at the pet's death.
- Blizzard's WoW Forever Rogue tuning of 4 December 2026 (the same post), live hotfix push 114623
  on client 1.60.1.71309, whose rows wago.tools carries for product wowf (`prepare::hotfix_113554`,
  `tests/classes/rogue/tuning_20261204.rs`). Players confirmed it in game on 5 December. The
  reference keeps the frozen rows.
  - Eviscerate ranks 1 to 9 deal about 11% more: rank 8, the one a level 60 rogue knows, 107 and
    168 a Combo Point (were 96 and 151); rank 9 120 and 189.
  - Garrote ticks about 18% harder (rank 6 109, was 92) and Rupture too (rank 6 41 and 5.58 a
    Combo Point a tick, were 35 and 4.73).
  - Instant Poison deals about 20% more (rank 6 91 to 121, was 76 to 100) and Deadly Poison ticks
    about 35% harder (rank 4, the one Forever's rogue brews, 24, was 18). Every lower rank moves
    with them.
  - The attack power shares rose with the base damage. They are server side, so no client row
    states them: these are our counts of Forever combat logs on Warcraft Logs (zone 3000), every
    third report that ended from 05:18 to 17:05 UTC on 5 December 2026 (753 reports read, 255
    level 60 rogues), and for the time before the push the fights from 04:30 UTC on 4 December to
    05:00 UTC on 5 December in 145 of the reports that began before it (102 rogues). A hit counts
    when it is not a crit, has no resist, absorb, block or overkill and falls outside the rogue's
    Kidney Shot, read before armor, for rogues whose main hand is not a dagger and who have no
    talent on the spell (Garrote without Opportunity, the poisons without Vile Poisons or Venom,
    the bleeds without Hemorrhage, Rupture's Serrated Blades divided out, Eviscerate's Coup de
    Grace 3/3 and Aggression 3/3 divided out). The attack power is the character sheet's: the
    logged attack power of the rogue's casts (for a tick or a poison the casts on both sides of
    it, when they agree) less floor(14 x the main hand's average damage / 2.4), the weapon's part
    the log's figure holds. Each share is the median of the rogues' medians, with a 95% range
    bootstrapped over rogues; rogues, reports and hits follow it.
    - Eviscerate, a Combo Point: 0.0288 before (0.0280 to 0.0297; 70 / 51 / 3,522) and 0.0325
      after (0.0319 to 0.0332; 118 / 103 / 6,552), 1.13 times (1.09 to 1.17) where the base rose
      1.113 times.
    - Garrote, a tick: 0.0286 before (0.0272 to 0.0295; 42 / 37 / 937) and 0.0347 after (0.0341
      to 0.0349; 97 / 85 / 3,046), 1.21 times (1.17 to 1.27) where the base rose 1.185 times.
    - Deadly Poison, a tick and stack: 0.0087 before (0.0082 to 0.0088; 17 / 15 / 1,849) and
      0.0118 after (0.0116 to 0.0120; 52 / 52 / 7,907), 1.36 times (1.33 to 1.45) where the base
      rose 1.333 times. One, three and five stacks read 0.0115, 0.0120 and 0.0117 a stack.
    - Instant Poison: 0.0089 before (0.0084 to 0.0093; 45 / 34 / 8,459) and 0.0110 after (0.0105
      to 0.0114; 105 / 98 / 20,494), 1.23 times (1.17 to 1.32) where the base rose 1.205 times.
    - Rupture, a tick at three to five Combo Points: 0.0341 after (0.0328 to 0.0344; 18 / 22 /
      354); one and two points read 0.0122 and 0.0232 on 4 rogues each. Only 6 rogues cast it
      before the push in these reports (0.027, 0.022 to 0.043), too few for a ratio of its own.
    The engine takes the readings after the push: 0.0325 a Combo Point for Eviscerate, 0.0347 a
    tick for Garrote, 0.011 for Instant Poison, 0.0118 a tick and stack for Deadly Poison, and for
    Rupture 0.034 a tick from three Combo Points with the one and two point steps raised alike
    (0.0113 and 0.0227). A kept share is outside every range but Rupture's, whose range after the
    push still lies above 0.03. The shares of before the push (0.03, 0.03, 0.01 and 0.009, with
    Rupture's 0.01 to 0.03) read 4 to 11% lower in the same count, so the new values are the
    logged ones, not the old ones times the raise.
    Two things the count had to set aside. 27 of the 213 rogue logs after 05:15 UTC still read
    the values of before the push on every spell, some of them eleven hours on: a session that
    began before the push keeps them. Each log is marked by its own base damage (the bases differ
    11 to 33%, the shares a few percent) and only the new ones count; in 35 more the base is new
    and Aggression still 15%, read apart. And a dagger main hand reads lower by the same rule
    (Garrote 0.0339 on 33 rogues, Deadly Poison 0.0107 on 10, Instant Poison 0.0089 on 15): its
    logged attack power less Strength and Agility is 88 higher at the median than a one-hand
    weapon's, so the rule takes too little off, and those rogues are left out. By the rule the
    share does not drift with the weapon's part (Garrote 0.0344, 0.0337 and 0.0346 on the thirds
    of rogues by weapon part, 554 to 701), and 28 rogues whose attack power moved 120 or more in
    a fight read a slope of 0.0349 a point of logged attack power, the weapon's part aside.
    Reports with the most hits counted: 3AWvQNxcKnkMbXCm, JxnR8fHb6V9TQ4Cz, A2dQHxb49GhV7ZXD,
    gxPm71AVd6wk9bpQ, KD7ZmLf1RJBNc9PQ, wQ4crPf3mBAg9LdG, wqFvkfDKZTnN8gG7, vKwgm16GqMYtrQAx,
    xJcH17ZhrKnpygvB, 6D4jV7wmqhWFQ2rg, ytQfcY1BkxdrAbF8 and x9AR8fBHMwgGvT16; before the push
    APdxy2JfRpQCY9bt, 7DNvQcVtpnBhm1L3, HpdFhbwKXTvxBWPz and rB8C9MP2pgRmyWvk.
  - Mutilate's hand strikes deal 100% weapon damage (were 90% under the notes of 2 November) and
    50% more against a poisoned target (was 20%).
  - Coup de Grace multiplies Eviscerate beside Aggression (1.2 x 1.3 = 1.56 at 3/3 of each),
    where the reference adds the two (1.5), from the same logs. A free fit of 8,488 Eviscerates
    by 138 rogues with both at 3/3 reads the factor at 1.55 on the base alone (1.51 to 1.58) and
    1.60 on the base and the Combo Points together (1.57 to 1.63). And the share only reads the
    same across talents when the two multiply: 0.0320 on 5 rogues with Coup de Grace alone,
    0.0314 on the 29 whose Aggression was still 15% and 0.0325 on the 118 with 30%, against
    0.0372 and 0.0426 for the last two if the talents added.
  - Aggression raises Sinister Strike and Eviscerate 10/20/30% (was 5/10/15%), Hemorrhage deals
    145% weapon damage, 210% with a dagger (were 100% and 145%), and its debuff raises the rogue's
    Rupture and Garrote 40% (was 15%).
  - Death Mark's cap is 50% higher: the push multiplies the tooltip's `$coup` by 1.5, which
    scales the cap only, not the stored share.
  - Boot Knife's trigger also leaves a buff (1329285) that takes 10 Energy off the next
    finishing move (Eviscerate, Slice and Dice, Expose Armor, Rupture, Kidney Shot or Death
    Mark): one charge, 10 sec, refreshed by the next trigger. It stacks with Poised.
  - Dual Wield Specialization raises off hand damage 50/100% (was 25/50%), the TraitDefinition
    curve the same push carries. The blue post does not list it; a tester's in-game tooltip at
    2/2 shows the 100%.
  - Not applied: Relentless Strikes (push 114663, no blue post) moves from a client proc to a
    scripted dummy with the same 20 a Combo Point, and its rank curve (4 to 20) is unchanged.
    Wowhead's Forever tooltip and talent text still read 4% a rank a Combo Point for 25 Energy,
    which the engine models, so it stays as it is until a tooltip shows otherwise.
- The Druid, Paladin, Priest and Shaman lines of the same post, live as hotfix pushes 114623
  (Holy Paladin, Shadow Priest, Shaman) and 114696 (Druid, Protection Paladin) on client
  1.60.1.71309, 5 December 2026 (`prepare::hotfix_113554`,
  `tests/classes/class_tuning_20261204.rs`). Wowhead's Forever tooltips agree. The reference keeps
  the frozen rows.
  - Druid: Natural Reaction's dodge 2/4/6/8/10% (was 1 to 5%) and Thick Hide's armor a point of
    defense skill beyond five times the level 1/2/3 (was 0.67/1.33/2; the post calls it armor per
    level, the client's text reads the effect as this engine models it). Lacerate's weapon damage
    a stack 20% on every rank (was 10%). The threat multipliers are server side, so the post's
    exact values apply with the rest of the Druid push: Maul 1.2 (was 1.75), Lacerate's hit 1.5
    and its bleed 2.3 (both 3.33), Primal Bite 2.1 (the reference's 1.5).
  - Paladin: Righteous Fury raises all threat 80% (was 33%), Improved Righteous Fury cuts damage
    taken 4/8/12% (was 3/6/9%). Seal of Fury's proc (rank 7 29, was 35; coefficient 0.082, was
    0.10), Judgement of Fury (rank 7 125 and 3.03 a level, were 153 and 3.69; coefficient 0.352,
    was 0.429) and Holy Shield (62, 90, 125 and 181, were 75, 110, 153 and 221; coefficient 0.065,
    was 0.08) on every rank. Seal of Fury's shield absorbs 100% of the Holy damage (was 50%).
  - Holy Paladin: Holy Shock's base heal rolls 132 to 142, 180 to 194, 266 to 286 and 369 to 399
    by rank. Oath of Light's three bonuses are half as much again (600, 175 and 345 at level 60).
    [Client roll data](https://github.com/wowsims/gamedata/blob/752387f7d61f5b97f2f747273add63f929da13fa/spells/paladin/holy.txt#L1182),
    [rank 1](https://www.wowhead.com/forever/spell=1311605),
    [rank 2](https://www.wowhead.com/forever/spell=25914),
    [rank 3](https://www.wowhead.com/forever/spell=25913),
    [rank 4](https://www.wowhead.com/forever/spell=25903).
  - Shadow Priest: Shadow Weaving 3% a stack (was 2%). Improved Mind Flay 18/35% a tick (was
    10/20%): the post says 18/25%, the live curve's second point is 35, which the engine follows.
  - Shaman: Call of Thunder also takes 50% off Lightning Bolt's and Chain Lightning's mana cost,
    multiplying what Convection leaves (a 220 mana bolt with Convection 5/5 costs 99 in combat
    logs of 5 December, 226 casts), and Lightning Mastery's cooldown is 2 min (was 3; logs read
    gaps from 120.2 s). Maelstrom Weapon also gives 1/3/5/7/9% spell hit by rank, and each stack
    raises the next Lightning Bolt's damage 3/6/9/12/15% by rank, a multiplier on top of the
    bolt's other percent talents that the bolt spends with the stacks (logs read five stacks at
    1.749 times the same shamans' bolts before the push, with Concussion 5/5, not 1.714).
- Blizzard's WoW Forever hotfixes of 8 December 2026 (`tests/forever_hotfixes_20261208.rs`), live
  hotfix push 114672 on client 1.60.1.71309, whose rows wago.tools carries for product wowf. The
  reference keeps its own rules.
  - "Pet auto attack damage reduced by 20%. This is a fix to a bug that caused pets to
    unintentionally receive an increase to the damage they dealt." (Hunter and Warlock). The push
    adds a MOD_AUTOATTACK_DAMAGE (aura 344) of -20 to Hunter Pet Scaling (415429, SpellEffect
    1377932) and to Warlock Pet Scaling (416189). A tamed pet's and a demon's main hand swing deal
    0.8 of what they did (`PET_AUTO_ATTACK_HOTFIX_20261208`); the Imp's Firebolt and the pets'
    abilities keep theirs. The tamed pet model had been read from logs that carried the bug: in
    Forever logs on Warcraft Logs (zone 3000) of 4 to 9 December (304 reports), level 60 pets
    swinging faster than every 0.9 s read 1.80 times the swing before speed and multipliers at the
    median (167 pets, 94,303 normal hits; the model's 1.2 s Cat with happiness and the Cat's 1.1
    gives 1.65, and 1.90 with Unleashed Fury 5/5), and 1.44 after the push (68 pets, 40,140 hits,
    0.80 of before). The demons follow
    the same creature table, so they take the same cut.
  - Summon Hawk's swings: "Fixed an issue where Summon Hawk's damage was previously reduced by too
    much." The same logs read the hawks' normal swings at 0.776 of the model's fixed part plus
    0.028 of the owner's attack power both before the push (241 hawks) and after it (85 hawks),
    so the fix moved no swing a log shows, and the hawk keeps its model. No client row of the
    push touches Summon Hawk. The logs of 19 December 2026 replace that model.
  - "Hunter pets were gaining too much hit chance, and now they gain hit chance from the Hunter's
    Ranged Hit Chance." The pet already took its hunter's ranged hit chance (the owner's hit plus
    ranged only hit, from 20 October), so nothing changes.
  - Pet health and Mend Pet and Health Funnel healing up 25%: the pet's health plays no part in a
    fight, and a pet's death part way is the request's `pet_uptime`. Mend Pet and Health Funnel
    are not cast.
  - "Fixed a bug where Iceblade Hacker, Warblade of Caer Darrow, Dreadfrost Saber, and the Defias
    Enforcer's Garb set bonus could be incorrectly activated by non-damaging attacks or could be
    incorrectly activated twice by Execute." Iceblade Hacker's and Warblade of Caer Darrow's Frost
    hit and the five piece's Defias Juggernaut now take only a landed hit that dealt damage
    (`require_damage` on its `stat_proc`). Dreadfrost Saber's frost hit already did. An Execute
    rolled each once already: only Windfury Totem gives a second roll, through its own attack.
  - "The Revelation Enchant is no longer incorrectly consumed by the initial cast of Holy Shock and
    Light's Vigil, preventing those spells from critically striking." Wowhead's Forever tooltip of
    the Paladin buff (1323419) names every Holy Shock rank and Light's Vigil. The pinned rows lack
    Holy Shock ranks 2 to 4 (20473, 20929, 20930) and their heals, so their live class flags
    (SpellClassOptions, 0x200000) come from the client; ranks 2 to 4 now take the crit and spend
    the buff. A Light's Vigil cast, and in the healer sim the party heal a vigil's Holy Shock
    triggers, take the crit and leave the buff for that Holy Shock to spend.
  - "Touch of the Grave now does 4% of the Undead's maximum health as damage (was 5%) and now heals
    for 25% more": the drain (1260198) is a Health Leech of 4 with a 1.25 multiplier in the push.
  - Healthstones' 25% more healing goes with the Healthstone work of engine PR #437 (Major
    Healthstone, 1800). The food and drink and the absorb items heal or shield the player only,
    which no damage sim reads.
  - "Lesser Arcanum of Constitution Health increased by 50%. Tooltip will be updated at a later
    date." (Items and Spells). SpellItemEnchantment 1503 grants 150 Health (was 100) under
    Forever's rules (`forever_enchant_hotfixes` in `prepare::items`,
    `tests/forever_enchant_hotfixes_20261209.rs`). The client row still reads "HP +100" (spell
    15388's SpellEffect 691953, aura 34, base points 100 at build 1.60.1.71346, wago.tools product
    wowf), so the change is the server's and the post is the source. Health reaches a damage sim
    through Touch of the Grave, 4% of the Undead's maximum health.
- Blizzard's WoW Forever hotfixes of 9 December 2026 (`tests/forever_enchant_hotfixes_20261209.rs`,
  Forever preparation only, the reference keeps its own):
  - "Enchant Bracer - Lesser Deflection and Enchant Necklace - Deflection now grant their stated +5
    Defense (was incorrectly +2)." (Professions, Enchanting). Both are SpellItemEnchantment 925
    (client row "Defense +5", effect type 3, arg spell 13930), which grants 5 Defense (was 2)
    (`forever_enchant_hotfixes` in `prepare::items`). Spell 13930's SpellEffect 691136 (aura 30
    on skill 95, Defense) still has base points 2 at build 1.60.1.71346, so the change is the
    server's and the post is the source.
- Heroic Strike, Cleave and Slam add whole numbers of flat threat, from Forever combat logs on
  client 1.60.1.70862 (8 November 2026). Heroic Strike ranks 1 to 4 add 17, 28, 40 and 60 (Rank
  4 measured at 60.08 over 104 clean readings, Rank 3 at 39.99) and ranks 5 and up 2.5 a spell
  level (80 to 150); Cleave rank 2 adds 46 and ranks 3 to 5 the 1.5 a spell level ranks 1 and 2
  measure (60 and 75; rank 5 below); Slam adds 1.5 a spell level on every rank, rounded (Rank 1 at
  spell level 20 adds 30, rank 2 45). A protection warrior's combat and threat logs at levels 46
  to 59 (clients 1.60.1.70862 to 1.60.1.70938) read Cleave rank 4 (11609) at 80.2 over 53
  Cleaves, 80 split over the targets it lands on, so rank 5 (20569, not measured) takes rank 4's
  1.6 a spell level, 96. Shield Slam ranks 2 and 3 read 202.85 over 379 slams and 229.25 over 36,
  not rank 1's 4.45 a spell level (214 and 240): ranks 1 to 3 add 178, 203 and 229, and rank 4
  (not measured) takes the line through ranks 2 and 3, 255. The reference adds 2.54 a spell level for Heroic Strike, 1.53 for
  Cleave and a flat 140 for every rank of Slam (`tests/classes/warrior/flat_threat.rs`).
- Bloodrage's threat, from Forever combat logs: its instant 10 rage makes 50 threat in Battle
  and Defensive Stance alike while its ticks take the stance, and rage gained before the pull
  (a prepull Bloodrage's, which the protection presets cast 10 seconds out) makes none. The
  reference scales all of it by the stance and books the prepull rage too
  (`instant_threat_unscaled` on `bloodrage`, `no_threat_before_pull` on `rage_bar`,
  `tests/classes/warrior/bloodrage.rs`).
- A block takes off a whole number: the sheet's block value, floor(shield + Strength x 0.05 - 1),
  so a 6 shield at 59 Strength blocks 7 (the same measurements). Preparation floors the block
  value with an aura's multiplier applied, for the target's swing at a tank and for Shield Slam's
  bonus; the reference takes off the fraction. Whether the game floors the shield or the product
  when a multiplier applies is not measured (`src/prepare/enemy/tests.rs`,
  `tests/forever_physical_damage_20261107.rs`).
- A physical row that deals school damage takes the caster's flat physical damage bonus (from
  gear) at the row's bonus coefficient column, never as spell power: Revenge and Hamstring state 1
  and take all of it, Thunder Clap, Victory Rush and Shield Bash state 0 and take none, and Rend's
  ticks, with no coefficient, take none (the same measurements). A weapon strike keeps taking the
  bonus whole. Preparation carries the column as `physical_school_coefficient` on the spell, for
  a spell that names no coefficient of its own; the reference gives every physical spell the
  whole bonus (`tests/forever_physical_damage_20261107.rs`).
- A physical hit that deals school damage rolls its base points a half Variance either side and
  lands on a whole number, with attack power added on top unspread: Revenge rank 1 states 22 with
  a Variance of 0.154 and lands on 20 to 24, the two ends rarer than the three between, and a
  pet's Claw and Bite and Eviscerate roll the same way (the same measurements); the pet strikes
  the exporter has as a literal range, a Cat's Claw 43 to 59, round the same. Every physical
  school damage row of the client table has no per level gain, which would be added after the
  rounding, so the row's average is its base points (`physical_rolls_are_whole`,
  `src/prepare/physical_damage.rs`). The reference rolls the span without rounding
  (`src/classes/warrior/spells/revenge.rs`).
- Four item gaps found in real sims refused on 9 November 2026 (`tests/forever_item_gaps_20261109.rs`,
  fixtures `forever-gaps/*mallet*`, `*defias*`, `*dualblade*` and `*sword-of-zeal*`):
  - Ceremonial Mallet (279885), an item the client ships with an encrypted ItemSparse row, from
    Wowhead's Forever tooltip: Two-Hand Mace, item level 42, 107 to 161 damage, speed 3.60, +15
    Stamina, "Equip: +22 Attack Power" and "Equip: +33 Attack Power against Undead". The row holds
    the plain stats, as the other Forever client items do; the line against Undead is a creature
    type bonus no item row can state, so `tools/rust_client_items.py` writes it beside the row to
    `data/forever-client-item-bonuses.jsonl`. Forever's preparation gives the item a permanent
    aura (an item swap toggles it, as Mark of the Champion's), and the export describes a
    `mob_type_bonus` of 33 melee attack power when every target is Undead. A target of another
    type or of none, as MythicSim's requests carry, never takes it. Melee attack power only, as
    the client's creature type auras (aura 102) are; whether the game also adds it to ranged
    attack power is not measured. The reference refuses the item as unknown.
  - Defias Leather's 4 piece, Devious Strike (client set spell 1292028 of ItemSetSpell 161, bleed
    1292029), from the Forever tooltip "Grants your melee attacks a 5% chance when striking from
    behind to hit a vital point, causing the target to Bleed for 68 to 83 Physical damage over
    5 sec". The set already registered the listener; nothing claimed it, so the gate refused every
    wearer. The export now describes it: a 5% chance on the wearer's landed white hits for a
    bleed of 15 a second for 5 seconds on the unit hit (the row's 15 base points and 0.2
    variance make 67.5 to 82.5 over five ticks, the tooltip's 68 to 83; the engine ticks the
    average, 75 a proc), with no roll to land. The row states Periodic Can Crit, so ticks roll the
    physical crit, and like every physical dot they take no armor: a periodic tick that can crit
    skips armor as a plain one does (`calc_damage_internal`), where it was taking the target's
    armor through a weapon or set proc's dot. The listener exists only when the wearer is behind
    the target, which every request is unless it sets `inFrontOfTarget`. The set's other
    bonuses are as before: two pieces give 5 Arcane Resistance, five give Increased Daggers +1,
    and three give 15 attack power against humanoids, which a target of no type never takes (a
    request that names a Humanoid target is still refused for the table's bonus stats). The
    reference's set has no fourth piece bonus and its rules prepare none.
  - Guardian's Dualblade (273046), "Equip: When damaged, has a chance to grant you 1080 armor for
    12 sec (Proc chance: 33%, 1m cooldown)" (trigger 1293342, buff 1293345). Its trigger row
    names every damage taken bit, so its callbacks are the hit taken and the periodic damage
    taken, which the exporter's list of hit taken procs did not read. Nothing damages a player
    who is not tanked, so the aura is inert there and the request runs, with no stat aura added
    for a proc that cannot come up; a tank takes the target's swings, each landed hit rolls the
    33% behind the item's minute of cooldown, and the 1080 armor is one of the stat aura
    combinations the target's swings read. The periodic callback never fires, since nothing puts
    a damage over time on the wearer. Under the reference's rules the exporter has no entry
    and refuses the aura as before.
  - A swap onto Sword of Zeal (6622) or Argent Avenger (13246): the helper that adds a weapon
    proc for a custom aura (`AddWeaponProcAura`) registers no item swap callback in the reference,
    so a swap that moves the weapon left the proc's trigger up or down as it was and the swap
    preparation refused the item's effect. Forever's rules register the trigger with the item
    (`register_item_proc`), as every other weapon proc's is, so it is up while the weapon is in
    the hand. A weapon worn without a swap is unchanged. Of the 323 weapons with effects, these
    two and Guardian's Dualblade were the swap weapons this refused beyond a swap's own
    limits.
  - A swap onto Dragon's Call (10847), from the 9 November 2026 follow-up: the weapon's Emerald
    Dragon Whelp is a gear pet the reference builds only for a Dragon's Call in a hand at the
    pull (`RegisterGearPetConstructor`), and the proc opted out without it, so a swap set holding
    the weapon (the Manual Crowd Pummeler opener, an advanced weapon swap set) was refused. Under
    Forever's rules the whelp is also built for a Dragon's Call in a hand of the swap set. It stays
    disabled until a proc summons it, the weapon's proc trigger is switched with the weapon as
    every weapon proc's is, and its proc chances follow the weapon in the hand (the rate is per
    minute of the weapon's swing speed, so the set's weapon rolls it). The proc can therefore come
    only while the weapon is equipped, and a whelp already out stays its 15 seconds after a swap
    away, as any summoned guardian does. The client has no creature rows for the whelp and
    Wowhead's Forever tooltip (10 November 2026) states no rate or duration ("a short period of
    time"), so the 1 PPM, the 45 second category cooldown and the 15 second summon are those the
    worn weapon already used. A Dragon's Call worn without a swap is unchanged, and the
    reference's rules keep refusing the swap. Of the 1,774 main hand capable weapons the swap
    survey ran (a Retribution Paladin, the weapon in the swap set against the same weapon worn),
    184 have an effect that shows in a fight and each follows a swap now, 1,584 show none, and
    the 6 the swap refuses are limits of the swap itself, not of a weapon proc: Dwarven Tree Chopper (2907),
    Servomechanic Sledgehammer (4548) and Shard of the Defiler (17142) carry Expertise or cast
    speed the stat auras hold fixed, Spire of the Stoneshaper (12532) and Headmaster's Charge
    (13937) are on use weapons whose spell flags a swap changes (only the Pummeler's is followed),
    and Runeblade of Baron Rivendare (13505) has a movement aura that displaces another. Six more
    were refused before the creature type fix below. The two with expertise run since the
    expertise follow-up below.
  - Expertise in a swap set, from a Droptimizer run refused on 9 November 2026 (a level 37
    Retribution Paladin on the Pummeler opener, Servomechanic Sledgehammer's set): the runtime
    held expertise at the pull's value, so a swap set whose weapon carries expertise rating
    (Servomechanic Sledgehammer 10, Dwarven Tree Chopper 6) was refused. Expertise is now one of
    the stats the stat aura combinations carry when one changes it, and the target's dodge and
    parry against the player read it live. This is not a departure: the reference reads the
    unit's expertise live too, and a request whose combinations leave expertise alone carries
    nothing new (`tests/swap_expertise_20261109.rs`).
  - An item with an attack power bonus against a creature type (Ceremonial Mallet, Mugg's Jabber
    and Crosser, Scarlet Malice, Katerina's Shanker, Beastslayer's Trident) in a swap set against
    a target of another type: the bonus was described only when it applied, so the swap's toggling
    of the item's aura was refused. With an item swap the effect is now described at zero.
- Two Forever effect items that refused real sims on 9 November 2026, whose client spell rows are
  partly encrypted (`tests/forever_effect_items_20261110.rs`, fixtures `forever-gaps/*serpentbane*`
  and `*bigger-rock*`). `tools/rust_client_items.py` takes their rows with the use or chance on
  hit line left out (`ENGINE_EFFECT`, the exact line, numbers included), and
  `src/data/forever_client_spells.rs` restates the spell rows the pinned store lacks, read after
  it: the readable client rows (wago.tools SpellEffect, SpellCategories and ItemEffect, 10
  November 2026) and, for the encrypted ones, the Wowhead Forever tooltip. Fields neither states
  stay zero (no range, no missile travel, no spell power or attack power share); the ticks may
  crit, as 19 of the 20 Forever-added periodic damage rows in the pinned store state
  (`src/prepare/forever_effect_items.rs`).
  - Serpentbane Crown (274609), head, mail, item level 42, 213 armor, +16 Stamina, +8 Nature
    Resistance. Its use (spell 1295039, ItemEffect 234016: 5 min cooldown, 10 sec on the shared
    on-use category 1141) is a damage on-use item as Everlook Pathcarver's: a Fire hit of 100
    (variance 0.23, the tooltip's 89 to 112) on the magic table, and five ticks of 45 every 2
    sec (225 over 10 sec), both with no coefficient (client SpellEffect). School and duration
    are the tooltip's. "Inflicts 2 times as much damage to Beast and Serpentine targets": against
    a Beast target the hit and the ticks are doubled; a Serpentine target is no creature type a
    request names.
  - Bigger Rock on Bigger Stick (279480), two-hand mace, item level 47, 112 to 168, speed 3.40,
    +14 Strength, and Rock on Stick (279852), its one-hand twin (57 to 107, speed 2.60, +4
    Strength). "Chance on hit: Bash the target in the face, causing 14 (7) Physical damage every
    2 sec for 20 sec." The client states no rate (ItemEffect trigger type 2), so it rolls the
    rate the reference's chance on hit items without one roll here (1.8% per second of weapon
    speed, `docs/forever-chance-on-hit.md`), on the weapon's own landed hits, and puts ten ticks
    on the unit hit with no hit roll of its own. Melee defense and the bleed mechanic are the
    client's (SpellCategories); the amount, period, duration and Physical school the tooltip's,
    as the spell's SpellEffect row is encrypted. The ticks take no armor, as every physical
    damage over time here.
  The reference's rules still refuse the three items as unknown.
- Dreadfrost Saber (274603), a Forever main hand sword that refused players' sims
  (`tests/forever_dreadfrost_saber_20261110.rs`): item level 40, 46 to 86, speed 2.40, +8 Stamina,
  "Equip: Adds 1 Frost damage to your melee attacks." `tools/rust_client_items.py` takes its row
  with the equip line left out (`ENGINE_EFFECT`), and `src/data/forever_client_spells.rs` restates
  its two spell rows, which the pinned store lacks. Neither is encrypted, so every field is the
  client's (wago.tools `product=wowf`, 10 November 2026): the equip aura 1294939 (ItemEffect
  234011) is a proc trigger aura with a chance of 100 on melee swings and melee abilities dealt
  (SpellAuraOptions proc mask 20, Fiery Plate Gauntlets' own) by the main hand alone (the second
  mask word's 32, as Iceblade Hacker's "Melee attacks with this weapon"), and it casts 1294940, a
  Frost hit of 1 on the magic table with no variance and no coefficient (SpellEffect 1316648,
  SpellCategories 188896). So it is a spell data damage proc, as Fiery Plate Gauntlets' is in the
  reference (`src/prepare/forever_effect_items.rs`): every landed main hand melee hit that deals
  damage casts the hit on the unit hit, with no roll, and the hit rolls the magic hit table as
  the gauntlets' Fire Strike does. An off hand weapon's hits never cast it. The reference's rules
  still refuse the item as unknown.
- Totem of Tides (22345), which refused a Restoration Shaman's sims on 30 November 2026
  (`tests/totem_of_tides_20261201.rs`): "Equip: Reduces the Mana cost of Riptide by 5%." Its row
  is a client item row (a totem relic, item level 62) with the equip line left out
  (`ENGINE_EFFECT`). Its equip spell 27797 (ItemEffect 103193; wago.tools `product=wowf`, client
  1.60.1.71139) has one effect, SpellEffect 704732: a percent modifier of -5 (aura 108) on cost
  (misc 14) on class mask word 2 bit 16, the bit of every rank of Riptide (408521, 1239242,
  1239243). Under Forever's rules Riptide's ranks carry a bit of their own beside the heal mask
  and take -0.05 in the additive cost percentage. The reference's rules do not know the item.
- Totem of Rage (22395) and Maw of Min'loth (274608), which refused players' sims on 10 November
  2026 (`tests/forever_totem_of_rage_maw_of_minloth_20261111.rs`). `tools/rust_client_items.py`
  takes both rows with the equip line left out (`ENGINE_EFFECT`), and now writes a relic
  (InventoryType 28: a libram, idol or totem) as the reference rows hold one, in the ranged slot.
  Every field below is the client's (wago.tools `product=wowf`, 11 November 2026); none is
  encrypted.
  - Totem of Rage, item level 57: "Equip: Increases the damage of your Shock spells by 2%." Its
    equip spell 27859 (ItemEffect 102980) is not in the pinned store. The live row has two
    effects: a percent damage modifier of 2 (SpellEffect 704622, aura 108, misc 0) on class mask
    0x90100000, the bits of Earth Shock, Flame Shock and Frost Shock, and the same of 2 on damage
    over time (SpellEffect 1328150, misc 22) on Flame Shock's bit. So each shock's hit and Flame
    Shock's ticks take 0.02 in the additive damage modifier, where the talents' percentages of
    the same aura go (Concussion); beside Concussion and Call of Flame it is a little under 2% of
    the spell's damage. Classic's flat 30 is not used.
  - Maw of Min'loth, a shield, item level 42, 1287 Armor, 22 Block, +8 Stamina: "Equip: When
    struck in melee combat, has a 10% chance of stealing 40 life from the target enemy. (Proc
    chance: 10%, 3s cooldown)". `src/data/forever_client_spells.rs` restates its two rows: the
    equip aura 1295064 (ItemEffect 234017; SpellAuraOptions 247408: chance 10, proc mask 40,
    melee swings and abilities taken, and a 3000 ms proc recovery) casts 1295065, a Health Leech
    of 40 from the attacker, Physical, on the melee table, with no variance and no coefficient
    (SpellEffect 1316866, SpellCategories 184098). It is a spell data damage proc, as Skullflame
    Shield's Drain Life (18815 casting 18817) is in the reference
    (`src/prepare/forever_effect_items.rs`): only a character who tanks the target is struck, the
    hit rolls the melee table, and the health the leech returns to the wearer is not modelled, as
    Skullflame Shield's is not.
  The reference's rules still refuse both items as unknown.
- Gahz'ridian Detector (9978), a quest reward that refused a Feral Druid's Quick Sims on 10
  November 2026 (`tests/forever_gahzridian_detector_20261111.rs`): item level 1, "Quest Item",
  Unique, Head, "Equip: Nearby Gahz'ridian appears on the minimap." Its Item row is of the
  client's quest class (12), not armor, so `tools/rust_client_items.py` names it
  (`WORN_QUEST_ITEMS`) and writes an armor row with no armor type, and leaves the equip line out
  of the row (`NO_FIGHT_EFFECT`): its equip spell Detect Gahz'ridian (11992, ItemEffect 98962) is
  one resource tracking aura (SpellEffect 688737, aura 45; wago.tools `product=wowf`, client
  1.60.1.70888, 11 November 2026). The row has no armor, no stats and no effect, so wearing it is
  wearing nothing on the head, roll for roll. The reference's rules still refuse it as unknown.
- Torch of Retribution (10515) is refused under Forever's rules
  (`tests/forever_torch_of_retribution_20261118.rs`, 18 November 2026). The reference row is a
  weapon of speed 0.5 that hits for 0 to 1; the live client's Item row is of the armor class
  (class 4, subclass 0, two-hand slot, build 1.60.1.70959) and its tooltip states no damage and
  no speed, the one reference weapon row that is no weapon in the client. Swung at 0.5 a seal
  lands four times as often as on a real two-hander: a Retribution Paladin holding it read 1,351
  DPS against 996 with its reference weapon. The application already refused it in Best Gear and
  the Droptimizer; preparation now refuses it by name for every sim (`prepare/items.rs`). The
  reference's rules keep the row.
- Toofbreaker (286430), a Forever one-hand mace that refused a Combat Rogue's Quick Sims on 10
  November 2026 (`tests/forever_toofbreaker_20261111.rs`): item level 45, 40 to 75, speed 1.90,
  +7 Strength, +5 Stamina, "Chance on hit: Bash the target, causing 42 Physical damage. Deals 2
  times as much damage if the target is facing you." `tools/rust_client_items.py` takes its row
  with the chance on hit line left out (`ENGINE_EFFECT`), and `src/data/forever_client_spells.rs`
  restates its spell row, which the pinned store lacks. It is not encrypted, so every field is
  the client's (wago.tools `product=wowf`, client 1.60.1.70888, 11 November 2026): ItemEffect
  238089 is a chance on hit (trigger type 2) of Toofbreak (1320269) with no rate and no cooldown,
  and the spell is a School Damage of 42 on the target, Physical, on the melee table, with no
  variance and no coefficient (SpellEffect 1354774, SpellMisc 866009, SpellCategories 189061),
  beside a dummy effect with base points 2, the tooltip's "2 times" (SpellEffect 1354775).
  - The rate is assumed. The client states none, so the bash rolls the rate the Rock on Stick
    weapons and the reference's chance on hit items without one roll here (1.8% per second of
    weapon speed, 3.42% a swing at 1.90, `docs/forever-chance-on-hit.md`), on the weapon's own
    landed hits, in either hand.
  - The hit rolls the melee table, may crit, and takes the target's armor, as a direct Physical
    hit does (the Rock on Stick weapons' ticks take none).
  - "Deals 2 times as much damage if the target is facing you": the bash's damage multiplier is
    2 for a character the target faces for the fight, which is one in front of the target (the
    request's `inFrontOfTarget`, the flag Backstab, Shred and Ambush read) or one a target swings
    at, since a target faces its tank. A character behind the target deals the row's 42
    (`forever_effect_items::FACING_DAMAGE_ITEMS`). With several targets the one flag stands for
    all of them, as it does for Backstab.
  The reference's rules still refuse the item as unknown.
- Items and set bonuses that refused players' Quick Sims on 11 and 12 November 2026
  (`tests/forever_client_items_20261112.rs`), from Wowhead's Forever tooltips and the client rows
  wago.tools serves (`product=wowf`, client 1.60.1.70888) on 12 November 2026:
  - Krol'dok Battlegear (ItemSet 2135): the (2) +100 Armor (Increased Armor 100, 1324287: an
    armor aura of 100) and the (3) Increased Defense +5 (1324288: a skill aura of 5 on Defense)
    are applied, as Ironweave Battlesuit's Armor and Imperial Plate's Defense are. The (4) chance
    on block to heal for 14 to 23 (Krol'dok Resolve, 1324298) and the (5) Stamina when taking
    damage (Ogre Dominance, 1324309) are procs whose tooltips say "chance" and "high chance"; they
    are applied since 13 November 2026 (`tests/forever_client_items_tank_procs_20261113.rs`), see
    below.
  - Defias Enforcer's Garb (ItemSet 2136), five leather pieces the reference does not register:
    Mask 287019 (124 Armor, +20 Stamina, 1% less dodged or parried, +30 Attack Power),
    Shoulderpads 276741 (115 Armor, +13 Stamina, 0.5% crit, +28 Attack Power), Chest 287020 (156
    Armor, +14 Strength, +22 Agility, +11 Stamina), Legguards 276746 (138 Armor, +20 Agility, +16
    Fire Resistance, 1% hit) and Prowlers 287021 (105 Armor, +16 Stamina, +28 Attack Power). The
    (2) +10 Fire Resistance (1324673), (3) +15 Stamina (1324674, whose name says 10 and whose row
    and tooltip say 15) and (4) Increased Swords +1 (1324675) are applied. The (5) "Melee attacks
    have a chance to increase your Critical Strike chance by 2% for 20 sec" (Defias Juggernaut,
    1324684) runs at 1 proc per minute on landed melee hits of either hand, priced on the hitting
    weapon: four five piece wearers on forever.warcraftlogs.com (22 November 2026) gained it 548
    times in about 111 minutes of melee, up 35 to 55% of the time. From 13 to 22 November every
    landed main hand hit refreshed it (the row's ProcChance 100 read as the rate). Since 11
    December 2026 a proc starts a 10 sec cooldown: the live Wowhead Forever tooltip of 1324684
    reads "(10s cooldown)" (the client's SpellAuraOptions row 248691 still states none), and in
    the public Forever dungeon reports listed on 10 December (2,492 reports, 8 wearers after the
    server hotfix of 8 December) 2 of 293 gaps between one wearer's procs were under 10 sec (0.53
    sec on an unnamed unit, and 9.99 sec), against 72 of 224 for a wearer on 6 December.
  - Heart of the Primeval (274615), a trinket of item level 40: +18 Frost Resistance and "Use:
    Increases damage and healing done by magical spells and effects by up to 19 for 30 sec. (6
    Min Cooldown)". ItemEffect 234049 uses Heart of the Primeval (1295233) with no cooldowns of
    its own, so the spell's stand (SpellCooldowns 99612: 360000 ms, and 30000 ms on category
    1141, the one the reference's stat trinkets share); SpellEffect 1317148 and 1348726 are 19
    damage done and 19 healing done, SpellMisc 842632 a duration of 30 sec. The row carries the
    use as an item effect, as Talisman of Ephemeral Power's row does, and the shared stat on-use
    constructor registers it (`forever_effect_items::ON_USE_STAT_ITEMS`).
  - Zealot Plate (274651), a plate chest of item level 48 (509 Armor, +13 Strength): "Equip: When
    struck in combat, has a chance to energize you for 66 to 110 mana. This effect cannot occur
    more than once every 15 sec." Proc Self Energize 88 (1294668, ItemEffect 233963) has
    ProcChance 100, melee hits taken and a proc recovery of 15000 ms, and casts Zealotry
    (1294666), an Energize of 88 with a variance of 0.5. Girdle of Extracted Answers (276742), a
    plate waist of item level 53 (313 Armor, +12 Strength, +15 Stamina): "Equip: Deals 20 to 30
    Physical damage every time you block." Shield Spike (1308777, ItemEffect 236443) is a damage
    on proc aura of 25 with a variance of 0.4, and SpellCooldowns 100881 gives it a recovery of
    5000 ms. Both are applied since 13 November 2026, with Krol'dok Battlegear's (4) and (5), under
    one decision (the owner's, 13 November 2026): the client rows are read literally, so a
    ProcChance of 100 is the rate, gated by each row's own recovery or cooldown, whatever the
    tooltip's "chance" or "high chance" (`forever_tank_procs`). A real player's Protection Warrior
    refused with "set bonus Krol'dok Battlegear 4P is not prepared yet (item 287013)" ten times
    in a day, and a Zealot Plate tank with a mana bar with "item 274651 has an effect not
    prepared yet (mana when struck on a character the target attacks)".
    - Krol'dok Battlegear (4), Krol'dok Resolve (1324298, SpellAuraOptions 248630: ProcChance 100,
      ProcTypeMask 680, no recovery), casts 1324296, a Heal of 18 with a variance of 0.5 (13.5 to
      22.5, the tooltip's 14 to 23). Every block heals the wearer, through a heal spell that can
      crit. The second effect (a Dummy of 44) is the doubling in Strongholds and Cities, which no
      fight is in. The pinned store files the row's chance as stated by no one (ProcChanceSource
      3), so preparation states a chance of 1.
    - Krol'dok Battlegear (5), Ogre Dominance (1324309, SpellAuraOptions 248632: ProcChance 100,
      ProcCategoryRecovery 3000), applies 1324308: +1 Stamina (Mod Stat, Misc 2) for 30 sec
      (SpellMisc 869924, DurationIndex 9), up to 20 stacks (CumulativeAura 20). Every landed
      hit taken that deals damage, at most once in 3 sec, refreshes the buff and adds a stack a
      spell batch window later. The buff's two other effects, a Mod Scale of 0.5 and a Mod
      Transform at 20 stacks that triggers 1324682, change the model and no stat. The stacks are
      a stat aura of five bits in the combinations the runtime reads, and the Health they move is
      carried (`stat_auras`); a tank that wears five pieces also wears whatever other stat auras
      its gear and buffs give, which together may not exceed the 16 bits Forever's rules allow.
    - Zealot Plate, Proc Self Energize 88 (1294668, SpellAuraOptions 246043: ProcChance 100,
      ProcTypeMask 40, ProcCategoryRecovery 15000), casts Zealotry (1294666), an Energize of 88
      with a variance of 0.5 on mana: each landed melee hit taken that deals damage, at most once
      in 15 sec, restores 66 to 110 mana to a wearer with a mana bar, at once.
    - Girdle of Extracted Answers, Shield Spike (1308777, SpellAuraOptions 247236: ProcChance
      100, ProcTypeMask 40), a Proc Trigger Damage aura of 25 with a variance of 0.4 (20 to 30)
      Physical. Every block deals a roll of it to the attacker, at most once in 5 sec. The 5000
      ms is SpellCooldowns 100881, the spell's own cooldown (ItemEffect 236443 states none of its
      own, -1, and SpellAuraOptions has no ProcCategoryRecovery), which the tooltip reads as "5
      sec cooldown"; it gates the proc as a recovery would. The damage is the aura's own, so it
      rolls no attack table: it never misses and cannot crit, and takes the armor and
      resistances of a hit of its school (`always_hit`).
    A character no target attacks is never struck and never blocks, and wears each as a plain
    item: the listeners are inert, and Ogre Dominance's stacks are no stat aura. A tank with no
    mana bar gains nothing from Zealot Plate, and one with no shield never blocks.
  - Zarla's Snack Pouch (276744), a unique trinket of item level 55 (+13 Nature Resistance, 11
    spell damage and healing) whose use "Calls forth a Black Dragon Whelp to protect you in
    battle for a short period of time" (15 Min Cooldown). Its use spell 1315190 summons creature
    274297 (SpellEffect 1347318), and no client row states what the whelp deals. It was refused
    as unknown until four Quick Sims and a Droptimizer of 13 November 2026 failed on it; since
    then the row is taken from the tooltip with the use left out (`tools/rust_client_items.py`,
    UNPRESSED_USE), so the pouch is worn with its stats and the whelp is never summoned
    (`tests/forever_client_items_20261113_pouch.rs`).
    What the whelp does is in public combat logs, measured on 28 November 2026 for a later
    model (55 summons in 25 forever.warcraftlogs.com dungeon reports, among them
    nqpF932JYhTLatr6, P2r6JnBhkmdZfL4z and ktQb4zJmVBTn8XFM): it stays 15 sec (the last cast
    begins by 14.9 sec) and chain casts Fireball (9053), a 3.0 sec cast begun again 0.27 sec
    after the last ends, so four land on a target that is there throughout. A full hit deals
    206 to 294 Fire before the target's modifiers, 241 on average (80 hits), and none of 97
    landed Fireballs was a crit. It swings in melee only when it cannot cast (45 swings, 68 to
    87 before glancing, 29 of them glancing). Its level is not stated anywhere: 48 of 146
    Fireballs missed, 17 of 36 on the level 62 bosses of Upper Blackrock Spire and none of 8 on
    Princess Theradras (51), which a caster of level 55 to 57 gives, so against a level 63
    target between half and three quarters would miss. More logs are needed to settle the
    level before the use is modelled.
  The reference's rules still refuse every one of these items as unknown.
- Darkmoon Card: Blue Dragon (19288) rolls 3% under Forever's rules, as the live game states it:
  "Equip: 3% chance on successful spellcast to increase your Spirit by 150 for 15 sec. (Proc
  chance: 3%)" (Wowhead's Forever tooltip of the item and of its equip spell, Aura of the Blue
  Dragon 23688, 27 November 2026). The pinned client's row of 23688 rolls 2%, and so does the row
  wago.tools serves for `product=wowf` (SpellAuraOptions 132982), so the 3% is a hotfix the
  build's table does not carry; the reference's rules keep 2%
  (`forever_effect_items::live_stat_proc_chance`, `tests/forever_blue_dragon_20261128.rs`). The
  buff is the reference's: 150 Spirit for 15 sec.
- Draconic Infused Emblem (22268) rolls 10% a harmful cast under Forever's rules, from public
  logs. Its tooltip reads "Chance on harmful spellcast to increase your spell damage and healing
  by up to 35 for 10 sec" and states no chance, and the client's row of the trigger (1318931)
  holds `ProcChance` 100 with the "always" source, which the reference rolls on every cast: the
  buff (1318930) never dropped, and a player reported it as up all fight (MythicSim's Discord,
  7 December 2026). In the 198 newest dungeon reports listed on forever.warcraftlogs.com that day
  (client 1.60.1.71309; 108 wearers in 80 reports) the buff ran out 10 sec after its last proc
  3,304 times, 3,386 of 6,127 procs landed with it down, and the 24 casters with the most procs
  rolled 2,982 in 24,958 harmful casts, 0.119 (0.105 for the two who cast almost no area
  spells, which roll for each target they hit). No internal cooldown shows: 792 of 4,775 gaps
  between procs are under 1 sec. The reference's rules keep the row's every cast
  (`forever_effect_items::live_stat_proc_chance`, `tests/forever_draconic_emblem_20261207.rs`).
- Diamond Flask (20130) needs no rule of its own: the reference's model is Forever's use (a 5 sec
  channel, CHUG! CHUG! CHUG! CHUG! 363881, whose last tick grants Diamond Flask 1318070, 20
  Strength for 1 min, as SpellEffect 1351360 states), which the engine never presses, since the
  channel costs more in a fight than the Strength returns. A rotation casts it before the pull.
  The Arms preset did not until 28 November 2026 (app #1177), so an Arms Warrior got nothing
  from the flask while Fury, Protection and Fury-Protection gained 0.6% to 0.8%.
- Items that refused players' Quick Sims on 12 November 2026
  (`tests/forever_client_items_20261113.rs`), from Wowhead's Forever tooltips and the client rows
  wago.tools serves (`product=wowf`, client 1.60.1.70888) on 13 November 2026. None of their spell
  rows is encrypted, so `src/data/forever_client_spells.rs` restates every field from the client:
  - Pyromancer's Baton (286650), one-hand mace, item level 40, 46 to 86, speed 2.40: "Chance on
    hit: Burns the target for 30 Fire damage every 3 sec for 9 sec." ItemEffect 238191 is a chance
    on hit (trigger type 2) of Ablaze (1320925) with no rate and no cooldown. The spell is a
    Periodic Damage aura of 30 every 3000 ms (SpellEffect 1355874), Fire, 9 sec, ticks that may
    crit (SpellMisc 866630), magic defense (SpellCategories 189172), with no coefficient: the
    shape of Flaming Incinerator's Incinerator. It rolls the assumed chance on hit rate (1.8% per
    second of weapon speed, 4.32% a swing at 2.40, `docs/forever-chance-on-hit.md`) on the
    weapon's own landed hits and puts three ticks on the unit hit, rolling the magic hit as it
    goes on.
  - Sword of Dismemberment (287005), two-hand sword, item level 42, 110 to 166, speed 3.70:
    "Chance on hit: Dismember the target, inflicting 335 to 1005 Physical damage." ItemEffect
    238815 is a chance on hit of Dismember (1324687) with no rate and no cooldown, a School Damage
    of 670 with a variance of 1 (SpellEffect 1361623), Physical, melee defense (SpellCategories
    189951), no coefficient. It rolls the assumed rate (6.66% a swing at 3.70) and the hit rolls
    the melee table, may crit and takes armor, as Toofbreaker's does.
  - Farraki Kris (274647), main hand dagger, item level 47, 23 to 44, speed 1.60, 54 spell damage
    and healing, 2 spell penetration: "Equip: Chance on harmful spell cast to afflict the target
    with a draining ritual, leeching 19 health every 2 sec for 6 sec. (100ms cooldown)". ItemEffect
    233957 is an equip of Blood Sacrifice (1294644): SpellAuraOptions 246039 has ProcChance 100
    beside the tooltip's "Chance", ProcTypeMask 65536 (harmful spells) and a 100 ms proc recovery,
    casting 1294645, a Periodic Leech of 19 every 2 sec for 6 sec, Shadow (SpellEffect 1316124,
    SpellMisc 842035 DurationIndex 32, SpellCategories 183947 magic defense, SpellLevels 152202).
    The first Quick Sims it refused were an Arcane Mage's, a Shadow Priest's and another Arcane
    Mage's (13 November 2026). Reading the client rows literally, under the owner's decision of 13
    November 2026: ProcChance 100 is the rate, so the aura fires on every harmful spell the wearer casts,
    and the 100 ms proc recovery, which only matters for a proc that fires every time, is the
    cooldown the tooltip states. Earlier sessions read the tooltip's "Chance" beside a chance of 100
    as no stated rate and refused a character with a mana bar; that is replaced by this reading,
    which also applies Krol'dok Battlegear's four and five piece bonuses, Zealot Plate and the
    girdle above. The mask is 65536, harmful spells dealt, which Searing
    Dagger's Sear shares, but Searing Dagger's hotfix limits it to spells with a damaging
    component and the kris has no such note, so every harmful cast counts. A character with no
    mana bar casts none and wears the kris as a plain dagger. Blood Sacrifice registers as an
    equip damage proc (`forever_effect_items::EQUIP_DAMAGE_PROC_ITEMS`), its two rows restated in
    `src/data/forever_client_spells.rs`. The leech is a damage over time on the target: the cast
    rolls the magic hit (it can miss and resist), and each of the three ticks deals 19 under the
    wearer's damage multipliers, on the plain tick path, with no spell power coefficient (the row
    has none; SpellEffect 1316124 EffectBonusCoefficient 0) and no tick crit (the row lacks the
    periodic crit attribute). The row has no SpellAuraOptions, so CumulativeAura is 0 and the aura
    does not stack: a later cast refreshes the one aura on that target to a full six seconds.
    Each target carries its own. The health the wearer gets back is not modelled, as Maw of
    Min'loth's and Skullflame Shield's are not (`tests/forever_client_items_20261113c.rs`).
  The reference's rules still refuse all three as unknown.
- Three more items that refused players' Quick Sims on 12 November 2026
  (`tests/forever_client_items_20261113b.rs`), from the same sources on 13 November 2026:
  - Lightcrest Hammer (276419), one-hand mace, item level 60, 66 to 123, speed 2.40: "Chance on
    hit: Smites a target for 105 Holy damage. Deals 2 times as much damage to Undead." ItemEffect
    234878 is a chance on hit of Smite (1299631) with no rate and no cooldown, restated in
    `src/data/forever_client_spells.rs`: a School Damage of 105 (SpellEffect 1323965), Holy, magic
    defense (SpellMisc 846916, SpellCategories 185137), spell level 30 (SpellLevels 152461), no
    coefficient, and a Dummy of 2 (SpellEffect 1323966), the doubling against Undead. It rolls the
    assumed chance on hit rate (4.32% a swing at 2.40) and the hit rolls the magic hit and crit.
    Against Undead the hit's damage multiplier is 2 when every target is Undead, as Serpentbane
    Crown's use is against Beasts (`forever_effect_items::CREATURE_TYPE_DAMAGE_ITEMS`).
  - Spiderchitin Wrap (280016), leather chest, item level 63: 176 Armor, +18 Strength, +24
    Stamina, "Equip: Increases Feral Combat +1." ItemEffect 238248 is an equip of Increased Feral
    Combat (1320726), a skill aura (30) of 1 on skill line 3014 (SpellEffect 1355535). SkillLine
    3014 is "Feral Combat" in the Weapon Skills category, and SkillRaceClassInfo 2554 gives it to
    Druids alone (granted by the Feral Combat spell 1306742, a weapon proficiency). It is read as
    the skill a Druid's forms attack with: a Druid's main hand attacks take the Feral Combat skill
    above base, where the reference keeps none for a Druid (`Unit::feral_combat_skill`,
    `forever_effect_items::FERAL_COMBAT_SKILL_ITEMS`). With no such item the skill is 0 and the
    attack table is the one before. Anyone else has no Feral Combat line and wears the wrap as a
    plain chest. Oilskin Leggings (9414) carries the same equip spell in the reference database,
    which registers no effect for it; it is left as it was.
  - Fingerbreaker Stamp (276743), trinket, item level 53: "Equip: Increased Defense +6." (6
    Defense rating) and "Equip: Increases Strength by 38 while affected by a Bleed." ItemEffect
    237304 is an equip of Fingerbreaker Stamp (1314784), a periodic dummy aura (226) of 38 every
    1000 ms (SpellEffect 1346731) that the server reads. The wearer is never bleeding in a fight
    here: a target only swings (a target with an AI is refused), and nothing the wearer's side
    casts bleeds the wearer. So the Strength never applies and the stamp is worn with its Defense
    alone, exactly, as a struck effect is on a character no target attacks.
  The reference's rules still refuse all three as unknown.
- Sul'thraze the Lasher (9372), two-hand sword, item level 55, 108 to 163, speed 2.60
  (`tests/forever_client_items_20261114.rs`): "Chance on hit: Lash the enemy with the rage of
  Sul'thraze, reducing their attack power by 180 for 15 sec and dealing 95 to 223 Shadow damage.
  After 5 sec, the target suffers an additional 159 Shadow damage. This additional Shadow damage
  deals 2 times as much damage to Trolls." (Wowhead's Forever tooltip.) The reference's chance on
  hit list leaves it out ("deals damage and debuffs the target", docs/forever-chance-on-hit.md),
  so a sim wearing it had no effect. The client rows wago.tools serves (`product=wowf`, read on
  13 November 2026) are the store's own: ItemEffect 98585 is a chance on hit (trigger type 2) of
  Rage of Sul'thraze (1294430) with no rate, no cooldown and no SpellAuraOptions row. Its
  SpellEffect 1315781 is a School Damage of 159 with Variance 0.8 (95 to 223), Shadow, magic
  defense, no coefficient; 1315782 and 1315783 are -180 melee and ranged attack power on the
  target for 15 sec; 1315784 triggers Shadow Lash (1294431) on the target; 1315810 is a Dummy of
  2, the doubling against Trolls. Shadow Lash's SpellEffect 1315785 is a periodic damage aura of
  159 every 5000 ms for 5 sec, one tick 5 sec after the hit; it always hits (Attributes_3
  0x40000) and its tick can crit (Attributes_8 0x200). It is registered beside Lightcrest Hammer
  (`forever_effect_items::CHANCE_ON_HIT_ITEMS`) at the assumed rate (4.68% a swing at 2.60). The
  hit rolls the magic hit and crit; where it lands, Shadow Lash goes on the unit hit as the hit's
  dot (`TRIGGERED_DOT_ITEMS`) and its tick rolls the magic crit alone (the runtime's
  `tick_magic_crit`). A second lash within 5 sec refreshes it, as a reapplied aura of the same
  caster does, so the first one's tick is lost. Neither missile's flight is modelled beyond the
  hit's own. A Troll is a Humanoid, no creature type a request names, so the doubling never
  applies. The attack power reduction is not modelled: it changes only the target's swings, which
  only a character the target attacks takes, and the runtime's damage proc carries no debuff for
  the target. A tank wearing the sword takes the target's swings at full attack power. Under the
  reference's rules the sword is still worn with no effect.
- Energetic Rod (18321), main hand mace, item level 59, 41 to 78, speed 2.30, +5 Intellect, 68
  spell damage and healing (`tests/forever_energetic_rod_20261114.rs`): "Equip: Chance on
  landing a damaging spell to restore 48 mana to you." The reference's chance on hit list leaves
  it out ("restores mana or rage", docs/forever-chance-on-hit.md), so a sim wearing it counted its
  stats alone. The client rows wago.tools serves (`product=wowf`, build 1.60.1.70938, read on 14
  November 2026): ItemEffect equips Demonic Energy (1302190), SpellAuraOptions 246697:
  ProcChance 100, ProcCategoryRecovery 0, no SpellProcsPerMinute, ProcTypeMask 65536 (harmful
  spells dealt). It casts 1302191, an Energize of 48 on mana (SpellEffect 1327685). Under the
  owner's decision of 13 November 2026 the row is read literally: the chance is 100% and there is
  no internal cooldown, so every landed damaging spell restores 48 mana a spell batch window later
  (`forever_mana_procs`). The mask alone decodes to the cast as the trigger, as Farraki Kris's
  "Chance on harmful spell cast" does, but the rod's tooltip names the landing of a damaging spell,
  so the listener hears landed hits (a miss or full resist restores nothing) of spells with a
  damaging component, the filter Searing Dagger's hotfix uses. Consecration restores nothing:
  Forever's Consecration is an area trigger whose ticks are separate damage spells (1280345 to
  1280349) carrying Attributes_3 0x2000000 (treat as periodic), which makes them periodic damage
  the mask does not name, and its cast lands on no unit; the listener leaves out every spell the
  runtime runs as an area damage over time. A judgement is a ranged attack under Forever's rules
  (Judgement of Command a melee one since the hotfixes of 13 November 2026) and is not a spell of
  the mask either. A wearer with no mana bar wears the rod as a plain mace,
  and under the reference's rules it is still worn with its stats alone.
- Bolt's Charged Eyeball (280032), trinket, item level 63 (`tests/forever_client_items_20261116.rs`):
  "Equip: Dealing damage has a chance to deal 60 Nature damage to you or your current target.
  Deals 3 times as much damage to Dinosaurs. (Proc chance: 15%, 3s cooldown)". The client rows
  wago.tools serves (`product=wowf`, build 1.60.1.70938, read on 16 November 2026): ItemEffect
  236825 equips Grounded Electroshocks (1311505), SpellAuraOptions 248082: ProcChance 15,
  ProcCategoryRecovery 3000, ProcTypeMask 332116 (melee swings and abilities, ranged attacks and
  abilities, harmful abilities and spells, and harmful periodic damage dealt). Its SpellEffect
  1341855 is a dummy aura triggering Grounded Electroshock (1315996), a School Damage of 60,
  Nature, magic defense, no variance and no coefficient, on implicit target 25 (the unit the proc
  names); 1351835 is a dummy of 3, the tripling against Dinosaurs. It registers as an equip damage
  proc (`forever_effect_items::EQUIP_DAMAGE_PROC_ITEMS`) whose listener hears the hits and, since
  the mask names periodic damage, the ticks of the wearer's spells as well (`ticks` on the
  `spell_data_damage_proc` effect). Each landed hit or tick rolls 15% while the 3 sec recovery is
  off, and the shock rolls the magic hit and crit on the unit the damage landed on. No row holds
  a hit on the wearer or a chance of one, so "to you or your current target" is read as the row
  states it and the wearer is never hit. No creature type is a Dinosaur, so the tripling applies
  only against a target of the Dinosaur creature family (since 17 December 2026, below). Under the reference's rules the trinket is still refused as unknown.
- Four items that refused players' sims on 13 November 2026 ("no item with id N") and two more
  rows a run of `tools/rust_client_items.py build` over every candidate found
  (`tests/forever_client_items_20261114b.rs`), from Wowhead's Forever tooltips and the client
  rows wago.tools serves (`product=wowf`, build 1.60.1.70938) on 14 November 2026:
  - Lucky Shovelnose Tuft (280060), trinket, item level 60: +11 Strength, +11 Spirit and "Use:
    Increases your chance to Dodge by 5% for 15 sec. (5 Min Cooldown)". ItemEffect 237439 is a use
    of Lucky Shovelnose Snout (1315844) on the item's own cooldowns, 300000 ms and 15000 ms on
    category 2554. SpellEffect 1348362 is a dodge percent aura (49) of 5 on the wearer and
    SpellMisc 862027 lasts 15 sec (DurationIndex 8). The row carries the use as an item effect of
    60 Dodge rating (12 a percent, as the reference rows hold dodge), which the shared stat
    on-use constructor registers (`forever_effect_items::ON_USE_STAT_ITEMS`). A dodge buff is a
    survival cooldown, so a rotation that does not call for the item never presses it, as with a
    reference survival trinket: a character wears the tuft for its Strength and Spirit.
  - Flamebreak Talisman (280071), trinket, item level 61: +17 Fire Resistance and "Use: Increase
    your agility by 33 for 30 sec. If there is an elemental nearby, gain an additional 33. (5 Min
    Cooldown)". ItemEffect 236650 is a use of Flamebreak Talisman (1315878) on 300000 ms and
    30000 ms of category 1141, the stat trinkets' shared category (SpellCooldowns 101402 and
    SpellCategories 188378 state the same). SpellEffect 1348442 is an Agility aura (29, stat 1)
    of 33 on the wearer and SpellMisc 862061 lasts 30 sec (DurationIndex 9). SpellEffect 1348471
    is the same aura of 33 a second time, with the same target and no condition: the spell has no
    SpellAuraRestrictions or SpellTargetRestrictions row, and the aura's description adds the two
    (`$w1+$w2`), so the server decides when "an elemental nearby" holds. No row says whether that
    is the target, any enemy or a friendly elemental, or how near. The use therefore granted the
    first 33 alone; since 17 December 2026 it grants the second 33 too when every target is an
    Elemental (below).
  - Tunnelweb Pincer (280085), one-hand dagger, item level 57: 42 to 78, speed 1.60, +7 Agility,
    +8 Stamina and "Equip: Improves your chance to get a critical strike by 0.4%." At 14 rating a
    percent that is 5.6 crit rating, no whole number, which the tool reads for this item alone
    (`FRACTIONAL_RATING_LINES`). The client's own rating is a whole number the tooltip rounds (5
    and 6 both show as 0.4%) and the item's ItemSparse row is encrypted, so the row takes the
    stated 0.4% exactly.
  - Egan's Blaster (13289), a Classic quest item worn in the ranged slot (Item class 12,
    InventoryType 26), item level 1, Unique: "Use: Use to free Spectral and Ghostly Citizens."
    (spell 17368, ItemEffect 99465, a periodic trigger on a quest target). Nothing a fight reads:
    the tool takes it as a worn quest item (`WORN_QUEST_ITEMS`) and writes a ranged row with no
    ranged weapon type, damage or speed, with the use left out (`NO_FIGHT_EFFECT`). Wearing it is
    wearing nothing in the ranged slot, roll for roll. A Hunter is the one character whose fight
    needs a ranged weapon there: a Hunter holding it is refused by name ("item 13289 (Egan's
    Blaster) in the ranged slot is no ranged weapon"), rather than casting shots from an item
    that cannot fire.
  - Matriarch's Prowlers (286616), leather feet, item level 52: 94 Armor, +11 Agility and "Equip:
    Increases Feral Combat +1." ItemEffect 238174 is an equip of Increased Feral Combat (1320726),
    the spell Spiderchitin Wrap carries, so it is registered beside the wrap
    (`forever_effect_items::FERAL_COMBAT_SKILL_ITEMS`).
  - Berdun's Trusty Rifle (290333), gun, item level 48: 47 to 87, speed 3.00, +6 Strength, a
    plain row. Its Item and ItemSparse rows are new in build 1.60.1.70938.
  The reference's rules still refuse all six as unknown.
- Rage of the Storm (280604), the Enhancement Shaman's two-hand mace, after the hotfix of the 10
  November 2026 weekly reset (`tests/forever_rage_of_the_storm_20261111.rs`). Hotfix push 113886
  (client 1.60.1.70888, wago.tools hotfixes, 10 November 2026) rewrites its ItemSparse row:
  ItemDelay 3600 (was 3200) and stats Strength at 6956 and Stamina at 6521 of 10000 (was
  Intellect at 5217 and Stamina at 6521). At the row's 23 points that is +16 Strength and +15
  Stamina (was +12 Intellect and +15 Stamina), and at the unchanged item level 40
  (ItemDamageTwoHand 35.7078 damage per second for a rare, damage variance 0.4) the slower swing
  deals 102 to 154 (was 91 to 137 at 3.20, which the same sum gives).
  `data/forever-live-items.jsonl` holds the row, written as `tools/rust_live_items.py` writes one
  (the reference row with only those fields changed) but from the hotfix row: Wowhead's Forever
  tooltip still showed the row from before the hotfix on 11 November 2026. The reference's rules
  keep the pinned row.
  - Its equip effect is unchanged by the hotfix and was not modelled before: "Equip: Increases
    the damage dealt by your Stormstrike ability by 10%." Its equip spell Rage of Earth (1309422,
    ItemEffect 236558) is not in the pinned store; the live row is one percent damage modifier
    of 10 (SpellEffect 1338404, aura 108, misc 0) on class mask words 0, 16, 5120, 0, and
    Stormstrike (17364) is the one row of the pinned store with any of those bits. So a Shaman's
    two Stormstrike hits take 0.10 in the additive damage modifier, where Totem of Rage's
    percentage of the same aura goes (`classes::shaman::prepare::items::rage_of_the_storm`).
  - The modifier is a fixed one. A request whose item swap takes the mace off or puts it on
    prepares without the effect, as every request did before, since the runtime does not follow
    a swap that changes a spell's damage modifier. A character of another class holds the mace
    as a plain weapon.
- Item rows of Blizzard's hotfixes of 17 November 2026 and three refused items
  (`tests/forever_items_hotfix_20261117.rs`), from Wowhead's Forever tooltips of 18 November 2026
  beside the client rows of build 1.60.1.70959 (the ItemSparse rows of these items are encrypted,
  so the tooltip is the source of each stat):
  - "Soulforge Armor (upgraded Dungeon Set for tanks) now has Spell Power (was Strength)": the
    eight tank pieces of the reissued set (226985 to 226992, ItemSet 1673) lose their Strength,
    hold as much Intellect as they held Strength, and state spell damage and healing (6, 12, 9,
    16, 13, 12, 8 and 14, wrist to chest). Their live rows existed, so they were written anew
    with `tools/rust_live_items.py refresh`, which reads the reference row and today's tooltip
    for the items it is given. The Classic pieces (22086 to 22093), which the Paladin references
    wear, already read as their tooltips do, Strength and spell power both.
  - "Corrected Whiteout Staff and Crackling Staff so that they have the same stats": 25 Stamina,
    25 Intellect and 74 spell damage and healing each (19101 had 16 Intellect; 19102 had no
    Stamina and 99 spell damage and healing).
  - "Escape Plan now has correct range and damage values": the gun (287026) is 54 to 102, where
    its row had 78 to 78. Its use is Disarm (13534, combat range, 15 minutes), which no rotation
    presses.
  - "Shadow Priests can now hold a Night Watchman's Torch": the torch (280612) is an item of the
    client's miscellaneous class with no equipment slot, so it has no row.
  - Filcher's Cowl (219343) is a cloak of plain stats; its stealth level is a line no fight
    reads.
  - Totem of Sustaining (23200): "Equip: Increases the maximum number of charges on your Water
    Shield by 1." Its equip spell (28856) is a flat modifier of 1 on the charges of Water
    Shield's class mask (SpellEffect 705031: aura 107, misc 4), so the cast puts up four globes
    (`classes::shaman::prepare::shields::water_shield_globes`). A request whose item swap moves
    the totem keeps three.
  - Weed Whacker (274270) is a chance on hit weapon with no stated rate, as Deadhead Blade is,
    with a Grass Killer row of its own (1293568): 126 Nature with a variance of 0.42, the
    tooltip's 100 to 152 (`forever_effect_items.rs`).
- Gear refused on 18 and 19 November 2026 (`tests/forever_refusals_20261119.rs`):
  - Naturopathy Footpads (287038) and nine more items whose Wowhead Forever tooltips appeared
    after the cache's answer of 12 November (Gravetoll Gavel 276069, Soulwoven Drape 276072,
    Scales of the Devourer 282027, Ancient Giant's Gaze 284270, Silithid Queen's Husk 286590,
    Cannibal's Cleaver 286641, Reforged Atal'ai Spear 286645, Tattered Explorer's Cuffs 287039,
    Pylon Poker 287046) are rows of plain stats written by `tools/rust_client_items.py add`. A
    tooltip answer of "not found" is not final: every candidate from id 240993 up that had one
    was asked again on 19 November. The footpads' 18 health per 5 sec has no stat here.
  - Dreadmist Raiment (5): "Your spellcasts have a 5% chance to heal you for 270 to 330."
    ItemSetSpell 7909 gives ItemSet 183 the spell 450585 at five pieces. Its SpellAuraOptions
    row (236875) states ProcChance 5 on ProcTypeMask 0x14000, the casts of magic spells, harmful
    and helpful, and it casts Dark Reward (450583), whose one SpellEffect row (1150582) is a heal
    of 300 with variance 0.2 and no coefficient (client 1.60.1.70959). The reference registers
    the listener and nothing to run, so its gate refuses five pieces. Forever's rules register
    Dark Reward as a spell the proc casts on the wearer at once, described by a
    `spell_data_heal_proc` that hears completed casts (`export_items::dark_reward_effects`). A
    proc's cast, the heal's own included, rolls nothing. The heal counts as healing on the
    wearer and changes no damage. Deathmist Raiment (ItemSet 1681) lists the same spell at four
    pieces in the client; that set registers no bonus here, as before.
- Raid gear refused on 10 and 11 December 2026 (`tests/forever_refusals_20261211.rs`): fourteen
  rows written by `tools/rust_client_items.py add` from the items' Wowhead Forever tooltips of 11
  December, checked against the Item rows of client 1.60.1.71346 (Deceit 228162, Key to the
  Kingdom 228166, Dreampiercer 278202, Moonwoven Leggings 278203, Wyr'raendor 278217,
  Featherstorm Longbow 278219, Robe of Withered Boughs 278236, Vaelorian's Clutches 278264,
  Boots of Hidden Tracks 278503, Matron's Call 278551, Hexcalibur 278661, Stillwater Striders
  278930, The Hanging Thread 278939, Abysswalker Greathammer 280206).
  - Stated numbers apply: stats, spell damage and healing, Key to the Kingdom's 5 spell
    penetration, the attack power against Demons, Elementals and Undead (creature type bonus
    rows), and Vaelorian's Clutches' "Improves your chance to hit with Off Hand attacks by 2.0%"
    (Increased Off Hand Hit 02, 1306681: a hit chance aura of 2, SpellEffect 1334173), a hit bonus
    on the off hand's white and special attacks held by the item's aura
    (`forever_effect_items::OFF_HAND_HIT_ITEMS`), in the shape of Dual Wield Specialization's.
  - Stillwater Striders' 1% crit "doubled while in or on Water" and Moonwoven Leggings' 22
    healing and 7 damage "doubled at Night" are worn at their base amounts: a fight here states
    no water and no time of day.
  - Wyr'raendor, the Rotcleaver's chance on hit (Rotcleaver 1306622) procs at 1.8 a minute of
    its speed (3.7 s since the item pass of 14 December 2026; the count was taken at 3.4 s, so
    it is worth a recount at the new speed), the rate public logs measured on Enhancement Shamans (13 December 2026:
    1,067 procs in 10,462 landed physical hits, 1.86 on isolated white swings;
    `shared_items::MEASURED_CHANCE_ON_HIT_PPM`): a Nature hit of 105 to 147 on the magic table on
    the target and its nearest ally, tripled when every target is Undead.
  - Hexcalibur's chance on hit (Hexcalibur 1308843, since 21 December 2026,
    `tests/forever_hexcalibur_20261221.rs`): a buff on the wearer of 50 damage to the magic
    schools and 50 healing for 10 sec, refreshed by a proc while it is up, at the 1.95 a minute of
    its 3.4 s speed its public raid logs show (`shared_items::MEASURED_CHANCE_ON_HIT_PPM`: 1,702
    procs on nine Retribution Paladins in 171 fights). It rolls on white swings, Windfury Totem
    attacks, the melee strikes, Seal of Command, Judgement of Command and each Seal of
    Righteousness or Seal of Fury hit, as every weapon proc does (`seal_damage_flags`). Spells do
    not roll it (Consecration,
    Exorcism, Holy Wrath, Holy Shock, Hammer of Wrath, Judgement of Righteousness).
  - Featherstorm Longbow's chance on hit (Storm Shot 1306765, since 22 December 2026,
    `tests/forever_featherstorm_longbow_20261222.rs`): a Nature hit of 90 to 134 on the magic
    table (SpellEffect 1334310 of client 1.60.1.71542: 112 with variance 0.39 and no spell power
    or attack power share; 105 up to 1.60.1.71427), at the 1.95 a minute of its 2.9 s speed its
    public raid logs show (`shared_items::MEASURED_CHANCE_ON_HIT_PPM`: 2,217 procs on 23,705
    rolled hits of 18 hunters in 21 foreverlogs.gg reports, 9.35% of them, 1.84 to 2.04 a
    minute). It rolls alike on each landed Auto Shot, Arcane Shot, Aimed Shot, Sniper Shot and
    Multi-Shot target and on Serpent Sting, as every ranged weapon proc does here; Volley, traps
    and melee do not roll it. An Auto Shot under Rapid Fire or Quick Shots rolls it as often as
    one without, so the chance is a hit's and does not fall with attack speed.
    - In the 16 reports up to 21 December none of 1,810 Storm Shots missed and 3.4% crit. In the
      five reports since (4183, 4205, 4206, 4209, 4211) 21 of the 244 on raid bosses missed, none
      of 153 on other targets did, and 16.4% crit: the magic table, which is what the engine rolls.
    - A Beast Mastery hunter's Storm Shots land for the tooltip's range (93 to 135, report 3966).
      Marksmanship hunters' land for 1.14 to 1.3 times it; which of the wearer's and the raid's
      modifiers that is was not separated, and the engine applies the ones it applies to any
      Nature hit.
  - Not modelled: the chance on hit of Abysswalker Greathammer (Light in the Dark 1307940), whose
    tooltip states no chance and whose spell has no SpellAuraOptions row, and
    Matron's Call's Onyxia Whelpling, whose damage no row states. The items are worn without them.
    Lines that change nothing in a fight are left out as well: a lock, a decoy, a knockback ward,
    a dispel on the target, root and snare resistance and stealth level.
- The Barrow Deeps' last drops, listed since 16 December 2026 (`tests/forever_client_items_20261216.rs`):
  twenty rows written by `tools/rust_client_items.py add` from the Wowhead Forever tooltips of that
  day and the Item rows of client 1.60.1.71427 (269027, 278665, 278670, 278671, 278937, 278941,
  278943, 278945, 278957, 278964, 278966, 278969, 278971, 278975, 278978, 278980, 278981, 279498,
  279499, 279503). Stated numbers apply, attack power and spell damage against a creature type
  included. Not modelled: the chances on hit of Riftbite (1309191) and Buriza-Do Kyanon (1309005),
  which no row gives a rate, and Idol of Primal Attraction's longer Rake (1309062), a dummy aura.
  - Buriza-Do Kyanon's Buriza-Do Spike (1309005: 54 Frost with variance 0.23, the tooltip's 48 to
    60, on up to 3 chained targets, magic defense) stays out until more than one wearer is logged.
    Of the 560 public raid reports listed on foreverlogs.gg on 22 December 2026 one has it (4204,
    Hyjal Summit, one Marksmanship hunter, 75 fights): 540 procs on 3,319 rolled hits (landed
    Auto, Arcane, Aimed, Sniper and Multi-Shot hits and Serpent Sting casts), 16.3% of them, 3.15
    a minute of its 3.1 s speed (2.94 to 3.36 over fights), 14.9% in the 18 fights on one target.
    A proc is one Spike on a lone target and three where another enemy is near (197 and 267 of
    512 groups of Spikes), 48 of the 1,205 Spikes missed and 23% of the landed ones crit.
- The 30 faction pairs of Premier wrist and waist armor have item level 68 in the December 16
  Forever planner and level 60 tooltips (client 1.60.1.71427). The updated live rows keep the
  original class restrictions. The corresponding Alliance and Horde items give identical stats.
  See `tests/forever_live_items_20261216.rs` for the Luminous pieces.
- Premier sets with the two-piece spell 14467 give 20 Stamina to damage and tank specs too.
  For unregistered sets, damage and tank specs use the client set rows described above.
  Healers continue to use their own bonus reader. The December 16
  Forever planner gives 15 crit rating (critstrkpct 15/14) for 26 Premier chest and leg pieces
  whose level 70 tooltips show 1.1%. `PREMIER_CRIT_15` lists the IDs in
  `tools/rust_live_items.py`. See `tests/forever_live_items_20261216.rs`.
- The other 224 Premier pieces buffed on 16 December 2026 (weapons, shields and the rest of the
  armor sets, item level 65 to 68 or 70) and the four Watcher's Signets (275981 to 275984, item
  level 65 to 70) have live rows written by `tools/rust_live_items.py refresh` from their level 60
  Forever tooltips. The eight Premier Emboldened Seals moved to item level 68 too; they are upgrade
  tokens, not gear. Same test file.
- Fourteen more level 60 items appeared in the WoW Forever planner on 16 December 2026.
  The Forever tooltips and the Item rows of client 1.60.1.71427 supplied the data for
  `tools/rust_client_items.py add` (278556, 278678, 278913, 278916, 278925, 278940, 278946,
  278967, 278968, 278976, 278977, 278979, 278988, 280212). Against demons, Drazhuul adds
  75 attack power and Skullforged Pauldrons add 33. Footpads of Final Judgment add 30 spell
  damage against humanoids. The client item tests above check the conditional spell bonus.
- The other level 60 raid pieces the live client lists on 16 December 2026, in the same test file:
  266151, 266153, 278238, 278278, 278452, 278460, 278476, 278487, 278501, 278545, 280207, 280209 and
  280213.
  - [Amalgamation Splitter](https://nether.wowhead.com/forever/tooltip/item/280207?lvl=60)
    is an item level 70 one-hand axe with 72 to 134 damage, 2.0 speed, 14 Agility and 9 Stamina.
    In client 1.60.1.71542, ItemEffect 236419 casts Split (1308463). Its Shadow damage ticks
    five times at one second intervals for 14 each, tripled when applied from the front.
    [EV-0299](https://github.com/wowsims/forever/blob/master/docs/evidence/EV-0299-proc-rate-of-amalgamation-splitter.md)
    counts 6,885 procs on 92,478 eligible hits, or 2.234 per minute at the axe's speed.
    The measured 2.25 rate gives 7.5% per landed hit of that hand. Seal of Righteousness and
    Seal of Fury hits roll Split too. Of 567 swings with a seal hit, 74 triggered Split.
    Split uses the same seal hit rule as other weapon procs.
  - Thornrot Treads (278238) take 1% off the mana cost of every magic spell (Efficiency - Mana 01,
    1306650: a power cost aura of -1 over school mask 126).
  - Bark of the Scale (278476) and Shard of the Scale (17064) are Scale of the Gods, the renamed Shard
    of the Gods (ItemSet 241). Forever's two-piece is +10 All Resistances and 53 spell damage
    against Dragonkin; the reference's is +15.
  - Dawnbloom Bracers' (278545) healing and damage, "doubled during the Day", are worn at their base amounts.
  - Not modelled: Blackthorne Boots' (278501) crit below 25% health, Warplate of Burden's (278452)
    Strength with full bags, Taldramir's (266153) wisp, and the idol's (278460) and libram's
    (278278) dummy auras.
- Raid gear refused on 11 and 12 December 2026 (`tests/forever_refusals_20261212.rs`): ten rows
  written by `tools/rust_client_items.py add` from the items' Wowhead Forever tooltips of 12
  December, checked against the Item rows of client 1.60.1.71346 (Bulwark of Lost Seasons 278216,
  Rumination 278218, Wand of Forgotten Wails 278226, Soulrip Staff 278229, Mask of Festering
  Madness 278237, Greathelm of the Colossus 278258, Prism of Duality 278304, Gharalis' Nightmare
  278504, Sorrow's Reflection 278667, Totem of Elders 278963).
  - Stated numbers apply: stats, hit, crit, Defense, bonus armor, spell damage and healing, and
    Gharalis' Nightmare's 42 attack power and 23 spell damage against Undead (creature type bonus
    rows).
  - Soulrip Staff's "Chance on harmful spell cast to deal 82 to 114 Shadow damage to the target
    and drain 98 Mana. Deals 3 times as much damage to Undead. (1s cooldown)" is read as Farraki
    Kris's is: its equip spell (1307315) is a Proc Trigger Spell aura with SpellAuraOptions 247143,
    ProcChance 100, ProcTypeMask 65536 (harmful spells) and a 1000 ms proc recovery, casting
    Soulrip (1307288): School Damage of 98, variance 0.33, Shadow, on the magic table, with no
    spell power coefficient, and a missile speed of 35. It registers as an equip damage proc
    (`forever_effect_items::EQUIP_DAMAGE_PROC_ITEMS`), both rows restated in
    `src/data/forever_client_spells.rs`. Its dummy of 3 triples the hit when every target is Undead
    (`CREATURE_TYPE_DAMAGE_ITEMS`, now read for equip damage procs too). Its Power Drain of 98
    takes nothing: a target here has no mana bar.
  - Not modelled, each a dummy aura (4) the server acts on, whose link to what it does no row
    states, in the shape of Claymore of Two Moons': Rumination's "Misses with Rumination have a
    50% chance to strike again" (1306682, ProcChance 50, 6 sec recovery; the client's two weapon
    strikes 1306683 and 1306684 are named by no row, nor which hand strikes or that a miss wakes
    it), Prism of Duality's Nature or Arcane hit (1308128; hits 1308131 and 1308132, no row states
    which a cast deals), Totem of Elders' Flame Shock extension (1308939, 1000 and 2000 ms; the
    engine has no damage over time a hit lengthens) and Bulwark of Lost Seasons' damage on a block
    (1306676; four hits in three schools, 1306675 and 1306677 to 1306679, no row states the live
    season). The items are worn without them. Lines that change nothing in a fight are left out
    as well: a shorter Disease on the wearer, a charm resistance and a longer melee reach.
- Gear refused on 11 and 12 December 2026 after those (`tests/forever_refusals_20261213.rs`): six
  rows written the same way, checked against the Item rows of client 1.60.1.71346 (Seed of
  Eternity 278208, Yjn'raathma, Sword of the Still Wind 278224, Leggings of Borrowed Flesh 278436,
  Totem of The Undergrove 278440, Secare'alas, Edge of Shattering Skies 278461, Venomclasp
  Gauntlets 278938).
  - Yjn'raathma and Secare'alas are chance on hit weapons with no stated rate (ItemEffect trigger
    type 2, no SpellAuraOptions row), registered at the assumed rate as Lightcrest Hammer is
    (`CHANCE_ON_HIT_ITEMS`): a Frost hit of 84 (1306933, missile speed 30) and Skyshatter
    (1307696), a Nature hit of 61 with variance 0.33, both on the magic table with no
    coefficient, both rows restated from the client. Skyshatter's dummy of 3 triples it when every
    target is Dragonkin; "Winged" is no creature type. Yjn'raathma's "In Snowy areas" Fire has no
    effect in its row, and no fight here is in a snowy area.
  - Not modelled: Totem of The Undergrove's Stormstrike cooldown on Shocks against Undead
    (1307208, a dummy aura of -500 with no spell class mask, in the shape of Totem of Elders'),
    Seed of Eternity's use (1308118, healing received, which changes no damage, threat or mana)
    and Venomclasp Gauntlets' poison removal on a heal (1308911). The items are worn without them.
- Spirit of Eskhandar's two-piece, Humanoid Slaying 30 (1298478, ItemSetSpell 8147: auras 102 and
  131 of 30 on creature type mask 64), is 30 attack power, melee and ranged, when every target is
  a Humanoid, described as a Tier 1 set bonus against a type is (`client_set_effects::VersusBonus`)
  and inert against any other type. The reference's attack table bonus was listed as unrepresented,
  so a request with a Humanoid target and two pieces was refused (two Best Gear runs, 12 December
  2026). The reference's rules keep the attack table bonus.
- Classic stats the live rows kept where the Wowhead Forever tooltip no longer states them
  (`tests/forever_live_items_20261115.rs`, 15 November 2026). `tools/rust_live_items.py` dropped
  a stat the tooltip does not state only for primary stats, resistances, spell penetration, mana
  per 5 sec, defense and bonus armor; it now also drops attack power, ranged and feral attack
  power, spell damage, healing, school damage and the hit, crit, expertise, block, dodge and
  parry ratings when the tooltip states none of them, the row's effects carry none, and every
  "Equip:" line of the tooltip is one the tool reads. A live row keeps such a stat only where it
  differs from the reference row's. Royal Seal of Eldre'Thalas (18473, the Hunter's) loses the
  reference's 48 ranged attack power ("+10 Agility", "+15 Nature Resistance", "Equip: +45 Attack
  Power against Demons."); Burst of Knowledge (11832) its 12 healing and 12 spell damage; Verdant
  Footpads (13954) its 24 Nature damage; Sang'thraze the Deflector (9379) its static 15 parry
  rating (the tooltip's parry is the chance on hit's 2% for 9 sec); Vigilance Charm (18370) its 24
  dodge rating; Shroud of Arcane Mastery (22330) its 10 spell hit rating; Atal'ai Gloves (10787)
  and Drakestone (10796) their 9 and 7 healing and spell damage against every target.
  - An item's equip line "+N Attack Power against <creature type>" is melee and ranged attack
    power, a `mob_type_bonus` with `ranged_attack_power` (which melee attacks read too), as Mark of
    the Champion's: the client's equip spells for the line carry aura 102 and aura 131 together
    (Seal of the Dawn's 23930, 1318938 and 1319047, every such equip spell the client reads), and
    16 bows, guns, crossbows and thrown weapons carry it. Before 15 November 2026 Forever's
    preparation gave it to melee attacks alone, so a ranged Hunter's seal, a crossbow's bonus
    against Humanoids and every such ranged weapon did nothing for shots. Only an on hit proc's
    bonus (Quel'Serrar's Sanctuary) and a Tier 1 set bonus, aura 102 alone, stay melee.
  - A creature type line of these items, and of the Royal Seal's other class versions, is a row
    of `data/forever-live-item-bonuses.jsonl`, which Forever's preparation reads as it reads
    `data/forever-client-item-bonuses.jsonl`: the Hunter's seal 45 attack power, melee and
    ranged, against Demons, the Rogue's 45 against Humanoids (18465), the Warlock's and the Shaman's 18 spell
    damage against Demons (18467, 18471), Verdant Footpads' 21 against Undead, Atal'ai Gloves' 14
    against Humanoids and Drakestone's 11 against Dragonkin. Many other reference items' tooltips
    state a bonus against a creature type their rows never held (Tigerbane's "+9 Attack Power
    against Beasts" beside its "+10 Attack Power"); those are not rows yet.
- Fixes from character sheets, combat logs and the client 1.60.1.70862 rows of 6 to 9 November
  2026 (Forever preparation; the reference keeps its own):
  - Each Skyborne race has its own attribute offset from a Human of the same class, read from
    level 1 naked character sheets of 6 November 2026 (Strength, Agility, Stamina, Intellect,
    Spirit): High Order -3, +4, -1, +4, -3 and Windshaper -4, +3, 0, -1, +3, where the reference
    table gives both -1, +1, -1, +1, 0. A High Order Mage has 4 more Intellect and 3 less Spirit
    than a Human one. A levelling character's attributes are still its sheet's own
    (`src/prepare/character.rs`, `base_stats_tests`).
  - Attack power on gear raises ranged attack power by as much. The equip spells that read "+N
    Attack Power" state auras 99 and 124 at the same value (Attack Power 22, 9332, the equip
    spell of Counterattack Lodestone 18537), where about 555 item rows carry attack power alone,
    so a Hunter lost up to 156 ranged attack power on its reference gear (Devilsaur Gauntlets
    15063 and Leggings 15062, Cape of the Black Baron 13340, Arcanite Reaper 12784, Don Julio's
    Band 19325). An item row with attack power and no ranged attack power now takes the same
    ranged attack power; a row that states its own (the Lodestone's 22) keeps it, and the "of
    Power" suffixes and enchants, which carry their own, are unchanged. Death's Embrace (2585)
    stays melee: its spell 24153 is aura 99 alone. `tools/rust_client_items.py` writes both for
    the line (`tests/forever_gear_attack_power_20261110.rs`).
  - The Undermine Engineering trinkets take the cooldowns of their Wowhead Forever tooltips and
    client rows: Adaptive Combat Assistant (272437) 5 minutes, Weakness Analyzer (272438) and
    Serenity Field (272439) 6 minutes, where the reference rows give 90 seconds; the category
    cooldown they share stays 15 or 20 seconds. `tools/rust_live_items.py` reads the "(N Min
    Cooldown)" of a "Use:" line into the live row, which also gives the Assistant the tooltip's
    1.1% expertise (11 rating, the reference row has 20), and the on use helpers read the live
    row of an item as the equipped item does
    (`tests/forever_engineering_trinket_cooldowns_20261110.rs`).
  - Judgement of Wisdom pays only on landed hits. A level 41 log counted its mana on 164 of 336
    landed melee swings, 59 of 116 direct spells and 44 of 102 ranged shots, the 50% chance,
    against 1 of 52 misses, 3 of 401 dot ticks and none of 33 damage shield hits. The reference
    rolls on every direct hit and lets a melee or ranged miss, dodge or parry pay; now a hit that
    does not land rolls nothing (`landed_only` on the effect,
    `tests/forever_judgement_of_wisdom_landed_20261110.rs`).
  - A damage shield takes none of the target's flat school damage bonus. Levels 1 to 19 logs
    (client 1.60.1.70790) show 9 rank 1 Retribution Aura hits on beasts under the paladin's own
    rank 2 Judgement of the Crusader, all 5 or 6, the flat 5 at a Dwarf's 5% against beasts,
    where the reference adds the judgement's Holy bonus times the shield's 0.06 coefficient.
    The shields of `new_damage_shield` (Retribution Aura and Thorns) carry
    `SpellFlagIgnoreTargetSchoolBonus`, which skips the target's school bonus and keeps the
    wearer's spell power share (`tests/forever_damage_shield_school_bonus_20261110.rs`).

- The Tier 1 class sets of the Forever client (ItemSets 2098 to 2115, bonus spells 1300934 to
  1301722 in client 1.60.1.70425; Wowhead Forever's tooltips of 13 November 2026), which the
  reference does not register apart from the Paladin's three. Four crafted pieces of each are in
  the item data, and each class's items module holds its sets beside its own, with every bonus's
  tooltip line and spell (`tests/forever_tier1_sets_20261113.rs`,
  `src/prepare/client_set_effects/tests.rs`). Under the reference's rules the pieces count for
  nothing, as they do in Go. Hotfix push 114670 (client 1.60.1.71139, Wowhead Forever's tooltips
  of 5 December 2026, before the raid opens on 9 December) rewrote nine bonuses, which the lines
  below follow.
  - The December 16 Forever planner and level 60 tooltips (client 1.60.1.71427) put the
    18 Tier 1 helms at item level 70 and the four cloth chests at 72. The client rows keep
    their set IDs. The planner resolves the rounded 1.1% lines to 15 crit rating on 280450,
    280455, 280898, 280904 and 280912, and 13 dodge rating on 280986. The allowlist in
    `tools/rust_client_items.py` checks the exact item and line before applying either value.
  - The crafted pieces themselves (273884 to 273951, four of each set: legs, hands, shoulders,
    feet) are armor alone at item level 61 in the reference rows. The hotfixes of 20 November 2026
    gave them their stats, and their live rows (`data/forever-live-items.jsonl`, written by
    `tools/rust_live_items.py` from Wowhead Forever's tooltips of 22 November 2026) hold them at
    item level 60: Manaflare Pants (273904), for one, 81 Armor, 16 Stamina, 19 Intellect, 9
    Spirit, 9 Nature Resistance, 20 spell damage and healing and 5 spell penetration. Each piece
    is "Unique-Equipped: Artisan's Tier (1)" (limit category 708), one crafted piece a character
    in game; preparation does not check limit categories, so a request can still wear four
    (`tests/forever_crafted_tier1_20261122.rs`).
  - The (2) bonus is 1% melee and spell hit, 1% attack and casting speed (a Hunter's ranged
    speed included: the attack speed multiplier is the melee and the ranged one) or Defense +7.
    The (4) bonus is 12 Expertise rating, or melee attack power (aura 102) or spell damage (aura
    59) against one creature type, which is applied only when every target is of that type, as
    Ceremonial Mallet's and Courier's Clasp's are, and is inert, not refused, against any other.
    The December 10 Forever tooltips also grant 24 flat attack power or 14 flat spell damage and
    healing on the sets with a creature-type bonus. The Hunter's melee bonus against Beasts
    applies to melee attacks. Its flat attack power also applies to ranged attacks.
  - The (3) and (5) bonuses that name a cooldown, cost or duration are spell mods on the class
    mask the row names: Kidney Shot, every trap (Explosive, Freezing and Immolation Trap, one
    shared cooldown), Intimidating Shout, Challenging Shout (-300 sec), Last Stand (-60 sec),
    Lightning Mastery (-30 sec), Arcane Power (-60 sec), Stormstrike, Shifting Power, Aimed Shot,
    Multi-Shot and Strider Kick, Eviscerate's cost and Insect Swarm's duration (+4 sec). Bloodrage (Arms and Fury 5
    piece, -30 sec) and Barkskin (Guardian 5 piece, -20 sec) carry no class spell mask here, so
    their registrations read the bonus's status aura and shorten their own cooldown. The Hunter's row mask is Aimed Shot's alone and the Rogue's Eviscerate's alone
    (Multi-Shot carries 4096 and Envenom has no class flags); the tooltips name both spells, and
    the Hunter's mod follows the tooltip. A 3 piece bonus that names a spell nothing here
    registers (Counterspell, Banish, Shackle Undead, Earthbind Totem, Challenging Roar, Nature's
    Grasp, Hibernate, the totems' radius) is its status aura alone, as is the Restoration Druid's
    Rebirth range and cost.
  - Six level 65 pieces per set are equippable as of December 10. The five-piece effects include:
    - Warlock, Demonheart Raiment: Life Tap generates 20% more mana at no more health. The health
      spent stays (base + Spirit) times Improved Life Tap's multiplier and the mana is that times
      1.20 (the two multiply). Demonic Energies' demon share is taken from the boosted mana. The
      Life Tap effect carries it as `mana_bonus`.
    - Mage, Manaflare Regalia: besides Arcane Power's cooldown, Combustion lasts until four crits
      (its row's three plus the bonus's charge, in the effect's `max_crits`) and Fingers of
      Frost's chance gains five points on every roll (added to the effect's `proc_chance`). A
      talent not taken leaves its part with nothing to change. Before the hotfix the bonus was
      three Frostfire Bolt chances, now gone.
    - Shadow Priest, Raiments of Conviction: Shadow Word: Death's cooldown falls from 18 to 15 sec.


## December 15, 2026 class tuning

[Blizzard's class changes, posts 1 and 2](https://us.forums.blizzard.com/en/wow/t/2447984)
supersede the November values above under Forever rules. The Go reference retains its frozen data.

### Restoration Shaman

Riptide keeps November's mana costs and takes 8 seconds to recharge. It ticks on
application and five times at 3 second intervals, each tick using 20% healing power.
The application uses the same periodic snapshot and critical roll as a later tick.
It does not restore the old direct heal. The first Chain Heal target with Riptide
gets 50% more healing, with unchanged jumps. Purification removes 100 ms per point
from Healing Wave and Chain Heal, stacking with Improved Healing Wave. Tidal Focus
saves 2% mana per point on healing spells and retains the same hit chance.
Mana Tide Totem restores 25% more at each rank for both the caster and the party.
The existing MP5 model converts the increased amount without intermediate rounding.

### Holy Paladin

The [December 15 announcement](https://us.forums.blizzard.com/en/wow/t/2447984/1)
doubles the four base Holy Shock heals before healing power, keeping their
percentage variance. It leaves damaging Holy Shock unchanged. Oath of Light
costs no mana. Its level 60 bonuses are 600 for Holy Light, 350 for Flash of
Light and 600 for Holy Shock. Below 60 the bonuses follow the existing linear
level scaling. Infusion of Light retains its two ranks, taking half a second or
one second off every Holy Light for 15 seconds. Only the reference and Libram
of Holy Alacrity consume their haste effects on a Holy Light cast.

#### Oath of Light on Onyxia

For level 60 Holy Paladins with Onyxia (10184) as the first target, the
model sends two in five eligible heals to the Oath holder while the aura
is active. This assignment estimate applies to Flash of Light, Holy Light
and Holy Shock. Other encounters keep the party damage estimate of five
in nine. The spell bonuses and Boundless Light rules are unchanged.

In the opening 300 seconds of nine December 16 Warcraft Logs kills, 12
Paladins had at least five noncritical rank 6 Flash of Light heals (19943)
with a spread of at least 280 health before overheal. Splitting each
player's amounts halfway between the extremes put 264 of 685 in the
upper group (38.5%, or 42.1% averaging players within each raid and then
raids). We rounded to 40%. Where an application or refresh identified the
holder, all 217 classifications agreed with the recipient. See the
[Oath events](https://forever.warcraftlogs.com/reports/cMXQAbB6yRFLpGdP?fight=1&type=auras&ability=1328548&view=events)
and [healing events](https://forever.warcraftlogs.com/reports/cMXQAbB6yRFLpGdP?fight=1&type=healing&source=15&view=events).
A missing application leaves the recipient unknown.

Across two further groups of 13 kills each, 35 of 36 supported builds had
at least five noncritical rank 6 Flash heals. Mean absolute error in the
per-player mean gross heal fell from 95.87 to 79.52 health. Repeating
the same comparison after the item and mana updates in `024d2497` gave
96.22 to 79.91 health. Assignment varies by raid. The share is a
population estimate and individual HPS remains uncertain.

#### Flash of Light on Onyxia

For level 60 Holy Paladins on Onyxia, rank 6 (19943) overheals 59.12%
before 120 seconds and 27.73% from 120 seconds onward. Use the time
the heal lands. Ranks 3 through 5 keep the full-fight estimate of 39.74%.
These raid medians do not change spell power,
crit chance, the Oath bonus or the amount before overhealing.

On December 16, 34 of 35 sampled kills had rank 6 heals in each window.
Within a raid, sum overhealing and divide by effective healing plus
overhealing for this rank across its Holy Paladins. Take the median
across raids with observations in that window. There were 1,387 heals
before 120 seconds and 2,135 between 120 and 300 seconds. See the
[calibration events](https://forever.warcraftlogs.com/reports/cMXQAbB6yRFLpGdP?fight=1&source=15&type=healing&view=events).
An initial check on 13 new kills showed that changing only the opening
worsened five-minute error. We used both measured fractions for the
subsequent check and kept those 13 kills out of it.

On December 19, 47 Holy Paladins on 36 further public kills supplied
gear, talents and observed effective class healing. Predictions used
500 iterations and seed 42. Mean absolute error fell from 84.19 to 70.70
HPS at two minutes, rose from 65.62 to 65.88 at five minutes, and fell
from 63.32 to 62.38 through the kill or 600 seconds, whichever came first.
The later fraction extrapolates beyond the first five minutes. The
raid median from 300 seconds to the cutoff was 24.12% on 35 kills
with observations. The evidence supports a better opening estimate.
Longer windows remain uncertain. Compare
[early and late heals](https://forever.warcraftlogs.com/reports/VFRztxZQ8BDgTd7K?fight=1&source=6&type=healing&view=events)
with [another raid](https://forever.warcraftlogs.com/reports/MCGT3nXtPBHm4J6Y?fight=1&source=5&type=healing&view=events).

#### Light's Vigil

Light's Vigil costs 585, 800 or 1070 mana. Illumination retains its proc chance
per talent rank and refunds 70% of the base cost. The rank's party heal has
no mana cost itself, so it uses the originating Vigil cast for its refund.
The announcement and talent text name Vigil but do not specify a proc cap.
The model treats each critical party heal as eligible independently. Check
this against post-maintenance mana events before relying on refund counts.

### Warrior

[Blizzard's Warrior post](https://us.forums.blizzard.com/en/wow/t/2447984/2)
raises Mortal Strike to 150% weapon damage. The percent scales the rank's flat
damage too (160 becomes 240 at rank 4): the live row (SpellEffect 1378988, push
114967 on client 1.60.1.71427) is the same weapon percent effect as Holy Strike's.
The [December 15 hotfix log](https://us.forums.blizzard.com/en/wow/t/2403040)
confirms a 15 second Spearing Strike cooldown, down from 20 seconds.
Spearing Strike keeps its Battle Stance requirement, 75% weapon
share and existing doubled damage against giants and dragonkin. It now
generates 15 Rage on cast, including avoided casts unless live data shows
otherwise. An active physical absorb on the target grants the doubled
damage once. Current PvE encounters do not supply enemy absorb shields.
Shields on the player do not count.

The regular Enrage still rolls 30% on a damaging hit taken and grants 2%
physical damage per point. A damaging critical hit guarantees 5% per point
instead. Both use the same 12 second aura. The weaker proc may replace
the stronger one only below three seconds remaining, checked at application.
Iron Will has three points, reducing fear and stun duration by 5% each.
The model records these modifiers but current encounters do not apply fear
or stun to the warrior. Reference rules keep five ranks and the former curves.

## December 16, 2026 Shadowburn ranks

Every Shadowburn rank is registered, so a custom rotation that names a lower
rank casts that rank. All ranks share one cooldown. Before
this, only the highest rank existed and a rotation naming rank 5 never cast
Shadowburn at all. A rotation that names no rank, or the highest, is
unchanged. Reference rules keep the highest rank alone.

## December 17, 2026 conditional trinkets

Twenty-two Forever trinkets carry a bonus that holds only against some enemies or in some areas.
Under Forever's rules each now applies when the request's encounter says it holds, so a board can
show the gain where the bonus holds. A request that names no creature family, the creature type
it already named and no area prepares exactly as before. The evidence is the Forever client
1.60.1.71427 (Spell descriptions and ItemEffect rows from wago.tools), the pinned rows'
SpellEffect base points and Wowhead's Forever tooltips of 17 December 2026; each number is cited
beside the code that applies it (`src/prepare/forever_effect_items.rs`), and
`tests/forever_conditional_trinkets_20261217.rs` pins them. A bonus against a kind of enemy holds
when every target is of a kind it names, as a fight's targets are copies of one.

The client's creature types have no Orcs, Ogres, Trolls, Dwarves, Naga, Satyrs, Aquatic enemies,
Dinosaurs or Plants, so a target names them with `creatureFamilies`, a repeated Rust-only enum of
the target message (`proto.CreatureFamily`, `FOREVER_FIELDS` field 1011; the reference rules
refuse it): `"targets": [{"mobType": "MobTypeHumanoid", "creatureFamilies": ["CreatureFamilyOrc"]}]`.
The values are `CreatureFamilyOrc`, `CreatureFamilyOgre`, `CreatureFamilyTroll`,
`CreatureFamilyDwarf`, `CreatureFamilyNaga`, `CreatureFamilySatyr`, `CreatureFamilyAquatic`,
`CreatureFamilyDinosaur` and `CreatureFamilyPlant`; a name the enum lacks is refused as an unknown
`mobType` is. It is not the client's CreatureFamily table of tameable beasts.

Applied:

- Heart of Wyrmthalak (22321): Flame Lash 3 times against Orcs (Spell 27656 `$s2`, SpellEffect
  1351927 of 3). Darkmoon Card: Maelstrom (19289): Lightning Strike twice against Aquatic enemies
  (the tooltip's 2; the pinned row of 23686 lacks the `$s2` effect). Highborne Research Tablet
  (260205): Ancient Power twice against Naga and Satyrs (Spell 1318159 `$s1`, SpellEffect 1351486
  of 2). Bolt's Charged Eyeball (280032): Grounded Electroshock 3 times against Dinosaurs
  (SpellEffect 1351835 of 3). Each multiplies the proc spell's damage.
- Everlook Pathcarver (274759) and Smokey's Lighter (13171): the use's damage twice against Plants
  (SpellEffects 1317763 and 1351940 of 2), as Serpentbane Crown's against Beasts is. Grass Killer
  (Deadhead Blade, Brush Cutter, Weed Whacker) and Wyr'raendor's Rotcleaver triple against Plants
  as well, by the dummies of 3 their rows already restated.
- Hand of Justice (11815): the extra attack 3 times as likely against Dwarves, 3% where it is 1%
  ("${$h/3}% chance", the row's chance of 3, and SpellEffect 1325832 of 3).
- Counterattack Lodestone (18537): 30 more attack power, melee and ranged, against Mechanical
  targets: Spell 1318938 carries auras 102 and 131 of 30 on creature type mask 256, a creature type
  bonus row now (`data/forever-live-item-bonuses.jsonl`).
- Flamebreak Talisman (280071): the second 33 Agility (SpellEffect 1348471) when every target is
  an Elemental, the one reading of "an elemental nearby" a fight here allows (its only enemies are
  its targets).
- Second Wind (11819, 15604, Mountainous), Sanctified Orb (20512, 24865, Wasteland and Haunted)
  and Mark of Tyranny (13966, Bastion of Tyranny 1287842, Strongholds and Cities): the client
  descriptions double the effect in those areas and the pinned rows carry no area bonus, so
  `FOREVER_AREA_BONUSES` gives it under Forever's rules. Second Wind's automatic use then waits for
  as much missing mana as it restores.
- Briarwood Reed (12930): the live row's area stats add 15 spell damage and healing in a Swamp
  area, as Jewel of the Guard Captain's do in Forest and Grassland: the client's second equip spell
  (1318327) is the same 15 and requires area group 9162.
- Molten Heart of the Mountain (249470), Frozen Heart of the Mountain (249469) and The Lion Horn of
  Stormwind (14557) already applied theirs (the rows' AreaBonusGroups, and the Lion Horn's chance
  halved outside Strongholds and Cities); the tests pin them.

Not applied:

- Blackhand's Breadth (13965): applied since December 19, 2026 (below).
- Cannonball Runner (13382): applied since December 19, 2026, from combat logs (below).
- Chained Essence of Eranikus (10455): the use creates a cloud around the caster (area trigger
  43368) whose aura 1300240 deals 140 Nature every 2 sec to enemies inside; the radius is not in
  the readable rows and nothing states when a target is inside. Not modelled. The pinned row's
  multiplier against Trolls is 2 (SpellEffect 1352467), not 3.
- Toy Soldier (274386) and Defender's Grip Stabilizer (272440): their uses (3% dodge, 8% block)
  are not registered, as their item rows carry no stats for the use, so there is nothing to double.
  The rows already carry the Strongholds and Cities bonus (AreaBonusGroups 9326) for when they are.
- Uther's Strength (11302): its row's chance, 4% (ProcChance 4), reads as the doubled one, as The
  Lion Horn's 10% does: the description gives "$s1% chance" with `$s1` 2. Applying the doubling
  faithfully means 2% outside Wasteland and Haunted areas, which would change a request with no
  area, so it is left at 4% everywhere pending a decision.

## Friendly healing targets in priority rules

`Self` and an imported `Player` at index zero still mean the caster. An explicit
`{"type":"FriendlyPlayer"}` in the target of `castSpell` or `castFriendlySpell`
selects the first anonymous ally. The same source unit in `auraIsActive`,
`auraIsInactive` and `auraRemainingTime` reads that ally's effect by spell ID.
The log names each ally. Healing totals remain grouped in the healer's report.

```json
{
  "action": {
    "maintainBuff": {
      "spellId": { "spellId": 9841 },
      "maxTargets": 3,
      "refreshMs": 1500
    }
  }
}
```

This rule maintains Rejuvenation on up to three other players. It fills missing
applications first, then refreshes the one with the least time left when it has
1.5 seconds or less. Omit `refreshMs` or set it to zero to wait for expiry.
The limit is 1 to 39 allies, independent of enemy count. Each cast takes the
usual resources and time. When no cast is due, the next priority rule can run.

For specific recipients, add `"players": [1, 3, 5]` to the rule above. Use
distinct ally numbers from 1 to 39, one for each slot in `maxTargets`.
A direct `castFriendlySpell` can use `players` in place of `target`. It rotates
through the selected numbers in ascending order, with 0 representing the
caster. For timed effects on the caster, keep a separate self rule.

The supported timed effects are Rejuvenation, Regrowth, Renew, Riptide, Power
Word: Shield, Innervate and Power Infusion. Shields use their duration and
Weakened Soul. Anonymous allies have no simulated damage, mana or rotation of
their own. Their buffs track uptime without adding another character's output.

## December 19, 2026 Blackhand's Breadth

Blackhand's Breadth (13965): "Use: Marks your target, increasing your Critical Strike chance
against them by 5% for 20 sec. This effect is doubled against Orcs and Ogres. (5 Min Cooldown)"
(Wowhead's Forever tooltip, 19 December 2026). The client (wago.tools `product=wowf`, build
1.60.1.71542) states the same: Spell 1318944's description reads "by $s1% for $d. This effect is
doubled against Orcs and Ogres.", its aura description "Chance to be critically struck by the
caster increased by $w1%.", and its one effect (SpellEffect 1352648) is aura 306 of 5 on the
target, for 20000 ms. The item's use runs on 300000 ms and 20000 ms of the trinket category 1141.
No row carries the doubling, so it is the description's literal, as Second Wind's is.

Under Forever's rules the use activates an aura on the wearer for 20 sec (`spell_mod_aura_on_use`)
that adds 5% crit chance, or 10% when every target is an Orc or an Ogre (`creatureFamilies`), to
each of the wearer's spells that hits an enemy: melee and ranged attacks, spells and the item
procs the wearer casts. Heals, pets and guardians take none. The mark lands with the use (no hit
roll). The fight's crit chance does not tell its targets apart, so with several targets every one
of them counts as marked. The reference's rules leave the use unregistered, as before.
`tests/forever_blackhands_breadth_20261219.rs` pins it.

## December 19, 2026 Cannonball Runner

Cannonball Runner (13382): "Use: Summons a Scarlet Cannon that fires at targets, dealing 85 to 139
Holy damage. This effect deals 2 times as much damage to Undead enemies." The client (wago.tools
`product=wowf`, build 1.60.1.71542): Spell 6251 summons creature 11199 (SpellEffect 683398,
SummonProperties 6792) for 10000 ms, and its second effect (SpellEffect 1351920, a dummy of 2) is
the description's `$s2` against Undead. Cannon Fire (Spell 17501) is a 1000 ms cast of School
Damage 112 with Variance 0.48 (85.12 to 138.88) Holy on every enemy within 5 yd of its destination
(implicit target 16, radius 5), missile speed 25. The item's use runs on 300000 ms and 10000 ms of
the trinket category 1141.

No row states how often the cannon fires, whether it misses or how often it crits. Forever's
combat logs do: 431 cannons in 379 forever.warcraftlogs.com reports (84 dungeon, 295 raid; zones
3000 to 3003, read 19 December 2026, among them 8pLD9ycTkHjrBvGC, GjBDXTP8d4pHwr2Z,
wZmfzJa2KAnvG9Hh and J9YqXkA4cvaTW31B), each cannon's summon, casts and damage events:

- The first Cannon Fire begins 0.405 sec after the summon on average (1,203 summons, median 0.39,
  quartiles 0.20 and 0.61). Each cast takes 1.0 sec (median 1.004 with the logger's delay), and
  the next begins 0.614 sec after it ends (13,114 gaps, median 0.617). Of the summons that fired
  at all, 994 of 1,257 fired 6 times, the most a 10 sec stay holds at that rate; the rest were cut
  short by the pull ending or the target dying.
- None of 28,088 hits missed (hitType 0) and none was partly resisted, Onyxia's 2,830 included;
  23 hit an immune target.
- Crits deal twice the hit (amount over unmitigated amount 2.00). The cannon crits 3.6% of the time
  against bosses (168 of 4,684 hits, Onyxia 102 of 2,830) and 6.4% against other creatures (1,489
  of 23,381).
- An unmodified hit is 85 to 139 against most creatures (Onyxia 86 to 138) and 170 to 278 against
  Undead (Plague Ghoul, Skeletal Guardian, Skeletal Berserker, Mindless Undead and six more,
  714 hits), with no share of the owner's spell power.
  Hits on targets under a 10% magic damage taken debuff read 1.10 times the unmitigated amount:
  Forever's Curse of the Elements (1311680, SpellEffect 1342154 on school mask 126) takes Holy.
- A shot lands on one target most of the time; 3,386 of 15,880 landing casts hit 2 to 6.

Under Forever's rules the use (a DPS cooldown on the item's cooldowns) summons the cannon, a
guardian of the wearer's level (`prepare/forever_cannon.rs`), for 10 sec. Its first cast begins
0.4 sec later and each next one 0.615 sec after the last ends, a cast it begins only when it ends
within the stay: 6 a use. Cannon Fire rolls 85.12 to 138.88 on every target, twice that when every
target is Undead (`mobType`), rolls no hit, crits 3.6% of the time (a sim fights a boss) for twice
the damage, and takes the target's modifiers but none of the owner's or its own damage bonuses
(`scarlet_cannon`, `core/fight/cannon.rs`). It lands when its cast ends; the logs' damage follows
the cast by 0.1 sec (median), which the fight leaves out. The reference's rules leave the use
unregistered, as before. `tests/forever_cannonball_runner_20261219.rs` pins it.

## December 21, 2026 dungeon weapon procs

Both main hands already have their stats. Forever rules now use the following effects from
client build 1.60.1.71542. The client supplies the spells and amounts. The rates come from
public combat log measurements. The reference rules are unchanged.

- **Demonfork** (12621, Blackrock Spire). ItemEffect 99381 triggers 16603. SpellEffect
  691801 is a Shadow leech for 10 each second for five seconds. A landed main-hand attack
  rolls at 3.85 procs per minute on the weapon's 2.8 second base speed. The drain makes its
  own magic hit roll. A new application refreshes the same target's drain. Each damaging tick
  returns its damage to the wearer, with actual health gain limited by missing health.
  [EV-0228](https://github.com/wowsims/forever/blob/d500f7ebbf2848242ab567c536bcdccb9748d1ee/docs/evidence/EV-0228-shieldsworn-spell-blocks-demonfork-and-lifestealing.md)
  counts 31,772 applications and refreshes on 175,923 eligible hits across 125 wearers.
  The heal events are separate from the activations.
- **Galgann's Firehammer** (9419, Uldaman). ItemEffect 98539 equips 1293980.
  SpellEffect 1315088 triggers Firebolt 18083 for 64 to 90 Fire damage. SpellAuraOptions
  245973 gives a 100 ms cooldown. Each enemy hit by a harmful cast rolls, including a
  debuff application. Misses, damage ticks and secondary hits without their own cast
  are excluded. Use the cast duration at launch, after haste, with a minimum of 1.5 seconds.
  [EV-0321](https://github.com/wowsims/forever/blob/d500f7ebbf2848242ab567c536bcdccb9748d1ee/docs/evidence/EV-0321-proc-rates-of-four-spell-procs-on-cast-time.md)
  counts 1,820 procs on 34,682 eligible rolls across 53 casters from December 10 at
  22:33 UTC. The fit is 1.998 procs per minute. We use 2, giving 5% for an instant
  and 8.33% for a 2.5 second cast. A flat 5.25% also fits the sample. Controlled
  casts of different lengths would distinguish the two.

See `tests/dungeon_weapon_effects.rs` for preparation, trigger selection and combat results.

### Oils, Dragonbreath Chili and Arcanum of Rapidity, live rows of 22 December 2026

The live client's hotfix rows of the 22 December maintenance (client 1.60.1.71542, wago.tools
hotfixes for `wowf`), which Blizzard has not announced:

- Push 115203 sets `EffectBonusCoefficient` to 0 on Frost Oil's Frostbolt 350025 (SpellEffect
  879400, 0.269 before), Shadow Oil's Shadow Bolt 350026 (879401, 0.56) and Dragonbreath Chili
  15851 (694522, 1). Base damage, variance, chance and cooldown are unchanged. The same push does
  it to Bloodfang 23580, whose hit the engine has always run without spell power, and to procs
  the engine does not sim.
- Push 115234 changes Arcanum of Rapidity 22841 from auras 319 and 140 (melee and ranged attack
  speed) to 342 (both) and 65 (casting speed), 1% each, so enchant 2543 now hastens casts too.

Forever's rules follow both; the reference rules keep the pinned rows. See
`tests/classes/proc_oil.rs`, `src/prepare/consumes/tests.rs` and
`tests/forever_enchant_hotfixes_20261209.rs`.

### Stormstrike on a Restoration Shaman

A Restoration Shaman with Stormstrike talented reads its main hand weapon under Forever's rules,
as an Elemental does, with no swings of its own, so a rotation that casts Stormstrike (for
Improved Stormstrike's mana) deals its weapon damage. Before 23 December 2026 the strike's damage
was not a number and the sim had no result. See `tests/healer_talents.rs`.

### Mage tuning of 22 December 2026

[Blizzard's Mage post](https://eu.forums.blizzard.com/en/wow/t/mage-tuning-incoming-23-december/653109/1)
of 21 December raises base damage with the weekly maintenance of 22 December:
Pyroblast's impact by 11%, Fire Blast by 9%, Fireball's impact by 13%, Scorch by
12%, Arcane Missiles by 13%, Arcane Blast by 14% and Arcane Wrath by 19%.
Forever's rules multiply the direct roll of every rank of those spells. Spell
power coefficients, the periodic damage of Pyroblast and Fireball and Arcane
Wrath's share of maximum mana keep the client rows. The post names spells, not
ranks, and no hotfix row was public when this was written, so check the pushed
rows (which ranks, and whether any coefficient or cost moved) once they are.
Reference rules keep the client rows. See `tests/mage_tuning_20261222.rs`.
