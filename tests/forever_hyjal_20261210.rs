//! Forever equip tooltips for Grovewalker Treads (278211) and Robe of Veiled Stars (278299).
use forever_engine::{prepare_json_with, Rules};
use serde_json::{json, Value};

#[test]
fn hyjal_gear_applies_forest_speed_and_unconditional_threat_reduction() {
    let mut request: Value = serde_json::from_str(include_str!(
        "../fixtures/forever-gaps/elemental-shaman-the-elements.request.json"
    ))
    .unwrap();
    let equipment = request["raid"]["parties"][0]["players"][0]["equipment"]["items"]
        .as_array_mut()
        .unwrap();
    equipment.resize(17, json!({}));
    equipment[4] = json!({});
    equipment[9] = json!({});
    let prepare = |request: &Value| {
        prepare_json_with(request.to_string().as_bytes(), "hyjal", Rules::Forever).unwrap()
    };
    let baseline = prepare(&request);
    let equipment = &mut request["raid"]["parties"][0]["players"][0]["equipment"]["items"];
    equipment[4] = json!({"id": 278299});
    equipment[9] = json!({"id": 278211});
    request["encounter"]["areaTypes"] = json!([]);
    let neutral = prepare(&request);
    let threat = |p: &Value| {
        p["player"]["pseudo_stats"]["threat_multiplier"]
            .as_f64()
            .unwrap()
    };
    assert_eq!(threat(&neutral), threat(&baseline) * 0.96);
    let grovewalker = |p: &Value| {
        p["effects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| {
                e["kind"] == "player_movement"
                    && e["speed_auras"]
                        .as_array()
                        .unwrap()
                        .contains(&json!("Grovewalker"))
            })
            .cloned()
    };
    assert!(grovewalker(&neutral).is_none());
    request["encounter"]["areaTypes"] = json!(["AreaTypeForestGrassland"]);
    let forest = prepare(&request);
    let movement = grovewalker(&forest).unwrap();
    assert_eq!(
        movement["speed_multiplier"].as_f64().unwrap(),
        movement["initial_speed_multiplier"].as_f64().unwrap() * 1.05
    );
    assert_eq!(threat(&forest), threat(&neutral));
}
