//! Live server hotfix pushes 113531 and 113554, which reached client 1.60.1.70707 on 30 October
//! 2026 through the DBCache rather than a client build (wago.tools' CDN tables do not carry
//! them). Only Forever's rules read them; the Go reference keeps the frozen data
//! (client 1.60.1.70425) and its goldens hold.
//!
//! The rows here are the frozen rows with the hotfixed columns changed, each change naming its
//! SpellEffect or Spell column. They come from wowsims/forever #769 (push 113531) and #770 (push
//! 113554), which regenerated the store from Raidbots' `forever` DBCache.bin, and agree with
//! Wowhead's Forever tooltips. Paladin and Priest rows of those pushes are not here.
//!
//! The live hotfix cache of 3 November 2026 (still client 1.60.1.70707), which carries the Hunter
//! part of Blizzard's development notes of 2 November, is here too: wowsims/forever #824
//! regenerated the store from it (`--cdn --dbcache --carry-hotfixes`).
//!
//! The class tuning of 4 December 2026 (Blizzard's "Class Tuning Incoming - December 4, 7") is
//! here too, from the live hotfix pushes wago.tools carries for product wowf: 114597 (Hunter),
//! 114623 (Rogue, Shadow Priest, Holy Paladin and Shaman) and 114696 (Druid and Protection
//! Paladin), on client 1.60.1.71309.
//!
//! The lower ranks of Blizzard's hotfixes of 11 December 2026 (live hotfix push 114997: absorbs
//! and Drain Life on the ranks below level 60) are here too.
//!
//! So are the item absorbs of Blizzard's hotfixes of 8 December 2026 (25% more, "to correct for
//! the impact of the previously implemented increase in player stamina"), whose rows client
//! 1.60.1.71427 carries.

use std::collections::HashMap;
use std::sync::OnceLock;

use crate::data::spells::{Effect, Spell};

use super::spelldata::Ladder;

use super::dbcenums;
use super::sim::Rules;
use super::spelldata::must_find;

/// The row a spell has under `rules`: the hotfixed row under Forever's rules where one exists,
/// the frozen row otherwise. Panics, as [`must_find`] does, for a spell the store lacks.
pub(crate) fn row(rules: Rules, id: i32) -> &'static Spell {
    match rules {
        Rules::Forever => hotfixed(id).unwrap_or_else(|| must_find(id)),
        Rules::GoReference => must_find(id),
    }
}

/// The hotfixed row, if the pushes changed one the engine reads.
pub(crate) fn hotfixed(id: i32) -> Option<&'static Spell> {
    static ROWS: OnceLock<HashMap<i32, &'static Spell>> = OnceLock::new();
    ROWS.get_or_init(build).get(&id).copied()
}

/// Ice Lance, every rank: the Frozen bonus and the cooldown below.
pub(crate) const ICE_LANCE_RANKS: [i32; 6] = [1312002, 400640, 1240044, 1240045, 1240046, 1240047];

/// Wrack's tick since the class tuning of 11 November 2026, as (base points at level 40, points
/// per level, spell power coefficient): Wowhead's Forever tooltip marker `ppl40:60:25.2:175` and
/// spell page "SP mod: 0.2002".
pub(crate) const WRACK_TICK_20261111: (f64, f64, f64) = (25.2, 1.75, 0.2002);

/// How many times as often the warlock's Siphon Life, Corruption and Bane of Agony tick while Wrack is
/// channelled, since the same tuning: "deal their periodic damage 100% faster" (effect 2, a
/// dummy of 100 with a server-side script).
pub(crate) const WRACK_DOT_RATE_20261111: f64 = 2.0;

/// Arcane Shot and Summon Hawk cost this percent of base mana at every rank, since the same
/// tuning (Wowhead's Forever spell page for Summon Hawk rank 4 and its news post).
pub(crate) const HUNTER_SHOT_BASE_MANA_PERCENT_20261111: f64 = 11.0;

/// Wild Growth's periodic heal, every rank, since hotfix push 113718: spell power coefficient
/// 0.066 a tick (was 0.033). The push reached the client's hotfix file, not the patch notes; the
/// rows read from that file (push 114015) carry it on the three periodic heal effects.
/// (spell, SpellEffect, coefficient).
pub(crate) const WILD_GROWTH_TICK_COEFFICIENTS_113718: [(i32, i32, f64); 3] = [
    (408120, 1072065, 0.066),
    (1238214, 1235327, 0.066),
    (1238215, 1235329, 0.066),
];

/// The item absorbs of Blizzard's hotfixes of 8 December 2026, each 25% more: "Arena Grand
/// Master's absorb increased by 25%", "Mark of the Red Flight's Fire damage absorb increased by
/// 25%", "All versions of the Talisman of Arathor and Defiler's Talisman absorb increased by 25%"
/// and "Gnomish Harm Prevention Belt absorb increased by 25%". As (spell, SpellEffect, base
/// points), the rows of client 1.60.1.71427 (builds 71309 and 71346 still carried the frozen
/// values): Renewing Flame (Mark of the Red Flight) 570 before, Harm Prevention Belt 500, Aura of
/// Protection (Arena Grand Master) 1080, and the talismans' Damage Absorb 616, 504, 392 and 308.
pub(crate) const ITEM_ABSORBS_20261208: [(i32, i32, f64); 7] = [
    (1_314_412, 1_346_259, 713.0),
    (13234, 690_546, 625.0),
    (23506, 699_104, 1350.0),
    (23991, 700_071, 770.0),
    (25746, 685_593, 630.0),
    (25747, 688_132, 490.0),
    (25750, 690_802, 385.0),
];

/// The lower ranks of Blizzard's hotfixes of 11 December 2026 (live hotfix push 114997): "to
/// improve leveling gameplay without increasing player power at level 60", Power Word: Shield
/// ranks 1 to 6 absorb 30% more, rank 7 20%, rank 8 15% and rank 9 7% (rank 10 unchanged); Ice
/// Barrier ranks 1 and 2 20% more and rank 3 10% (rank 4 unchanged); Mana Shield ranks 1 to 4 20%
/// more and rank 5 8%; Fire Ward and Frost Ward ranks 1 to 3 30% more and rank 4 15%; Drain Life
/// ranks 1 to 4 drain 20% more a tick and rank 5 9% (rank 6 unchanged). As (spell, SpellEffect,
/// base points, points per level where the row scales with level). The values are the push's
/// rows, each within half a percent of the post's percentage of the frozen row.
pub(crate) const LOWER_RANKS_114997: [(i32, i32, f64, Option<f32>); 30] = [
    // Power Word: Shield ranks 1 to 9: 44, 86, 154, 226, 291, 368, 470, 591, 749 before, and 0.8,
    // 1.2, 1.6, 2, 2.3, 2.6, 3, 3.4, 3.9 a level.
    (17, 687563, 57.0, Some(1.0)),
    (592, 691263, 112.0, Some(1.6)),
    (600, 686327, 200.0, Some(2.1)),
    (3747, 680737, 294.0, Some(2.6)),
    (6065, 684533, 378.0, Some(3.0)),
    (6066, 685847, 478.0, Some(3.4)),
    (10898, 687788, 564.0, Some(3.6)),
    (10899, 688062, 680.0, Some(3.9)),
    (10900, 687799, 801.0, Some(4.2)),
    // Ice Barrier ranks 1 to 3: 431, 542, 671 before, and 2.8, 3.2, 3.6 a level.
    (11426, 688591, 517.0, Some(3.4)),
    (13031, 690830, 650.0, Some(3.8)),
    (13032, 690153, 738.0, Some(4.0)),
    // Mana Shield ranks 1 to 5: 120, 210, 300, 390, 480 before.
    (1463, 680332, 144.0, None),
    (8494, 687693, 252.0, None),
    (8495, 685057, 360.0, None),
    (10191, 687805, 468.0, None),
    (10192, 687748, 518.0, None),
    // Fire Ward ranks 1 to 4: 162, 285, 463, 668 before.
    (543, 678894, 211.0, None),
    (8457, 687414, 369.0, None),
    (8458, 686122, 602.0, None),
    (10223, 687910, 768.0, None),
    // Frost Ward ranks 1 to 4: 162, 284, 463, 668 before.
    (6143, 685051, 211.0, None),
    (8461, 686139, 369.0, None),
    (8462, 686192, 602.0, None),
    (10177, 687290, 768.0, None),
    // Drain Life ranks 1 to 5, a tick: 10, 14, 22, 28, 39 before.
    (689, 679110, 12.0, None),
    (699, 680111, 17.0, None),
    (709, 679278, 26.0, None),
    (7651, 685861, 34.0, None),
    (11699, 690580, 43.0, None),
];

/// Mage cooldown category 19, Fire Blast's, which Ice Lance joins (push 113531).
pub(crate) const FIRE_BLAST_CATEGORY: i16 = 19;

/// Hunter cooldown category 411, Explosive Trap's and Immolation Trap's, which Freezing Trap and
/// Frost Trap join from their own 2183 (push 113554).
pub(crate) const FIRE_TRAP_CATEGORY: i16 = 411;

/// The Hunter shot rows the live hotfix cache of 3 November raised, as (spell, SpellEffect, base
/// points). wowsims/forever #824's `spells_auto_gen.go` diff.
pub(crate) const HUNTER_SHOTS_20261103: [(i32, i32, f64); 32] = [
    // Aimed Shot ranks 1 to 6: 20, 34, 55, 89, 125, 166 before.
    (19434, 696631, 40.0),
    (20900, 697762, 70.0),
    (20901, 699653, 115.0),
    (20902, 697763, 185.0),
    (20903, 699670, 260.0),
    (20904, 697764, 350.0),
    // Arcane Shot ranks 1 to 8: 20, 26, 39, 65, 94, 134, 170, 217 before.
    (3044, 680797, 25.0),
    (14281, 691213, 35.0),
    (14282, 691984, 50.0),
    (14283, 692127, 85.0),
    (14284, 690859, 120.0),
    (14285, 690933, 175.0),
    (14286, 690976, 220.0),
    (14287, 691069, 280.0),
    // Serpent Sting ranks 1 to 9, a tick: 2, 6, 12, 22, 34, 48, 64, 83, 111 before.
    (1978, 679708, 3.0),
    (13549, 691588, 7.0),
    (13550, 691589, 14.0),
    (13551, 691570, 26.0),
    (13552, 690760, 40.0),
    (13553, 690132, 58.0),
    (13554, 691479, 75.0),
    (13555, 690655, 100.0),
    (25295, 702403, 135.0),
    // Sniper Shot ranks 1 to 3: 160, 225, 295 before.
    (1310687, 1340384, 320.0),
    (1310785, 1340617, 450.0),
    (1310786, 1340619, 590.0),
    // Aspect of the Hawk ranks 1 to 6, ranged Attack Power: 15, 22, 30, 38, 47, 55 before. Rank 6
    // (14322) is the one a level 60 Hunter knows under Forever's rules (rank 7, 25296, is an
    // Ahn'Qiraj 20 book rank, and stays 120).
    (13165, 690400, 20.0),
    (14318, 691884, 35.0),
    (14319, 691886, 50.0),
    (14320, 692212, 70.0),
    (14321, 692607, 90.0),
    (14322, 692138, 110.0),
];

/// Trueshot Aura's ranged Attack Power by rank under the live hotfix cache of 3 November: 20, 35,
/// 50, 75 and 100 (rank 5, 20906, SpellEffect 697683, was 50).
pub(crate) const TRUESHOT_AURA_20261103: [(i32, f64); 5] = [
    (1299346, 20.0),
    (1299348, 35.0),
    (19506, 50.0),
    (20905, 75.0),
    (20906, 100.0),
];

/// Starfire ranks 1 to 7 as Wowhead's Forever tooltips read them from the live client on 4
/// November 2026 (the notes of 2 November say "about 40%" more): the base points and the points
/// per level of the damage effect, as (spell, base points, points per level). Rank 7 (25298)
/// reads 533 on its spell page and a tooltip of 510 to 597 at its level 66 cap (533 plus 6 times
/// 3.4, spread by the row's unchanged variance). Before: 81, 110, 144, 198, 266, 337 and 381 with
/// 1.3, 1.5, 1.6, 1.8, 2.2, 2.3 and 2.4 a level.
pub(crate) const STARFIRE_LIVE_20261104: [(i32, f64, f64); 7] = [
    (2912, 113.0, 1.8),
    (8949, 154.0, 2.1),
    (8950, 201.0, 2.2),
    (8951, 277.0, 2.5),
    (9875, 372.0, 3.0),
    (9876, 471.0, 3.2),
    (25298, 533.0, 3.4),
];

/// Rip rank 6 (9896) as the live client states it on 4 November 2026: 19 a tick (was 15) and
/// 31.9 more a tick per combo point (was 25.5), on SpellEffect 688085. The tooltip's 305, 497,
/// 688, 880 and 1071 over 12 sec are six ticks of 19 + 31.9 a point, and the buff tooltip reads
/// "19 + (32 * Combo Points)" every 2 sec.
pub(crate) const RIP_LIVE_20261104: (f64, f32) = (19.0, 31.9);

/// Rake rank 4 (9904) as the live client states it: a hit of 76 (was 61, SpellEffect 687442) and a
/// bleed of 42 every 3 sec (was 34, SpellEffect 687443), "76 damage plus 126 over 9 sec".
pub(crate) const RAKE_LIVE_20261104: (f64, f64) = (76.0, 42.0);

/// Ferocious Bite rank 5 (31018) as the live client states it: a roll of 102 (was 82,
/// SpellEffect 705079) spread over 76 (the tooltip's 245 to 321 at one combo point is 102 plus 181
/// plus or minus 38), 181 more a combo point (was 147) and 330 for the dummy that sets the damage
/// of each extra Energy (was 270, SpellEffect 1277241), "3.3 additional damage".
pub(crate) const FEROCIOUS_BITE_LIVE_20261104: FerociousBiteRow = FerociousBiteRow {
    base_points: 102.0,
    spread: 76.0,
    points_per_combo_point: 181.0,
    energy_dummy: 330.0,
};

/// Ferocious Bite rank 4 (22829), the rank Forever's rules cast at 60 since 3 December 2026 (rank 5
/// is read as rank 4, `spelldata::book_ranks`), as Wowhead's Forever tooltip states it that day: a
/// roll of 87 (was 70, SpellEffect 699984) spread over 64 (the tooltip's 215 to 279 at one combo
/// point is 87 plus 160 plus or minus 32), 160 more a combo point (was 128) and 310 for the energy
/// dummy (was 250, SpellEffect 1277239), "3.1 additional damage". Read the same way, rank 5's
/// tooltip gives exactly [`FEROCIOUS_BITE_LIVE_20261104`].
pub(crate) const FEROCIOUS_BITE_IV_LIVE_20261203: FerociousBiteRow = FerociousBiteRow {
    base_points: 87.0,
    spread: 64.0,
    points_per_combo_point: 160.0,
    energy_dummy: 310.0,
};

/// See [`FEROCIOUS_BITE_LIVE_20261104`].
pub(crate) struct FerociousBiteRow {
    pub(crate) base_points: f64,
    pub(crate) spread: f64,
    pub(crate) points_per_combo_point: f32,
    pub(crate) energy_dummy: f64,
}

/// Talents whose per rank values Blizzard's development notes of 2 November 2026 change while
/// keeping the rank count, as the curve each takes under Forever's rules: one row per effect, in
/// effect order, as the client states curves. No client row states them yet.
const TALENT_CURVES_20261102: &[(i32, &[&[f64]])] = &[
    // Hunter: Barrage 5/10/15% (was 3/7/10%; the 3 November cache states it).
    (19461, &[&[5.0, 10.0, 15.0]]),
    // Warrior: Two-Handed Weapon Specialization 2/4/6% (was 1/2/3%), Defiance 7/13/20% threat
    // (was 5/10/15%), and Improved Slam's cooldown cut 2.5/5 sec (its third effect, was 3 sec at
    // either rank; the cast time and GCD curves keep their values).
    (12163, &[&[2.0, 4.0, 6.0]]),
    (12792, &[&[7.0, 13.0, 20.0]]),
    (
        12862,
        &[&[-250.0, -500.0], &[-250.0, -500.0], &[-2500.0, -5000.0]],
    ),
    // Warlock: Shadow and Flame's Shadow and Fire damage 4/8/12/16/20% (its third and fourth
    // effects, were 2/4/6/8/10%; Go reads the third). The second, Conflagrate's chance to keep
    // Immolate, and the first keep theirs.
    (
        426316,
        &[
            &[4.0, 8.0, 12.0, 16.0, 20.0],
            &[20.0, 40.0, 60.0, 80.0, 100.0],
            &[4.0, 8.0, 12.0, 16.0, 20.0],
            &[4.0, 8.0, 12.0, 16.0, 20.0],
        ],
    ),
    // Shaman: Lightning Overload 10/20/30% (was 3/7/10%), Flurry 6/12/18/24/30% (was
    // 5/10/15/20/25%). Mental Dexterity was 50/100/150% of Intellect from the notes of 2 November
    // (33/67/100% frozen); the hotfixes of 10 November 2026 make it 33/66/100% ("Intellect to
    // Attack Power conversion ratio reduced to 33/66/100% (was 50/100/150%)"). Maelstrom
    // Weapon's cast time and mana cost cut per stack is 20% at every rank since the same
    // hotfixes ("20% reduced cast time and Mana cost per application at all ranks (was
    // 4/8/12/16/20%)"); the client curve states it as a negative modifier on its first effect.
    (408438, &[&[10.0, 20.0, 30.0]]),
    (415140, &[&[33.0, 66.0, 100.0]]),
    (408498, &[&[-20.0, -20.0, -20.0, -20.0, -20.0]]),
    (16256, &[&[6.0, 12.0, 18.0, 24.0, 30.0]]),
    // Rogue: Aggression 5/10/15% (was 2/4/6%), on Sinister Strike and Eviscerate only; the mask
    // is in the Rogue's registration. Live hotfix push 114623 (5 December 2026, the class tuning
    // of 4 December) doubles it to 10/20/30% (TraitDefinition 135260's curve 83028).
    (18427, &[&[10.0, 20.0, 30.0]]),
    // Rogue (the rework of pushes 113351 and 113483, client 1.60.1.70755 with hotfixes to push
    // 113583): Lethality 10/20% (two ranks, was 4 to 20% in five), Seal Fate 33/66/100% (three
    // ranks, was 20 to 100% in five), Opportunity 4 to 20% on both its effects (five ranks, was
    // 5/10%) and Dual Wield Specialization 25/50% (two ranks, was 5 to 25% in five). The
    // TraitDefinition curves of wowsims/forever #840's store; Wowhead's calculator states the
    // same texts. Live hotfix push 114623 (5 December 2026) doubles Dual Wield Specialization to
    // 50/100% (TraitDefinition 145965's curve 128136), which the blue post of 4 December does not
    // list but a tester's in-game tooltip at 2/2 shows (100% more off hand damage).
    (14128, &[&[10.0, 20.0]]),
    (14186, &[&[33.0, 66.0, 100.0]]),
    (
        14057,
        &[&[4.0, 8.0, 12.0, 16.0, 20.0], &[4.0, 8.0, 12.0, 16.0, 20.0]],
    ),
    (13715, &[&[50.0, 100.0]]),
    // Priest: Improved Mind Flay 18/35% a tick (was 10/20%), live hotfix push 114623's curve
    // 83151 (TraitDefinition 135355). Blizzard's post of 4 December says "18/25%"; the live
    // curve's second rank is 35, which this follows.
    (1225139, &[&[18.0, 35.0]]),
    // Druid (live hotfix push 114696, 5 December 2026): Natural Reaction's dodge 2/4/6/8/10%
    // (was 1 to 5%, curve 85359 of TraitDefinition 134415; its second effect keeps its curve) and
    // Thick Hide's first effect 1/2/3 base Armor (curve 85346 of TraitDefinition 134403: 100,
    // 200, 300 hundredths, was 67, 133, 200; its second effect keeps 1/2/3). The post calls the
    // first effect Armor "per level"; the client's text reads it a point of defense skill beyond
    // five times the level (`${$m1/100}.2`), as the druid's preparation does.
    (
        417051,
        &[
            &[2.0, 4.0, 6.0, 8.0, 10.0],
            &[20.0, 40.0, 60.0, 80.0, 100.0],
        ],
    ),
    (16929, &[&[100.0, 200.0, 300.0], &[1.0, 2.0, 3.0]]),
];

/// A talent's ladder under `rules`: the curve of [`TALENT_CURVES_20261102`] under Forever's rules
/// where one is listed, the frozen data's otherwise (Go `Talent`).
pub(crate) fn talent(rules: Rules, spell_id: i32, max_ranks: i32) -> Ladder {
    static LADDERS: OnceLock<HashMap<i32, Ladder>> = OnceLock::new();
    if rules == Rules::Forever {
        let ladders = LADDERS.get_or_init(|| {
            TALENT_CURVES_20261102
                .iter()
                .map(|(id, curve)| {
                    let rows: Vec<Vec<f64>> = curve.iter().map(|row| row.to_vec()).collect();
                    (*id, Ladder::talent_with_curve(*id, &rows))
                })
                .collect()
        });
        if let Some(ladder) = ladders.get(&spell_id) {
            assert_eq!(ladder.len(), max_ranks, "talent {spell_id} rank count");
            return ladder.clone();
        }
    }
    Ladder::talent(spell_id, max_ranks)
}

/// The Shaman damage rows Wowhead's Forever tooltips state on 4 November 2026 (the tooltip data
/// is the live client's, rows the launch build encrypts included), as (spell, SpellEffect, base
/// points, points per level, where the tooltip states it): every Lightning Bolt rank, Chain
/// Lightning's primary target damage and the shocks, which Blizzard's development notes of 2
/// November 2026 changed ("roughly 78%" of Classic Era for Lightning Bolt, Chain Lightning at
/// about 145% of it, shocks "reverted to match Classic Era values"). Each tooltip carries its
/// row's `ppl<spell level>:<max level>:<base>:<points per level x 100>` marker, which is where
/// the numbers come from. The rows keep their levels and their variance, and with both the
/// tooltip's range at the max level comes out within a point of Wowhead's (a test pins that).
/// Lightning Overload's copies are [`SHAMAN_OVERLOAD_COPIES`].
pub(crate) const SHAMAN_ROWS_20261104: &[(i32, i32, f64, Option<f64>)] = &[
    // Lightning Bolt ranks 1 to 10: base 15, 27, 45, 61, 82, 111, 147, 162, 178, 196 and per
    // level 0.1, 0.1, 0.3, 0.4, 0.5, 0.8, 0.8, 1, 1, 1.2 before.
    (403, 678918, 16.0, Some(0.1)),
    (529, 679369, 30.0, Some(0.1)),
    (548, 679030, 52.0, Some(0.3)),
    (915, 679313, 73.0, Some(0.5)),
    (943, 679378, 109.0, Some(0.7)),
    (6041, 684438, 148.0, Some(1.0)),
    (10391, 688309, 194.0, Some(1.0)),
    (10392, 688310, 240.0, Some(1.5)),
    (15207, 691075, 295.0, Some(1.6)),
    (15208, 691780, 353.0, Some(2.1)),
    // Chain Lightning ranks 1 to 4: base 88, 100, 112, 123 and per level 0.6, 0.6, 0.7, 0.8
    // before.
    (421, 679158, 215.0, Some(1.4)),
    (930, 679273, 348.0, Some(2.2)),
    (2860, 681324, 428.0, Some(2.7)),
    (10605, 688920, 510.0, Some(3.3)),
    // Earth Shock ranks 1 to 7: base 18, 33, 49, 81, 132, 205, 301 before. Only rank 7's per
    // level moves (1.9 to 3.4), which a level 60 shaman does not reach: its spell level is 60.
    (8042, 686790, 20.0, Some(0.5)),
    (8044, 685548, 36.0, Some(0.7)),
    (8045, 686227, 67.0, Some(0.9)),
    (8046, 686672, 130.0, Some(1.1)),
    (10412, 687897, 242.0, Some(1.3)),
    (10413, 688149, 383.0, Some(1.6)),
    (10414, 688559, 531.0, Some(3.4)),
    // Flame Shock ranks 1 to 6, the direct hit: 20, 33, 43, 82, 128, 166 before.
    (8050, 686823, 25.0, Some(0.8)),
    (8052, 685531, 51.0, Some(1.0)),
    (8053, 686555, 95.0, Some(1.2)),
    (10447, 688330, 164.0, Some(1.4)),
    (10448, 688934, 245.0, Some(1.7)),
    (29228, 704945, 292.0, Some(3.8)),
    // Flame Shock ranks 2 to 6, a tick: 8, 14, 21, 34, 44 before (rank 1's 7 stays). The
    // tooltips give the totals over 12 sec (48, 96, 168, 256, 320), four ticks each, and no
    // per level marker, so the rows keep theirs.
    (8052, 685532, 12.0, None),
    (8053, 686556, 24.0, None),
    (10447, 688331, 42.0, None),
    (10448, 688935, 64.0, None),
    (29228, 704946, 80.0, None),
    // Frost Shock ranks 1 to 4: 66, 124, 188, 283 before.
    (8056, 686558, 98.0, Some(0.9)),
    (8058, 687459, 222.0, Some(1.3)),
    (10472, 688813, 355.0, Some(1.5)),
    (10473, 688022, 506.0, Some(1.8)),
];

/// Lightning Overload's copies, as (spell, SpellEffect, the spell it copies): each deals half of
/// its rank's base points and points per level under Forever's rules. The talent's text says
/// "half damage" (Wowhead's talent calculator, 4 November 2026). Wowhead's tooltips of the copy
/// rows still state the old rows (rank 10 Lightning Bolt 98 with 0.6 a level, rank 4 Chain
/// Lightning 62 with 1.2, every rank old while every primary row above moved), so the half is
/// taken from the talent text and the new primary rows, which at level 60 gives 180 and 261 for
/// the top ranks, what the copies dealt before.
pub(crate) const SHAMAN_OVERLOAD_COPIES: [(i32, i32, i32); 14] = [
    (408439, 1072563, 403),
    (408440, 1072564, 529),
    (408441, 1072565, 548),
    (408442, 1072567, 915),
    (408443, 1072569, 943),
    (408472, 1072625, 6041),
    (408473, 1072626, 10391),
    (408474, 1072627, 10392),
    (408475, 1072628, 15207),
    (408477, 1072630, 15208),
    (408479, 1072633, 421),
    (408481, 1072635, 930),
    (408482, 1072636, 2860),
    (408484, 1072638, 10605),
];

/// Chain Lightning's spell power coefficient under the notes of 2 November: 2.5 sec of cast at
/// the standard 3.5 sec rate (0.714, was 0.571 and 0.517), and half of it on the Lightning
/// Overload copy, as before. (spell, SpellEffect, coefficient).
pub(crate) const CHAIN_LIGHTNING_COEFFICIENTS_20261102: [(i32, i32, f64); 8] = [
    (421, 679158, 0.714),
    (930, 679273, 0.714),
    (2860, 681324, 0.714),
    (10605, 688920, 0.714),
    (408479, 1072633, 0.357),
    (408481, 1072635, 0.357),
    (408482, 1072636, 0.357),
    (408484, 1072638, 0.357),
];

/// Chain Lightning's mana cost as Wowhead's Forever tooltips read it from the live client on 6
/// November 2026, as (spell, mana): 245, 360, 425 and 495 for ranks 1 to 4. The notes of 2
/// November say "approximately 225%" of the comparable Lightning Bolt rank's, which the first pass
/// turned into 248, 304, 428 and 495 (Lightning Bolt ranks 6, 7, 9 and 10 at 110, 135, 190 and
/// 220 mana). The live rows replace that approximation; rank 4 agrees with it. The frozen rows
/// say 145, 200, 250 and 315.
pub(crate) const CHAIN_LIGHTNING_COSTS_LIVE_20261106: [(i32, i32); 4] =
    [(421, 245), (930, 360), (2860, 425), (10605, 495)];

/// Chain Lightning's cast time under the notes of 2 November, which the live tooltips state too
/// (2.5 sec on every rank, 6 November 2026).
pub(crate) const CHAIN_LIGHTNING_CAST_MS_20261102: i32 = 2500;
/// Every Mutilate hit spell, a main hand and an off hand strike for each of four ranks, whose
/// weapon damage effect the notes of 2 November raise from 75% to 90%. The flat damage a hit adds
/// is read through the same share, so it grows with it.
pub(crate) const MUTILATE_HIT_RANKS: [i32; 8] = [
    1310705, 1310706, 399960, 399961, 1241585, 1241588, 1241586, 1241590,
];

/// Mutilate's weapon share under the development notes of 2 November: 90% (was 75%).
pub(crate) const MUTILATE_WEAPON_SHARE_20261102: f64 = 90.0;

/// Flawless Execution's cost reduction under the notes of 2 November: 15 Energy (was 10), on
/// SpellEffect 1340441 of 1310711.
pub(crate) const FLAWLESS_EXECUTION_COST_20261102: f64 = -15.0;

/// Riptide's three ranks and their mana cost as the live store states them on 5 November 2026
/// (client 1.60.1.70790 with hotfixes to push 113632, wowsims/forever 84c7e1d496): 150, 180 and
/// 230 (245, 300 and 385 before). The notes of 2 November cut the cost "by about 40%"; on 4
/// November Wowhead's tooltips had only rank 3's cut, and the live rows now carry all three. The
/// notes also give it a 12 sec cooldown (was 6, on every rank's tooltip) and drop its initial
/// heal, leaving the heal over time (89, 115 and 161 every 3 sec, as the rows had it), as, (spell,
/// mana).
pub(crate) const RIPTIDE_COSTS_20261104: [(i32, i32); 3] =
    [(408521, 150), (1239242, 180), (1239243, 230)];

/// December 15 class tuning.
const RIPTIDE_COOLDOWN_MS_20261215: i32 = 8000;

/// Light's Vigil's range in yards as Wowhead's Forever tooltips read it on 6 November 2026, a
/// single 40 yd on ranks 1 to 3 (1310911, 1311590 and 1311595; the frozen rows say 20, a hostile
/// range the heal never has: Holy Shock's "20 - 40 yd" tooltip is the one that names both). The
/// Paladin's ladders read the frozen rows, so the ally spell of the healer sim takes the live
/// range from here.
pub(crate) const LIGHTS_VIGIL_RANGE_LIVE_20261106: f32 = 40.0;

/// Every rank of Slam, whose cooldown the notes of 2 November cut from 18 to 15 sec.
pub(crate) const SLAM_RANKS: [i32; 5] = [1240193, 1464, 8820, 11604, 11605];

/// The Hunter rows of live hotfix push 114597 (client 1.60.1.71139, 4 December 2026), Blizzard's
/// "Class Tuning Incoming - December 4, 7": Arcane Shot "reduced by approximately 30%" on every
/// rank and Summon Hawk "reduced by approximately 25%", as (spell, SpellEffect, base points).
/// wago.tools carries the push's rows for product wowf; the Wowhead Forever news of the day
/// quotes the same top ranks (Arcane Shot 196, was 280; Summon Hawk 81, was 108).
pub(crate) const HUNTER_DAMAGE_ROWS_114597: [(i32, i32, f64); 12] = [
    // Arcane Shot ranks 1 to 8: 25, 35, 50, 85, 120, 175, 220, 280 before.
    (3044, 680797, 18.0),
    (14281, 691213, 25.0),
    (14282, 691984, 35.0),
    (14283, 692127, 60.0),
    (14284, 690859, 84.0),
    (14285, 690933, 122.0),
    (14286, 690976, 154.0),
    (14287, 691069, 196.0),
    // Summon Hawk ranks 1 to 4, the dive bomb: 32, 47, 85, 108 before.
    (1293241, 1313789, 24.0),
    (1293525, 1314233, 35.0),
    (1293526, 1314236, 64.0),
    (1293527, 1314239, 81.0),
];

/// Summon Hawk's fourth effect, the dummy that states the dive bomb's ranged attack power share in
/// percent, on every rank since push 114597: 4 (was 5), "attack power multiplier reduced to 0.04
/// (was 0.05)". (spell, SpellEffect).
pub(crate) const SUMMON_HAWK_SHARE_ROWS_114597: [(i32, i32); 4] = [
    (1293241, 1314336),
    (1293525, 1314337),
    (1293526, 1314338),
    (1293527, 1314335),
];

/// Summon Hawk's ranged attack power share in percent since push 114597.
pub(crate) const SUMMON_HAWK_SHARE_PERCENT_114597: f64 = 4.0;

/// Hunter's Mark's ranged Attack Power for every attacker (aura 127, the second effect) by rank
/// since push 114597: 15, 35, 60 and 90 (rank 4 was 143, "with lower ranks reduced
/// proportionately"; SpellEffect 680260, 691651, 691973 and 690991).
pub(crate) const HUNTERS_MARK_114597: [(i32, f64); 4] =
    [(1130, 15.0), (14323, 35.0), (14324, 60.0), (14325, 90.0)];

/// Trueshot Aura's ranged Attack Power (its first effect) by rank since push 114597: 15, 30, 45,
/// 65 and 90 (rank 5 was 100; SpellEffect 1323534, 1323538, 697417, 698474 and 697683).
pub(crate) const TRUESHOT_AURA_114597: [(i32, f64); 5] = [
    (1299346, 15.0),
    (1299348, 30.0),
    (19506, 45.0),
    (20905, 65.0),
    (20906, 90.0),
];

/// Lone Wolf's damage done while no pet is out since push 114597: 15% (was 20%), on both of
/// 415370's effects (SpellEffect 1085262, the damage aura, and 1242020).
pub(crate) const LONE_WOLF_PERCENT_114597: f64 = 15.0;

/// Volley's three ranks, which push 114597 puts in cooldown category 2521 ("Volley") with a 30 sec
/// category cooldown (SpellCategories 71055, 74356, 74656; SpellCooldowns 53390, 54871, 54981).
pub(crate) const VOLLEY_RANKS: [i32; 3] = [1510, 14294, 14295];
/// Volley's own cooldown category since push 114597.
pub(crate) const VOLLEY_CATEGORY_114597: i16 = 2521;
/// Volley's cooldown since push 114597.
pub(crate) const VOLLEY_COOLDOWN_MS_114597: i32 = 30_000;

/// Strider Kick (1317257) since push 114597: cooldown category 2, Aimed Shot's and Multi-Shot's
/// (SpellCategories 188627, was no category), with an 8 sec category cooldown beside its own 8 sec
/// (SpellCooldowns 101528, was 8 sec of its own only). A cast of any of the three puts the other
/// two on the caster's category cooldown: 8 sec after Strider Kick, 6 sec after Aimed Shot or
/// Multi-Shot.
pub(crate) const STRIDER_KICK_CATEGORY_114597: i16 = 2;
/// Strider Kick's category cooldown since push 114597.
pub(crate) const STRIDER_KICK_CATEGORY_COOLDOWN_MS_114597: i32 = 8_000;

/// The Rogue damage rows of live hotfix push 114623 (client 1.60.1.71309, 5 December 2026), the
/// Rogue part of Blizzard's "Class Tuning Incoming - December 4, 7": Eviscerate "increased by 11%",
/// Garrote and Rupture by 18%, Instant Poison by 20% and Deadly Poison by 35%, on every rank, as
/// (spell, SpellEffect, base points, points per Combo Point where the row states one). wago.tools
/// carries the push's rows for product wowf, and Wowhead's Forever tooltips state the same top
/// ranks (Eviscerate IX 120 and 189 a point, Garrote VI 109 a tick, Rupture VI 41 and 6 a point,
/// Deadly Poison V 31 a tick, Instant Poison VI 91 to 121).
pub(crate) const ROGUE_DAMAGE_ROWS_114623: [(i32, i32, f64, Option<f32>); 32] = [
    // Eviscerate ranks 1 to 9: 3, 7, 13, 20, 30, 44, 68, 96, 108 and 5, 11, 19, 31, 45, 71, 110,
    // 151, 170 a point before (rank 1's base stays 3).
    (2098, 679923, 3.0, Some(6.0)),
    (6760, 684898, 8.0, Some(12.0)),
    (6761, 685144, 14.0, Some(21.0)),
    (6762, 685146, 22.0, Some(34.0)),
    (8623, 686340, 33.0, Some(50.0)),
    (8624, 687549, 49.0, Some(79.0)),
    (11299, 689292, 75.0, Some(122.0)),
    (11300, 689090, 107.0, Some(168.0)),
    (31016, 705836, 120.0, Some(189.0)),
    // Garrote ranks 1 to 6, a tick: 24, 34, 47, 59, 74, 92 before.
    (703, 679355, 28.0, None),
    (8631, 686233, 40.0, None),
    (8632, 686321, 55.0, None),
    (8633, 687351, 70.0, None),
    (11289, 689763, 87.0, None),
    (11290, 689794, 109.0, None),
    // Rupture ranks 1 to 6, a tick: 5, 7, 11, 16, 22, 35 and 1.18, 1.78, 2.37, 2.96, 4.14, 4.73 a
    // point before.
    (1943, 681139, 6.0, Some(1.39)),
    (8639, 686338, 8.0, Some(2.1)),
    (8640, 686443, 13.0, Some(2.8)),
    (11273, 687807, 19.0, Some(3.49)),
    (11274, 687903, 26.0, Some(4.89)),
    (11275, 687822, 41.0, Some(5.58)),
    // Instant Poison ranks 1 to 6, the hit's average (the rows keep their spread): 15, 23, 33, 51,
    // 71, 88 before.
    (8680, 686460, 18.0, None),
    (8685, 686846, 28.0, None),
    (8689, 686683, 40.0, None),
    (11335, 689034, 61.0, None),
    (11336, 688714, 85.0, None),
    (11337, 688955, 106.0, None),
    // Deadly Poison ranks 1 to 5, a tick: 6, 9, 14, 18, 23 before.
    (2818, 680800, 8.0, None),
    (2819, 680165, 12.0, None),
    (11353, 689918, 19.0, None),
    (11354, 689744, 24.0, None),
    (25349, 701630, 31.0, None),
];

/// Mutilate's weapon share since push 114623: 100% (was 90% under the notes of 2 November, 75%
/// in the frozen rows). The push states it on the hand strikes of ranks 2 to 4 (SpellEffect
/// 1173799, 1173800, 1240652, 1240654, 1240658, 1240661); rank 1's strikes, which no Forever
/// rogue casts, take the same share, as the blue post says "Mutilate damage".
pub(crate) const MUTILATE_WEAPON_SHARE_114623: f64 = 100.0;

/// Mutilate's bonus against a poisoned target since push 114623: 50% (was 20%), the parent's
/// fourth effect on ranks 2 to 4, as (spell, SpellEffect).
pub(crate) const MUTILATE_POISON_BONUS_ROWS_114623: [(i32, i32); 3] =
    [(399956, 1240629), (1241582, 1240644), (1241584, 1240650)];
/// Mutilate's poisoned target bonus in percent since push 114623.
pub(crate) const MUTILATE_POISON_BONUS_PERCENT_114623: f64 = 50.0;

/// Hemorrhage (16511) since push 114623: 145% weapon damage (SpellEffect 1231002, was 100%),
/// 210% with a dagger (1231003, was 145%), and 40% more Rupture and Garrote damage from the
/// rogue on its target (693309, was 15%; the push adds Garrote's bit, 256, to that effect's mask,
/// which the notes of 2 November already gave Garrote under Forever's rules).
pub(crate) const HEMORRHAGE_114623: HemorrhageRow = HemorrhageRow {
    weapon_percent: 145.0,
    dagger_percent: 210.0,
    bleed_bonus_percent: 40.0,
};

/// See [`HEMORRHAGE_114623`].
pub(crate) struct HemorrhageRow {
    pub(crate) weapon_percent: f64,
    pub(crate) dagger_percent: f64,
    pub(crate) bleed_bonus_percent: f64,
}

/// Death Mark's cap since push 114623: "increased by 50%". The push rewrites the tooltip's
/// variable `$coup` (SpellDescriptionVariables 1021) from Coup de Grace's factor to that factor
/// times 1.5, and `$coup` multiplies only the cap; the stored share (`$ratio`, 12) is unchanged.
pub(crate) const DEATH_MARK_CAP_MULTIPLIER_114623: f64 = 1.5;

/// Boot Knife since push 114623: when it triggers, Shank's 1329285 also leaves a buff that takes
/// 10 Energy off the next finishing move (its new third effect, SpellEffect 1377290: a flat cost
/// modifier of -10 on the finishers' mask, Eviscerate, Slice and Dice, Expose Armor, Rupture,
/// Kidney Shot and Death Mark), with one charge (SpellAuraOptions 249545) for 10 sec (SpellMisc
/// 874523, duration index 1). The talent states the same -10 (1377291), and Wowhead's Forever
/// tooltips read "Energy cost of next Finishing Move reduced by 10" and "10 seconds remaining".
pub(crate) const BOOT_KNIFE_FINISHER_COST_114623: i32 = 10;
/// How long Boot Knife's finisher discount lasts since push 114623, in milliseconds.
pub(crate) const BOOT_KNIFE_DURATION_MS_114623: i32 = 10_000;

/// The attack power shares of the Rogue's spells since push 114623. A share is server side, so
/// no client row states it: these are what level 60 rogues' hits read in Forever combat logs
/// from 05:15 UTC on 5 December 2026 (Warcraft Logs zone 3000; non-crit, unresisted hits before
/// armor, the talents on each spell divided out, at the character sheet's attack power). The
/// push raised each share with its spell's base damage; the counts, and the same rogues'
/// readings before the push, are in `docs/mechanics.md`.
///
/// Eviscerate, a Combo Point: 0.0325 (0.0319 to 0.0332 on 118 rogues; 0.0288 before).
pub(crate) const EVISCERATE_ATTACK_POWER_PER_POINT_114623: f64 = 0.0325;
/// Garrote, a tick: 0.0347 (0.0341 to 0.0349 on 97 rogues; 0.0286 before).
pub(crate) const GARROTE_ATTACK_POWER_SHARE_114623: f64 = 0.0347;
/// Rupture, a tick by Combo Points: 0.034 at 3 to 5 points (0.0328 to 0.0344 on 18 rogues), and
/// the same 0.034 / 0.03 on the one and two point steps, which too few rogues cast to count.
pub(crate) const RUPTURE_ATTACK_POWER_SHARES_114623: [f64; 6] =
    [0.0, 0.0113, 0.0227, 0.034, 0.034, 0.034];
/// Instant Poison: 0.011 (0.0105 to 0.0114 on 105 rogues; 0.0089 before).
pub(crate) const INSTANT_POISON_ATTACK_POWER_SHARE_114623: f64 = 0.011;
/// Deadly Poison, a tick and stack: 0.0118 (0.0116 to 0.0120 on 52 rogues; 0.0087 before).
pub(crate) const DEADLY_POISON_ATTACK_POWER_SHARE_114623: f64 = 0.0118;

/// Shadow Weaving's Shadow damage a stack since push 114623: 3% (SpellEffect 692763 of 15258, was
/// 2), "increases the Priest's Shadow damage by 3% per stack (was 2% per stack)".
pub(crate) const SHADOW_WEAVING_PERCENT_114623: f64 = 3.0;

/// Lightning Mastery's (16166) cooldown since push 114623: 2 min (SpellCooldowns 55129, was 3
/// min). Wowhead's Forever tooltip reads "2 min cooldown".
pub(crate) const LIGHTNING_MASTERY_COOLDOWN_MS_114623: i32 = 120_000;

/// Call of Thunder's (16120) new second effect since push 114623, SpellEffect 1377281: a percent
/// cost modifier of -50 on Lightning Bolt and Chain Lightning (mask word 0, 3). Wowhead's Forever
/// tooltip reads "reduces their Mana cost by 50%".
pub(crate) const CALL_OF_THUNDER_COST_PERCENT_114623: f64 = -50.0;

/// Maelstrom Weapon's (408498) spell hit chance by rank since push 114623: its new fourth effect
/// (SpellEffect 1377255, A_MOD_SPELL_HIT_CHANCE), TraitDefinition 134202's curve 129214.
pub(crate) const MAELSTROM_SPELL_HIT_114623: [f64; 5] = [1.0, 3.0, 5.0, 7.0, 9.0];

/// Lightning Bolt's damage a Maelstrom Weapon stack by rank since push 114623: the talent's new
/// fifth effect (1377256, curve 129216), which the buff (408505) carries as its new third effect
/// (1377257, a percent damage modifier on Lightning Bolt's mask). Wowhead's Forever tooltips read
/// "increase its damage by 15%" at rank 5.
pub(crate) const MAELSTROM_BOLT_DAMAGE_114623: [f64; 5] = [3.0, 6.0, 9.0, 12.0, 15.0];

/// Penance's heal bolt by rank since live hotfix push 115007 (client 1.60.1.71427), the Priest
/// part of Blizzard's hotfixes of 15 December 2026: "Base points of healing from this spell have
/// been increased by 100%", as (spell, SpellEffect, base points): 126, 200, 268 and 425 before.
/// The points per level, the coefficient and the damage bolts are unchanged.
pub(crate) const PENANCE_HEAL_ROWS_115007: [(i32, i32, f64); 4] = [
    (402_289, 1_048_638, 252.0),
    (1_240_723, 1_239_259, 400.0),
    (1_240_724, 1_239_260, 536.0),
    (1_316_991, 1_350_036, 850.0),
];

/// Soul Warding's cut to Power Word: Shield's mana cost in percent since the same push: 60 (was
/// 15). Its 4 seconds off the cooldown are unchanged.
pub(crate) const SOUL_WARDING_COST_PERCENT_115007: f64 = -60.0;

/// Every Lacerate rank's weapon share a stack since live hotfix push 114696 (client 1.60.1.71309,
/// 5 December 2026), the Druid part of Blizzard's "Class Tuning Incoming - December 4, 7": 20%
/// (was 10%), as (spell, SpellEffect). Ranks 1 and 2 are push 113531's rows the build adds.
/// Wowhead's Forever tooltips read "plus 20% weapon damage per existing application".
pub(crate) const LACERATE_WEAPON_SHARE_ROWS_114696: [(i32, i32); 5] = [
    (1_328_617, 1_367_721),
    (1_328_616, 1_367_719),
    (414_644, 1_083_927),
    (1_235_826, 1_231_460),
    (1_235_827, 1_231_462),
];
/// Lacerate's weapon share a stack in percent since push 114696.
pub(crate) const LACERATE_WEAPON_SHARE_PERCENT_114696: f64 = 20.0;

/// The Seal of Fury damage rows of push 114696, the Paladin part of the same post: "Damage from
/// Seal of Fury, Judgement of Fury, and Holy Shield reduced by approximately 18%". Each rank's
/// melee proc, as (spell, SpellEffect, base points): 6, 9, 14, 19, 25, 32 and 35 before. The
/// spell power coefficient is [`SEAL_OF_FURY_COEFFICIENT_114696`] on every rank. Wowhead's
/// Forever tooltips read "an additional 11 Holy damage" (rank 3) and 29 (rank 7).
pub(crate) const SEAL_OF_FURY_PROC_ROWS_114696: [(i32, i32, f64); 7] = [
    (1_311_647, 1_342_090, 5.0),
    (1_311_654, 1_342_102, 7.0),
    (20231, 697_987, 11.0),
    (20415, 698_046, 16.0),
    (20416, 698_189, 21.0),
    (20417, 698_190, 26.0),
    (20418, 698_100, 29.0),
];
/// Seal of Fury's proc coefficient since push 114696 (0.10 before).
pub(crate) const SEAL_OF_FURY_COEFFICIENT_114696: f32 = 0.082;

/// Judgement of Fury's rows of push 114696, as (spell, SpellEffect, base points, points per
/// level): 23, 36.9, 54, 74, 96, 123 and 153 with 1.71, 2.16, 2.52, 2.79, 3.42, 3.69 and 3.69 a
/// level before. The variance is unchanged. Wowhead's Forever Seal of Fury tooltips read 54 to 59
/// at rank 3's level 31 and 138 to 149 at rank 7's level 64.
pub(crate) const JUDGEMENT_OF_FURY_ROWS_114696: [(i32, i32, f64, f32); 7] = [
    (1_311_650, 1_342_095, 19.0, 1.4),
    (1_311_655, 1_342_103, 30.0, 1.77),
    (20183, 698_124, 44.0, 2.07),
    (20411, 698_084, 61.0, 2.29),
    (20412, 699_059, 79.0, 2.8),
    (20413, 699_060, 101.0, 3.03),
    (20414, 698_155, 125.0, 3.03),
];
/// Judgement of Fury's coefficient since push 114696 (0.429 before).
pub(crate) const JUDGEMENT_OF_FURY_COEFFICIENT_114696: f32 = 0.352;

/// Each Seal of Fury rank's absorb share since push 114696, as (spell, SpellEffect): its second
/// effect, 100% of the Holy damage dealt (was 50%). Wowhead's Forever tooltips read "an absorb
/// shield equal to 100% of the Holy damage dealt".
pub(crate) const SEAL_OF_FURY_SHIELD_ROWS_114696: [(i32, i32); 7] = [
    (1_311_649, 1_342_093),
    (1_311_656, 1_342_107),
    (20163, 1_340_834),
    (20419, 1_340_937),
    (20421, 1_340_976),
    (20422, 1_340_950),
    (20423, 1_340_945),
];
/// Seal of Fury's absorb share in percent since push 114696.
pub(crate) const SEAL_OF_FURY_SHIELD_PERCENT_114696: f64 = 100.0;

fn build() -> HashMap<i32, &'static Spell> {
    let mut rows: HashMap<i32, Spell> = HashMap::new();
    let mut patch = |id: i32, change: &dyn Fn(&mut Spell)| {
        let row = rows.entry(id).or_insert_with(|| must_find(id).clone());
        change(row);
    };

    // Mage (push 113531).
    // Ice Lance: the bonus against Frozen targets (effect 2, a dummy) 200% to 300%, and an 8 sec
    // cooldown on category 19, which Fire Blast shares. Rank 1 (1312002) had the cooldown
    // already.
    for id in ICE_LANCE_RANKS {
        patch(id, &|row| {
            row.category = FIRE_BLAST_CATEGORY;
            row.category_cooldown_ms = 8000;
            row.effects[1].base_points = 300.0;
        });
    }
    // Winter's Chill: Cone of Cold damage taken a stack, SpellEffect 688253, 5% to 20%.
    patch(12579, &|row| effect(row, 688253).base_points = 20.0);
    // Arcane Blast's buff: 12% of Intellect as spell damage a stack (1045737, was 15), Arcane
    // Blast's cost 100% more a stack (1045738, was 175), and 18 sec (was 15).
    patch(400573, &|row| {
        row.duration_ms = 18000;
        effect(row, 1045737).base_points = 12.0;
        effect(row, 1045738).base_points = 100.0;
    });
    // Ice Barrier, every rank: Frost damage while shielded 3% to 5% (hit and periodic).
    for id in [11426, 13031, 13032, 13033] {
        patch(id, &|row| {
            for effect in &mut row.effects {
                if effect.aura == dbcenums::A_ADD_PCT_MODIFIER {
                    effect.base_points = 5.0;
                }
            }
        });
    }
    // Frigid Power: 3% to 15% (SpellEffect 1365007 and 1365008).
    patch(1326891, &|row| {
        effect(row, 1365007).base_points = 15.0;
        effect(row, 1365008).base_points = 15.0;
    });
    // Arctic Reach: the range effect (694455) covers Ice Lance too, the first mask word 160 to 131232.
    patch(16757, &|row| {
        effect(row, 694455).class_flags.mask[0] = 131_232
    });

    // Druid (push 113531).
    // Primal Bite: rank 4 (1238073) is gone, and rank 3 (1238070) is the level 60 rank with
    // rank 4's 77 flat damage (SpellEffect 1235073, was 59 at level 48).
    patch(1238070, &|row| {
        let level_60 = must_find(1238073);
        row.spell_level = level_60.spell_level;
        row.base_level = level_60.base_level;
        for (effect, top) in row.effects.iter_mut().zip(&level_60.effects) {
            effect.base_points = top.base_points;
            effect.spell_level = top.spell_level;
        }
    });
    // Primal Bite ranks 1 and 2 under the same push, as the live client's rows state them
    // (client 70959): levels 40 and 50 (the frozen rows state 25 and 36) and 42 and 62 flat
    // damage (SpellEffect 1071863 and 1235070, were 26 and 38). A levelling bear casts the rank
    // it has trained (`druid::bear::primal_bite_rank`).
    for (id, effect_id, level, points) in [
        (407_995, 1_071_863, 40, 42.0),
        (1_238_069, 1_235_070, 50, 62.0),
    ] {
        patch(id, &|row| {
            row.spell_level = level;
            row.base_level = level;
            for effect in &mut row.effects {
                effect.spell_level = level;
            }
            effect(row, effect_id).base_points = points;
        });
    }
    // Shifting Power: 16 sec cooldown to 8.
    patch(1322605, &|row| row.cooldown_ms = 8000);
    // Wild Growth, every rank: instant to a 3 sec cast.
    for id in [408120, 1238214, 1238215] {
        patch(id, &|row| row.cast_time_ms = 3000);
    }
    for (spell, id, coefficient) in WILD_GROWTH_TICK_COEFFICIENTS_113718 {
        patch(spell, &|row| effect(row, id).sp_coef = coefficient);
    }
    // Naturalist: the cast time effect (695065) covers Healing Touch and Wild Growth, the second mask
    // word 33554432 to 67108864. Its damage curve doubles (spell_data in the druid's preparation).
    patch(17069, &|row| {
        effect(row, 695065).class_flags.mask[1] = 67_108_864
    });

    // Hunter (push 113554): Freezing Trap, every rank, and Frost Trap leave category 2183.
    for id in [1499, 14310, 14311, 13809] {
        patch(id, &|row| row.category = FIRE_TRAP_CATEGORY);
    }

    // Hunter (live hotfix cache of 3 November, development notes of 2 November): every rank of
    // Aimed Shot (about 110% more bonus damage), Arcane Shot (about 30% more), Serpent Sting
    // (about 20% more a tick), Sniper Shot (twice the bonus damage) and Aspect of the Hawk ranks
    // 1 to 6. The old values are 70707's, which the frozen data shares for these rows.
    for (spell, id, points) in HUNTER_SHOTS_20261103 {
        patch(spell, &|row| effect(row, id).base_points = points);
    }

    // Hunter (live hotfix push 114597, the class tuning of 4 December 2026): Arcane Shot and
    // Summon Hawk damage, Summon Hawk's attack power share, Lone Wolf 15%, Volley's 30 sec
    // cooldown and Strider Kick in Aimed Shot's and Multi-Shot's cooldown category. Arcane Shot's
    // rows replace the 3 November values above. Hunter's Mark and Trueshot Aura are buff amounts
    // (`buffs::forever_amounts`).
    for (spell, id, points) in HUNTER_DAMAGE_ROWS_114597 {
        patch(spell, &|row| effect(row, id).base_points = points);
    }
    for (spell, id) in SUMMON_HAWK_SHARE_ROWS_114597 {
        patch(spell, &|row| {
            effect(row, id).base_points = SUMMON_HAWK_SHARE_PERCENT_114597
        });
    }
    patch(415370, &|row| {
        effect(row, 1085262).base_points = LONE_WOLF_PERCENT_114597;
        effect(row, 1242020).base_points = LONE_WOLF_PERCENT_114597;
    });
    for id in VOLLEY_RANKS {
        patch(id, &|row| {
            row.category = VOLLEY_CATEGORY_114597;
            row.category_cooldown_ms = VOLLEY_COOLDOWN_MS_114597;
        });
    }
    patch(1317257, &|row| {
        row.category = STRIDER_KICK_CATEGORY_114597;
        row.category_cooldown_ms = STRIDER_KICK_CATEGORY_COOLDOWN_MS_114597;
    });

    // Druid (the live client of 4 November, which carries the notes of 2 November): every Starfire
    // rank's base damage and damage per level ("about 40%" more), Rip, Rake and Ferocious Bite.
    // The attack power shares no row states stay with the druid's preparation.
    for (id, base_points, ppl) in STARFIRE_LIVE_20261104 {
        patch(id, &|row| {
            let damage = &mut row.effects[0];
            damage.base_points = base_points;
            damage.ppl = ppl;
        });
    }
    patch(9896, &|row| {
        let tick = effect(row, 688085);
        tick.base_points = RIP_LIVE_20261104.0;
        tick.points_per_resource = RIP_LIVE_20261104.1;
    });
    patch(9904, &|row| {
        effect(row, 687442).base_points = RAKE_LIVE_20261104.0;
        effect(row, 687443).base_points = RAKE_LIVE_20261104.1;
    });
    patch(31018, &|row| {
        let bite = FEROCIOUS_BITE_LIVE_20261104;
        let roll = effect(row, 705079);
        roll.base_points = bite.base_points;
        roll.variance = bite.spread / bite.base_points;
        roll.points_per_resource = bite.points_per_combo_point;
        effect(row, 1277241).base_points = bite.energy_dummy;
    });
    patch(22829, &|row| {
        let bite = FEROCIOUS_BITE_IV_LIVE_20261203;
        let roll = effect(row, 699984);
        roll.base_points = bite.base_points;
        roll.variance = bite.spread / bite.base_points;
        roll.points_per_resource = bite.points_per_combo_point;
        effect(row, 1277239).base_points = bite.energy_dummy;
    });

    // Warrior (notes of 2 November): Defensive Stance's threat bonus 30% to 80% (Defensive Stance
    // Passive, SpellEffect 686475), and Slam's 18 sec cooldown to 15 on every rank.
    patch(7376, &|row| effect(row, 686475).base_points = 80.0);
    for id in SLAM_RANKS {
        patch(id, &|row| row.category_cooldown_ms = 15000);
    }
    // Warlock: Wrack's tick as the live rows have it since the class tuning of 11 November 2026
    // (Wowhead's Forever spell page and tooltip that morning): 25.2 a second at its level 40
    // growing 1.75 a level to 60.2 at 60 (60 once floored, as the tooltip reads), with 0.2002 of
    // spell power. The notes of 2 November
    // had made it 36 growing 2.5 a level to 86, with 0.286; the frozen row is 36 at every level
    // with 0.143.
    patch(1316697, &|row| {
        let tick = effect(row, 1349556);
        tick.base_points = WRACK_TICK_20261111.0;
        tick.ppl = WRACK_TICK_20261111.1;
        tick.sp_coef = WRACK_TICK_20261111.2;
    });
    // Shaman: the notes of 2 November cut Stormstrike's cooldown from 8 sec to 6; the hotfixes
    // of 10 November 2026 put it back to 8 ("cooldown increased to 8 seconds (was 6 seconds)"),
    // the frozen row's, so no patch.
    // Rogue (notes of 2 November): Mutilate deals 90% weapon damage with each hand (was 75%), and
    // Flawless Execution takes 15 Energy off Eviscerate (was 10). The client has no rows for
    // either yet.
    for id in MUTILATE_HIT_RANKS {
        patch(id, &|row| {
            for effect in &mut row.effects {
                if effect.effect_type == dbcenums::E_WEAPON_PERCENT_DAMAGE {
                    effect.base_points = MUTILATE_WEAPON_SHARE_20261102;
                }
            }
        });
    }
    patch(1310711, &|row| {
        effect(row, 1340441).base_points = FLAWLESS_EXECUTION_COST_20261102
    });

    // Rogue (live hotfix push 114623, the class tuning of 4 December 2026): Eviscerate, Garrote,
    // Rupture and both poisons on every rank, Mutilate's weapon share (replacing the 90% of the
    // notes of 2 November above) and poisoned target bonus, and Hemorrhage's weapon shares and
    // bleed bonus. Death Mark's cap and Boot Knife's discount are the Rogue's preparation.
    for (spell, id, points, per_point) in ROGUE_DAMAGE_ROWS_114623 {
        patch(spell, &|row| {
            let effect = effect(row, id);
            effect.base_points = points;
            if let Some(per_point) = per_point {
                effect.points_per_resource = per_point;
            }
        });
    }
    for id in MUTILATE_HIT_RANKS {
        patch(id, &|row| {
            for effect in &mut row.effects {
                if effect.effect_type == dbcenums::E_WEAPON_PERCENT_DAMAGE {
                    effect.base_points = MUTILATE_WEAPON_SHARE_114623;
                }
            }
        });
    }
    for (spell, id) in MUTILATE_POISON_BONUS_ROWS_114623 {
        patch(spell, &|row| {
            effect(row, id).base_points = MUTILATE_POISON_BONUS_PERCENT_114623
        });
    }
    patch(16511, &|row| {
        let hemorrhage = HEMORRHAGE_114623;
        effect(row, 1231002).base_points = hemorrhage.weapon_percent;
        effect(row, 1231003).base_points = hemorrhage.dagger_percent;
        let bleeds = effect(row, 693309);
        bleeds.base_points = hemorrhage.bleed_bonus_percent;
        bleeds.class_flags.mask[0] |= 256;
    });

    // Priest and Shaman (the same push): Shadow Weaving's stack and Lightning Mastery's
    // cooldown. Improved Mind Flay's curve is in `TALENT_CURVES_20261102`; Call of Thunder's
    // cost cut and Maelstrom Weapon's new effects are the Shaman's preparation.
    patch(15258, &|row| {
        effect(row, 692763).base_points = SHADOW_WEAVING_PERCENT_114623
    });
    patch(16166, &|row| {
        row.cooldown_ms = LIGHTNING_MASTERY_COOLDOWN_MS_114623
    });

    // Priest (live hotfix push 115007, the hotfixes of 15 December 2026): Penance's heal and Soul
    // Warding's cost cut. Power Infusion's third and fourth effects, its own copy on the priest,
    // are the priest's cast (`priest::talents::power_infusion`).
    for (spell, id, points) in PENANCE_HEAL_ROWS_115007 {
        patch(spell, &|row| effect(row, id).base_points = points);
    }
    patch(402_000, &|row| {
        effect(row, 1_048_188).base_points = SOUL_WARDING_COST_PERCENT_115007
    });

    // Paladin (live hotfix push 114696, the class tuning of 4 December 2026): Seal of Fury's
    // proc and Judgement of Fury on every rank, and the seal's absorb share. Holy Shield, Holy
    // Shock, Oath of Light and Righteous Fury are the Paladin's (`paladin::hotfix_113554`).
    for (spell, id, points) in SEAL_OF_FURY_PROC_ROWS_114696 {
        patch(spell, &|row| {
            let damage = effect(row, id);
            damage.base_points = points;
            damage.sp_coef = f64::from(SEAL_OF_FURY_COEFFICIENT_114696);
        });
    }
    for (spell, id, points, per_level) in JUDGEMENT_OF_FURY_ROWS_114696 {
        patch(spell, &|row| {
            let damage = effect(row, id);
            damage.base_points = points;
            damage.ppl = f64::from(per_level);
            damage.sp_coef = f64::from(JUDGEMENT_OF_FURY_COEFFICIENT_114696);
        });
    }
    for (spell, id) in SEAL_OF_FURY_SHIELD_ROWS_114696 {
        patch(spell, &|row| {
            effect(row, id).base_points = SEAL_OF_FURY_SHIELD_PERCENT_114696
        });
    }

    // Shaman (notes of 2 November, rows as Wowhead states them on 4 November): Lightning Bolt,
    // Chain Lightning and the shocks, then Lightning Overload's copies at half of their primary,
    // then Chain Lightning's cast time and coefficient from the notes and its mana from the live
    // tooltips.
    for &(spell, id, base, per_level) in SHAMAN_ROWS_20261104 {
        patch(spell, &|row| {
            let effect = effect(row, id);
            effect.base_points = base;
            if let Some(per_level) = per_level {
                effect.ppl = per_level;
            }
        });
    }
    for (spell, id, parent) in SHAMAN_OVERLOAD_COPIES {
        let &(_, _, base, per_level) = SHAMAN_ROWS_20261104
            .iter()
            .find(|row| row.0 == parent)
            .expect("every overload copy has a primary row");
        patch(spell, &|row| {
            let effect = effect(row, id);
            effect.base_points = base / 2.0;
            effect.ppl = per_level.expect("a primary row states its level scaling") / 2.0;
        });
    }
    for (spell, id, coefficient) in CHAIN_LIGHTNING_COEFFICIENTS_20261102 {
        patch(spell, &|row| effect(row, id).sp_coef = coefficient);
    }
    for (spell, cost) in CHAIN_LIGHTNING_COSTS_LIVE_20261106 {
        patch(spell, &|row| {
            row.cast_time_ms = CHAIN_LIGHTNING_CAST_MS_20261102;
            row.powers[0].cost = cost;
        });
    }

    // December 15: the new initial tick uses the periodic effect, never the original
    // direct heal. Keep November's costs and effect positions.
    for (id, cost) in RIPTIDE_COSTS_20261104 {
        patch(id, &|row| {
            row.powers[0].cost = cost;
            row.category_cooldown_ms = RIPTIDE_COOLDOWN_MS_20261215;
            row.effects[1].sp_coef = 0.20;
            row.effects[2].base_points = 50.0;
            row.effects[0].effect_type = dbcenums::E_DUMMY;
        });
    }

    // Lacerate's two low ranks under push 113531, which the frozen store lacks (client 70959):
    // the talent's own rank (1328617, level 25) and rank 2 (1328616, level 34) tick 4 and 6 a
    // stack every 3 sec (SpellEffect 1367720 and 1367718), against 414644's 10 at 42. Cost,
    // duration, attributes and the 10% weapon share a stack (1367721, 1367719) are 414644's.
    for (id, effect_ids, level, tick, rank) in [
        (1_328_617, [1_367_720, 1_367_721], 25, 4.0, "Rank 1"),
        (1_328_616, [1_367_718, 1_367_719], 34, 6.0, "Rank 2"),
    ] {
        let mut row = must_find(LACERATE_FIRST_FROZEN_RANK).clone();
        row.id = id;
        row.rank = rank.to_string();
        row.spell_level = level;
        row.base_level = level;
        for (effect, effect_id) in row.effects.iter_mut().zip(effect_ids) {
            effect.id = effect_id;
            effect.spell_id = id;
            effect.spell_level = level;
        }
        row.effects[0].base_points = tick;
        rows.insert(id, row);
    }
    // Druid (live hotfix push 114696): every Lacerate rank's weapon share a stack, the two low
    // ranks above included.
    for (spell, id) in LACERATE_WEAPON_SHARE_ROWS_114696 {
        let row = rows
            .entry(spell)
            .or_insert_with(|| must_find(spell).clone());
        effect(row, id).base_points = LACERATE_WEAPON_SHARE_PERCENT_114696;
    }

    // The lower ranks of the hotfixes of 11 December 2026 (push 114997).
    for (spell, id, points, per_level) in LOWER_RANKS_114997 {
        let row = rows
            .entry(spell)
            .or_insert_with(|| must_find(spell).clone());
        let effect = effect(row, id);
        effect.base_points = points;
        if let Some(per_level) = per_level {
            effect.ppl = f64::from(per_level);
        }
    }

    // The item absorbs of the hotfixes of 8 December 2026.
    for (spell, id, points) in ITEM_ABSORBS_20261208 {
        let row = rows
            .entry(spell)
            .or_insert_with(|| must_find(spell).clone());
        effect(row, id).base_points = points;
    }

    rows.into_iter()
        .map(|(id, row)| (id, &*Box::leak(Box::new(row))))
        .collect()
}

/// The frozen store's first Lacerate rank (level 42), which push 113531's two low ranks copy.
const LACERATE_FIRST_FROZEN_RANK: i32 = 414_644;

/// The effect with this SpellEffect ID. Panics when the row has none: the patch names a row the
/// frozen data does not have.
fn effect(row: &mut Spell, id: i32) -> &mut Effect {
    let spell = row.id;
    row.effects
        .iter_mut()
        .find(|effect| effect.id == id)
        .unwrap_or_else(|| panic!("spell {spell} has no SpellEffect {id}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each item absorb of the hotfixes of 8 December 2026 is 25% more than the frozen row, to
    /// the point the client rounds to, and the Go reference keeps the frozen row.
    #[test]
    fn the_item_absorbs_of_8_december_are_a_quarter_more() {
        for (spell, id, points) in ITEM_ABSORBS_20261208 {
            let points_of = |row: &Spell| {
                row.effects
                    .iter()
                    .find(|effect| effect.id == id)
                    .unwrap()
                    .base_points
            };
            let frozen = points_of(must_find(spell));
            assert!(
                (points - frozen * 1.25).abs() <= 0.5 + 1e-9,
                "spell {spell}: {points} against {frozen} x 1.25"
            );
            assert_eq!(points_of(row(Rules::Forever, spell)), points);
            assert_eq!(points_of(row(Rules::GoReference, spell)), frozen);
            assert_eq!(row(Rules::Forever, spell).absorb_effect().id, id);
        }
    }

    /// Each lower rank of the hotfixes of 11 December 2026 is the post's percentage of the frozen
    /// row to within half a percent (the push rounds: Fire Ward rank 2 is 369, as Frost Ward rank
    /// 2, where 30% of 285 is 370.5), and the top ranks the post leaves alone keep the frozen row.
    #[test]
    fn the_lower_ranks_of_11_december_follow_the_post() {
        // (spell, the post's increase in percent).
        let post = [
            (17, 30.0),
            (592, 30.0),
            (600, 30.0),
            (3747, 30.0),
            (6065, 30.0),
            (6066, 30.0),
            (10898, 20.0),
            (10899, 15.0),
            (10900, 7.0),
            (11426, 20.0),
            (13031, 20.0),
            (13032, 10.0),
            (1463, 20.0),
            (8494, 20.0),
            (8495, 20.0),
            (10191, 20.0),
            (10192, 8.0),
            (543, 30.0),
            (8457, 30.0),
            (8458, 30.0),
            (10223, 15.0),
            (6143, 30.0),
            (8461, 30.0),
            (8462, 30.0),
            (10177, 15.0),
            (689, 20.0),
            (699, 20.0),
            (709, 20.0),
            (7651, 20.0),
            (11699, 9.0),
        ];
        assert_eq!(post.len(), LOWER_RANKS_114997.len());
        for (spell, id, points, _) in LOWER_RANKS_114997 {
            let percent = post.iter().find(|row| row.0 == spell).unwrap().1;
            let frozen = must_find(spell)
                .effects
                .iter()
                .find(|effect| effect.id == id)
                .unwrap()
                .base_points;
            let expected = frozen * (1.0 + percent / 100.0);
            assert!(
                (points - expected).abs() <= (0.005 * expected).max(0.5) + 1e-9,
                "spell {spell}: {points} against {frozen} x {percent}%"
            );
            let live = row(Rules::Forever, spell)
                .effects
                .iter()
                .find(|effect| effect.id == id)
                .unwrap()
                .base_points;
            assert_eq!(live, points, "spell {spell}");
            assert_eq!(
                row(Rules::GoReference, spell)
                    .effects
                    .iter()
                    .find(|effect| effect.id == id)
                    .unwrap()
                    .base_points,
                frozen,
                "spell {spell}"
            );
        }
        // Power Word: Shield rank 8 at its level 53 cap: 680 + 5 x 3.9, floored.
        assert_eq!(row(Rules::Forever, 10899).effects[0].average(60), 699.0);
        // The top ranks keep the frozen rows: Power Word: Shield 10, Ice Barrier 4, Drain Life 6.
        assert!(hotfixed(10901).is_none());
        assert!(hotfixed(11700).is_none());
        assert_eq!(
            row(Rules::Forever, 13033).effects[0].base_points,
            must_find(13033).effects[0].base_points
        );
    }

    #[test]
    fn every_patch_finds_its_row() {
        for id in ICE_LANCE_RANKS {
            let row = hotfixed(id).unwrap();
            assert_eq!(row.effects[1].base_points, 300.0);
            assert_eq!((row.category, row.category_cooldown_ms), (19, 8000));
        }
        assert_eq!(hotfixed(12579).unwrap().effects[0].base_points, 20.0);
        let primal_bite = hotfixed(1238070).unwrap();
        assert_eq!(primal_bite.effects[0].base_points, 77.0);
        assert_eq!(primal_bite.spell_level, 60);
        assert_eq!(hotfixed(1322605).unwrap().cooldown_ms, 8000);
        assert!(hotfixed(25306).is_none());
        for (spell, id, points) in HUNTER_SHOTS_20261103 {
            // Arcane Shot's rows moved again with push 114597 (`hunter_rows_114597`).
            if HUNTER_DAMAGE_ROWS_114597.iter().any(|row| row.1 == id) {
                continue;
            }
            let row = hotfixed(spell).unwrap();
            let effect = row.effects.iter().find(|effect| effect.id == id).unwrap();
            assert_eq!(effect.base_points, points, "spell {spell}");
        }
        let wrack = row(Rules::Forever, 1316697);
        assert_eq!(wrack.effects[0].average(60), 60.0);
        assert_eq!(wrack.effects[0].average(40), 25.0);
        assert_eq!(must_find(1316697).effects[0].average(60), 36.0);
        assert!((wrack.effects[0].sp_coef - 0.2002).abs() < 1e-6);
        let stance = hotfixed(7376).unwrap();
        let threat = stance
            .effects
            .iter()
            .find(|effect| effect.id == 686475)
            .unwrap();
        assert_eq!(threat.base_points, 80.0);
        for id in SLAM_RANKS {
            assert_eq!(hotfixed(id).unwrap().category_cooldown_ms, 15000);
        }
        // Stormstrike: back on the frozen row's 8 sec since the hotfixes of 10 November 2026.
        assert!(hotfixed(17364).is_none());
        assert_eq!(must_find(17364).cooldown_ms, 8000);
        for id in MUTILATE_HIT_RANKS {
            let weapon = hotfixed(id).unwrap().effect_n(2);
            assert_eq!(
                weapon.effect_type,
                dbcenums::E_WEAPON_PERCENT_DAMAGE,
                "{id}"
            );
            assert_eq!(weapon.base_points, MUTILATE_WEAPON_SHARE_114623, "{id}");
            assert_eq!(must_find(id).effect_n(2).base_points, 75.0, "{id}");
            // The flat damage the hit adds is the frozen row's, scaled by the share.
            assert_eq!(
                hotfixed(id).unwrap().effect_n(1).base_points,
                must_find(id).effect_n(1).base_points,
                "{id}"
            );
        }
        let flawless = hotfixed(1310711).unwrap();
        assert_eq!(flawless.effects[0].base_points, -15.0);
        assert_eq!(must_find(1310711).effects[0].base_points, -10.0);
        for (id, mana) in RIPTIDE_COSTS_20261104 {
            let riptide = hotfixed(id).unwrap();
            assert_eq!(riptide.powers[0].cost, mana, "{id}");
            assert_eq!(riptide.category_cooldown_ms, 8000, "{id}");
            // The heal effect is gone and the heal over time and the Chain Heal bonus keep their
            // places.
            assert!(riptide.heal_effect().is_nil(), "{id}");
            assert_eq!(riptide.effects[1].aura, dbcenums::A_PERIODIC_HEAL, "{id}");
            assert_eq!(riptide.effects[1].sp_coef, 0.20);
            assert_eq!(riptide.effects[2].base_points, 50.0, "{id}");
            assert_eq!(must_find(id).category_cooldown_ms, 6000, "{id}");
            assert!(!must_find(id).heal_effect().is_nil(), "{id}");
        }
        for id in [1310911, 1311590, 1311595] {
            assert_eq!(must_find(id).max_range, 20.0, "{id}");
        }
        assert_eq!(LIGHTS_VIGIL_RANGE_LIVE_20261106, 40.0);
        assert_eq!(must_find(1239243).powers[0].cost, 385);
        for (id, base_points, ppl) in STARFIRE_LIVE_20261104 {
            let starfire = hotfixed(id).unwrap();
            assert_eq!(starfire.effects[0].base_points, base_points, "{id}");
            assert_eq!(starfire.effects[0].ppl as f32, ppl as f32, "{id}");
            assert_ne!(must_find(id).effects[0].base_points, base_points, "{id}");
        }
        assert_eq!(hotfixed(9896).unwrap().effect_n(1).base_points, 19.0);
        assert_eq!(must_find(9896).effect_n(1).base_points, 15.0);
        assert_eq!(hotfixed(9904).unwrap().effect_n(1).base_points, 76.0);
        assert_eq!(hotfixed(9904).unwrap().effect_n(2).base_points, 42.0);
        assert_eq!(hotfixed(31018).unwrap().effect_n(1).base_points, 102.0);
        assert_eq!(hotfixed(31018).unwrap().effect_n(2).base_points, 330.0);
        // Rank 4's tooltip on 3 December 2026: 215 to 279 at one combo point, 160 more a point.
        let bite4 = hotfixed(22829).unwrap();
        let roll = bite4.effect_n(1);
        let (low, high) = (
            roll.base_points * (1.0 - roll.variance / 2.0),
            roll.base_points * (1.0 + roll.variance / 2.0),
        );
        assert_eq!(
            ((low + 160.0).round(), (high + 160.0).round()),
            (215.0, 279.0)
        );
        assert_eq!(roll.points_per_resource, 160.0);
        assert_eq!(bite4.effect_n(2).base_points, 310.0);
    }

    /// Starfire's rows reproduce Wowhead's live tooltips of 4 November, which show each rank at its
    /// level cap: the average is the tooltip's middle and the spread is the row's variance of the
    /// base at the rank's own level, 510 to 597 for rank 7 (533 plus 6 levels of 3.4, 87 wide).
    #[test]
    fn starfire_rows_reproduce_the_live_tooltips() {
        let tooltips = [
            (2912, 111.0, 133.0),
            (8949, 151.0, 182.0),
            (8950, 196.0, 232.0),
            (8951, 268.0, 316.0),
            (9875, 359.0, 421.0),
            (9876, 451.0, 529.0),
            (25298, 510.0, 597.0),
        ];
        for (id, low, high) in tooltips {
            let damage = &row(Rules::Forever, id).effects[0];
            let at_cap = damage.average(i32::from(damage.max_level));
            let spread = damage.variance * damage.average(i32::from(damage.spell_level));
            assert!(
                ((low + high) / 2.0 - at_cap).abs() <= 0.5,
                "{id} middle {at_cap}"
            );
            assert!((at_cap - spread / 2.0 - low).abs() <= 1.0, "{id} low");
            assert!((at_cap + spread / 2.0 - high).abs() <= 1.0, "{id} high");
        }
    }

    /// The rows' base points and levels reproduce the damage ranges of Wowhead's Forever
    /// tooltips of 4 November 2026, which state each spell's range at its max level (Lightning Bolt
    /// rank 10: 344 to 383), and Lightning Overload's copies are half of their primary.
    #[test]
    fn shaman_rows_reproduce_wowheads_tooltips() {
        let effect_of = |spell: i32, effect_id: i32| -> &'static Effect {
            row(Rules::Forever, spell)
                .effects
                .iter()
                .find(|effect| effect.id == effect_id)
                .unwrap()
        };
        for &(spell, effect_id, base, per_level) in SHAMAN_ROWS_20261104 {
            let patched = effect_of(spell, effect_id);
            let frozen = must_find(spell)
                .effects
                .iter()
                .find(|effect| effect.id == effect_id)
                .unwrap();
            assert_eq!(patched.base_points, base, "spell {spell}");
            if let Some(per_level) = per_level {
                assert!(
                    (patched.ppl - per_level).abs() < 1e-6,
                    "spell {spell}: {}",
                    patched.ppl
                );
            } else {
                assert_eq!(patched.ppl, frozen.ppl, "spell {spell}");
            }
            assert_eq!(patched.variance, frozen.variance, "spell {spell}");
            assert_eq!(
                (patched.spell_level, patched.max_level),
                (frozen.spell_level, frozen.max_level),
                "spell {spell}"
            );
        }

        // (spell, effect, the tooltip's low and high), read from the tooltips' text.
        let tooltips = [
            (403, 678918, 15, 18),
            (529, 679369, 28, 33),
            (548, 679030, 49, 58),
            (915, 679313, 71, 80),
            (943, 679378, 105, 120),
            (6041, 684438, 144, 162),
            (10391, 688309, 188, 210),
            (10392, 688310, 234, 261),
            (15207, 691075, 286, 320),
            (15208, 691780, 344, 383),
            (421, 679158, 208, 236),
            (930, 679273, 339, 379),
            (2860, 681324, 417, 466),
            (10605, 688920, 498, 555),
            (8042, 686790, 21, 24),
            (8044, 685548, 38, 41),
            (8045, 686227, 69, 74),
            (8046, 686672, 131, 140),
            (10412, 687897, 241, 256),
            (10413, 688149, 380, 402),
            (10414, 688559, 534, 562),
            (8056, 686558, 99, 106),
            (8058, 687459, 221, 236),
            (10472, 688813, 352, 373),
            (10473, 688022, 501, 529),
        ];
        for (spell, effect_id, low, high) in tooltips {
            let effect = effect_of(spell, effect_id);
            // The tooltip states the range at the spell's max level, unrounded.
            let at_max = f64::from(effect.base_points as f32)
                + f64::from(i32::from(effect.max_level) - i32::from(effect.spell_level))
                    * f64::from(effect.ppl as f32);
            let (min, max) = (
                at_max * (1.0 - effect.variance / 2.0),
                at_max * (1.0 + effect.variance / 2.0),
            );
            assert!(
                (min.round() - f64::from(low)).abs() <= 1.0,
                "{spell}: {min}"
            );
            assert!(
                (max.round() - f64::from(high)).abs() <= 1.0,
                "{spell}: {max}"
            );
        }
        // Lightning Bolt rank 10 at level 60: 353 and 2.1 a level over 4 levels, 361 (was 200).
        assert_eq!(effect_of(15208, 691780).average(60), 361.0);
        assert_eq!(must_find(15208).effects[0].average(60), 200.0);
        // Chain Lightning rank 4: 510 and 3.3 a level, 523 (was 126).
        assert_eq!(effect_of(10605, 688920).average(60), 523.0);

        // Chain Lightning's mana and cast time as Wowhead's Forever tooltips read the live client
        // on 6 November 2026 ("245 Mana" and "2.5 sec cast" on rank 1, 360 on rank 2, 425 on
        // rank 3 and 495 on rank 4). The notes' "approximately 225%" of Lightning Bolt's mana,
        // which the first pass read as 248, 304, 428 and 495, is replaced by the live rows.
        for ((spell, mana), live) in CHAIN_LIGHTNING_COSTS_LIVE_20261106
            .into_iter()
            .zip([245, 360, 425, 495])
        {
            assert_eq!(mana, live, "spell {spell}");
            let chain = row(Rules::Forever, spell);
            assert_eq!(chain.powers[0].cost, live, "spell {spell}");
            assert_eq!(chain.cast_time_ms, 2500, "spell {spell}");
            assert_eq!(must_find(spell).cast_time_ms, 2000, "spell {spell}");
        }
        for (spell, frozen) in [(421, 145), (930, 200), (2860, 250), (10605, 315)] {
            assert_eq!(must_find(spell).powers[0].cost, frozen, "spell {spell}");
        }
        // 2.5 sec of cast at the standard 3.5 sec rate, which Wowhead's spell pages state as
        // "SP mod: 0.714" on all four ranks.
        for (_, _, coefficient) in CHAIN_LIGHTNING_COEFFICIENTS_20261102.iter().take(4) {
            assert!((coefficient - 2.5 / 3.5).abs() < 1e-3);
        }

        // Lightning Overload's copies deal half their rank's base points, level scaling and
        // coefficient, and the top ranks deal what they did before at level 60.
        for (copy, effect_id, parent) in SHAMAN_OVERLOAD_COPIES {
            let parent_effect = &row(Rules::Forever, parent).effects[0];
            let copy_effect = effect_of(copy, effect_id);
            assert_eq!(
                copy_effect.base_points,
                parent_effect.base_points / 2.0,
                "{parent}"
            );
            assert!(
                (copy_effect.ppl - parent_effect.ppl / 2.0).abs() < 1e-6,
                "{parent}"
            );
            assert!(
                (copy_effect.average(60) - parent_effect.average(60) / 2.0).abs() <= 1.0,
                "{parent}"
            );
            assert!(
                (copy_effect.sp_coef - parent_effect.sp_coef / 2.0).abs() < 1e-3,
                "{parent}"
            );
        }
        assert_eq!(effect_of(408477, 1072630).average(60), 180.0);
        assert_eq!(effect_of(408484, 1072638).average(60), 261.0);

        // The shocks' sums over 12 sec: Flame Shock rank 6's 320 is 80 on each of four ticks.
        assert_eq!(effect_of(29228, 704946).base_points * 4.0, 320.0);
    }

    /// Push 114597 (4 December 2026) under Forever's rules; the reference keeps the frozen rows.
    #[test]
    fn hunter_rows_114597() {
        let points = |rules, spell, id| {
            row(rules, spell)
                .effects
                .iter()
                .find(|effect| effect.id == id)
                .unwrap_or_else(|| panic!("{spell} has {id}"))
                .base_points
        };
        for (spell, id, value) in HUNTER_DAMAGE_ROWS_114597 {
            assert_eq!(points(Rules::Forever, spell, id), value, "{spell}");
            assert_ne!(points(Rules::GoReference, spell, id), value, "{spell}");
        }
        // Arcane Shot's top rank is about 70% of the 3 November row, the hawk's about 75%.
        assert_eq!(points(Rules::Forever, 14287, 691069), 196.0);
        assert_eq!(points(Rules::Forever, 1293527, 1314239), 81.0);
        for (spell, id) in SUMMON_HAWK_SHARE_ROWS_114597 {
            assert_eq!(points(Rules::Forever, spell, id), 4.0, "{spell}");
            assert_eq!(points(Rules::GoReference, spell, id), 5.0, "{spell}");
        }
        for id in [1085262, 1242020] {
            assert_eq!(points(Rules::Forever, 415370, id), 15.0);
            assert_eq!(points(Rules::GoReference, 415370, id), 20.0);
        }
        for id in VOLLEY_RANKS {
            let volley = row(Rules::Forever, id);
            assert_eq!(
                (volley.category, volley.category_cooldown_ms),
                (2521, 30_000)
            );
            assert_eq!(
                must_find(id)
                    .category_cooldown_ms
                    .max(must_find(id).cooldown_ms),
                0
            );
        }
        let kick = row(Rules::Forever, 1317257);
        assert_eq!(
            (kick.category, kick.category_cooldown_ms, kick.cooldown_ms),
            (2, 8000, 8000)
        );
        // Aimed Shot and Multi-Shot already sit in category 2 on a 6 sec category cooldown.
        for id in [20904, 2643] {
            let shot = row(Rules::Forever, id);
            assert_eq!(
                (shot.category, shot.category_cooldown_ms),
                (2, 6000),
                "{id}"
            );
        }
        assert_eq!(must_find(1317257).category, 0);
    }

    /// Push 114623 (5 December 2026) under Forever's rules; the reference keeps the frozen rows.
    #[test]
    fn rogue_rows_114623() {
        let effect_of = |rules, spell, id| {
            row(rules, spell)
                .effects
                .iter()
                .find(|effect| effect.id == id)
                .unwrap_or_else(|| panic!("{spell} has {id}"))
                .clone()
        };
        for (spell, id, points, per_point) in ROGUE_DAMAGE_ROWS_114623 {
            let live = effect_of(Rules::Forever, spell, id);
            let frozen = effect_of(Rules::GoReference, spell, id);
            assert_eq!(live.base_points, points, "{spell}");
            assert_eq!(live.variance, frozen.variance, "{spell}");
            match per_point {
                Some(per_point) => {
                    assert_eq!(live.points_per_resource, per_point, "{spell}");
                    assert_ne!(frozen.points_per_resource, per_point, "{spell}");
                }
                None => assert_ne!(frozen.base_points, points, "{spell}"),
            }
        }
        // Rank 6 Instant Poison's roll is Wowhead's 91 to 121 (was Go's 76 to 100).
        let instant = effect_of(Rules::Forever, 11337, 688955);
        assert_eq!(
            (instant.min(60).floor(), instant.max(60).ceil()),
            (91.0, 121.0)
        );
        let frozen = effect_of(Rules::GoReference, 11337, 688955);
        assert_eq!(
            (frozen.min(60).round(), frozen.max(60).round()),
            (76.0, 100.0)
        );
        for id in MUTILATE_HIT_RANKS {
            assert_eq!(
                row(Rules::Forever, id).effect_n(2).base_points,
                100.0,
                "{id}"
            );
            assert_eq!(row(Rules::GoReference, id).effect_n(2).base_points, 75.0);
        }
        for (spell, id) in MUTILATE_POISON_BONUS_ROWS_114623 {
            assert_eq!(effect_of(Rules::Forever, spell, id).base_points, 50.0);
            assert_eq!(effect_of(Rules::GoReference, spell, id).base_points, 20.0);
        }
        let hemorrhage = |rules| {
            let row = row(rules, 16511);
            (
                row.effect_n(3).base_points,
                row.effect_n(3).class_flags.mask[0],
                row.effect_n(4).base_points,
                row.effect_n(5).base_points,
            )
        };
        assert_eq!(hemorrhage(Rules::Forever), (40.0, 1_048_832, 145.0, 210.0));
        assert_eq!(
            hemorrhage(Rules::GoReference),
            (15.0, 1_048_576, 100.0, 145.0)
        );
        // Aggression 10/20/30% and Dual Wield Specialization 50/100%, the push's curves.
        let ranks = |rules, id, count| {
            (1..=count)
                .map(|n| talent(rules, id, count).fraction_at(n))
                .collect::<Vec<_>>()
        };
        assert_eq!(ranks(Rules::Forever, 18427, 3), vec![0.1, 0.2, 0.3]);
        assert_eq!(ranks(Rules::GoReference, 18427, 3), vec![0.02, 0.04, 0.06]);
        assert_eq!(ranks(Rules::Forever, 13715, 2), vec![0.5, 1.0]);
    }

    /// The Druid, Paladin, Priest and Shaman rows of pushes 114623 and 114696 (5 December 2026)
    /// under Forever's rules; the reference keeps the frozen rows.
    #[test]
    fn class_rows_114623_114696() {
        let effect_of = |rules, spell, id| {
            row(rules, spell)
                .effects
                .iter()
                .find(|effect| effect.id == id)
                .unwrap_or_else(|| panic!("{spell} has {id}"))
                .clone()
        };
        // Seal of Fury's proc and Judgement of Fury, every rank, and the absorb share.
        for (spell, id, points) in SEAL_OF_FURY_PROC_ROWS_114696 {
            let live = effect_of(Rules::Forever, spell, id);
            assert_eq!(live.base_points, points, "{spell}");
            assert_eq!(live.sp_coef, f64::from(SEAL_OF_FURY_COEFFICIENT_114696));
            assert_ne!(effect_of(Rules::GoReference, spell, id).base_points, points);
        }
        for (spell, id, points, per_level) in JUDGEMENT_OF_FURY_ROWS_114696 {
            let live = effect_of(Rules::Forever, spell, id);
            let frozen = effect_of(Rules::GoReference, spell, id);
            assert_eq!(
                (live.base_points, live.ppl),
                (points, f64::from(per_level)),
                "{spell}"
            );
            assert_eq!(live.variance, frozen.variance, "{spell}");
            assert_ne!(frozen.base_points, points, "{spell}");
        }
        // Rank 7 at level 60: 125 and 3.03 a level past 58, Wowhead's 138 to 149 at 64.
        assert_eq!(
            effect_of(Rules::Forever, 20414, 698_155)
                .average(60)
                .round(),
            131.0
        );
        for (spell, id) in SEAL_OF_FURY_SHIELD_ROWS_114696 {
            assert_eq!(effect_of(Rules::Forever, spell, id).base_points, 100.0);
            assert_eq!(effect_of(Rules::GoReference, spell, id).base_points, 50.0);
        }
        // Lacerate's weapon share a stack on all five ranks.
        for (spell, id) in LACERATE_WEAPON_SHARE_ROWS_114696 {
            assert_eq!(effect_of(Rules::Forever, spell, id).base_points, 20.0);
        }
        // Shadow Weaving 3% a stack and Lightning Mastery's 2 min cooldown.
        assert_eq!(effect_of(Rules::Forever, 15258, 692_763).base_points, 3.0);
        assert_eq!(
            effect_of(Rules::GoReference, 15258, 692_763).base_points,
            2.0
        );
        assert_eq!(row(Rules::Forever, 16166).cooldown_ms, 120_000);
        assert_eq!(row(Rules::GoReference, 16166).cooldown_ms, 180_000);
        // The curves: Improved Mind Flay 18/35% (the post's 18/25%), Natural Reaction 2 to 10%
        // dodge with its Rage chance unchanged, Thick Hide 1/2/3 a defense point.
        let ranks = |rules, id, count, effect| {
            (1..=count)
                .map(|n| talent(rules, id, count).effect_at(effect).value_at(n))
                .collect::<Vec<_>>()
        };
        assert_eq!(ranks(Rules::Forever, 1_225_139, 2, 1), vec![18.0, 35.0]);
        assert_eq!(ranks(Rules::GoReference, 1_225_139, 2, 1), vec![10.0, 20.0]);
        assert_eq!(
            ranks(Rules::Forever, 417_051, 5, 1),
            vec![2.0, 4.0, 6.0, 8.0, 10.0]
        );
        assert_eq!(
            ranks(Rules::Forever, 417_051, 5, 2),
            ranks(Rules::GoReference, 417_051, 5, 2)
        );
        assert_eq!(
            ranks(Rules::Forever, 16929, 3, 1),
            vec![100.0, 200.0, 300.0]
        );
        assert_eq!(
            ranks(Rules::GoReference, 16929, 3, 1),
            vec![67.0, 133.0, 200.0]
        );
        assert_eq!(
            ranks(Rules::Forever, 16929, 3, 2),
            ranks(Rules::GoReference, 16929, 3, 2)
        );
    }

    #[test]
    fn the_reference_reads_the_frozen_rows() {
        assert!(std::ptr::eq(
            row(Rules::GoReference, 12579),
            must_find(12579)
        ));
        assert!(!std::ptr::eq(row(Rules::Forever, 12579), must_find(12579)));
        assert!(std::ptr::eq(row(Rules::Forever, 25306), must_find(25306)));
    }

    /// The hotfixes of 10 November 2026: Mental Dexterity 33/66/100% of Intellect and Maelstrom
    /// Weapon's 20% per stack at every rank under Forever's rules; the reference keeps the frozen
    /// curves (33/67/100% and 4/8/12/16/20%).
    #[test]
    fn enhancement_hotfix_curves_20261110() {
        let dexterity = |rules| {
            (1..=3)
                .map(|n| talent(rules, 415140, 3).effect_at(1).fraction_at(n))
                .collect::<Vec<_>>()
        };
        assert_eq!(dexterity(Rules::Forever), vec![0.33, 0.66, 1.0]);
        assert_eq!(dexterity(Rules::GoReference), vec![0.33, 0.67, 1.0]);
        let maelstrom = |rules| {
            (1..=5)
                .map(|n| talent(rules, 408498, 5).effect_at(1).fraction_at(n))
                .collect::<Vec<_>>()
        };
        assert_eq!(maelstrom(Rules::Forever), vec![-0.2; 5]);
        assert_eq!(
            maelstrom(Rules::GoReference),
            vec![-0.04, -0.08, -0.12, -0.16, -0.2]
        );
    }
}
