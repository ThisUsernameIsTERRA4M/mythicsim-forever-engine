//! Premier armor from the December 16 Forever tooltip refresh.
use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};

fn stats(item: Option<i32>) -> Value {
    let mut request: Value = serde_json::from_str(include_str!(
        "../fixtures/mage/prepared-v2/holy-paladin-healing.request.json"
    ))
    .unwrap();
    let player = &mut request["raid"]["parties"][0]["players"][0];
    player["buffs"] = json!({});
    player["talentsString"] = json!("");
    let mut gear = vec![json!({"id": 19_104})];
    if let Some(id) = item {
        gear.push(json!({"id": id}));
    }
    player["equipment"] = json!({"items": gear});
    let prepared = prepare_json_with(
        &serde_json::to_vec(&request).unwrap(),
        "rust",
        Rules::Forever,
    )
    .unwrap();
    prepared["player"]["stats"].clone()
}

#[test]
fn premier_luminous_wrist_and_waist_use_the_level_68_values() {
    let empty = stats(None);
    for (id, armor, stamina, healing) in [(273_327, 337., 21., 19.), (273_328, 433., 27., 25.)] {
        let equipped = stats(Some(id));
        for (key, expected) in [
            ("Armor", armor),
            ("Stamina", stamina),
            ("HealingPower", healing),
        ] {
            let delta = equipped[key].as_f64().unwrap() - empty[key].as_f64().unwrap_or_default();
            assert!((delta - expected).abs() < 1e-9, "{id} {key}: {delta}");
        }
    }
}

#[test]
fn the_rest_of_the_premier_gear_and_the_signets_use_their_live_values() {
    let empty = stats(None);
    for (id, expected) in [
        // Premier Warlord's Mortarplate Armor, item level 70.
        (
            272_506,
            [("Armor", 792.), ("Strength", 22.), ("Stamina", 35.)],
        ),
        // Premier High Warlord's Shield Wall, item level 68.
        (
            272_591,
            [("Armor", 2575.), ("Strength", 11.), ("Stamina", 19.)],
        ),
        // December 17. The Cleaver's 0.5% line is 7 crit rating.
        (
            272_592,
            [
                ("Stamina", 14.),
                ("AttackPower", 21.),
                ("MeleeCritRating", 7.),
            ],
        ),
        (
            272_839,
            [
                ("Stamina", 14.),
                ("AttackPower", 21.),
                ("MeleeCritRating", 7.),
            ],
        ),
        // Warden's Signet of Brilliance retains the reference name and limit category.
        (
            275_982,
            [
                ("Stamina", 13.),
                ("SpellDamage", 18.),
                ("SpellCritRating", 14.),
            ],
        ),
        // Premier Centurion's Linked Boots, whose live row was still item level 65.
        (
            272_538,
            [("Armor", 298.), ("Strength", 13.), ("Stamina", 22.)],
        ),
    ] {
        let equipped = stats(Some(id));
        for (key, expected) in expected {
            let delta = equipped[key].as_f64().unwrap() - empty[key].as_f64().unwrap_or_default();
            assert!((delta - expected).abs() < 1e-9, "{id} {key}: {delta}");
        }
    }
}

// The 1.1% crit tooltip on 272500 is 15 rating in the planner. The Premier
// two-piece grants +20 Stamina through client spell 14467, once per set.
#[test]
fn premier_stamina_applies_once_and_does_not_mix_sets_with_the_same_name() {
    let stats = |request: &str, chest: i32, feet: i32| {
        let mut request: Value = serde_json::from_str(request).unwrap();
        let player = &mut request["raid"]["parties"][0]["players"][0];
        player["buffs"] = json!({});
        player["talentsString"] = json!("");
        player["equipment"] = json!({"items": [{"id": chest}, {"id": feet}]});
        let prepared = prepare_json_with(
            &serde_json::to_vec(&request).unwrap(),
            "rust",
            Rules::Forever,
        )
        .unwrap();
        prepared["player"]["stats"].clone()
    };
    let mage = include_str!("../fixtures/dev-notes-20261102/arcane-mage.request.json");
    let priest = include_str!("../fixtures/healers/holy-priest.request.json");
    let crit = |chest| {
        stats(mage, chest, 0)["SpellCritRating"]
            .as_f64()
            .unwrap_or_default()
    };
    assert_eq!(crit(272_500) - crit(0), 15.0);
    for (fixture, chest, feet, expected) in [
        (mage, 272_500, 272_504, 20.0),
        // General's Silk Boots belong to set 1727. Premier Warlord's Regalia is 387.
        (mage, 272_500, 231_597, 0.0),
        (priest, 273_424, 273_426, 20.0),
    ] {
        let stamina = |a, b| stats(fixture, a, b)["Stamina"].as_f64().unwrap();
        let delta = stamina(chest, feet) - stamina(chest, 0) - stamina(0, feet) + stamina(0, 0);
        assert_eq!(delta, expected, "chest {chest}, feet {feet}");
    }
}
