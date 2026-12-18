//! Ice cream base formulation by style, with fat/sugar balance and churn plan.
use crate::json::Value;
use std::collections::BTreeMap;

pub struct Churn {
    pub style: String,
    pub flavor: String,
    pub batch_ml: f64,
    pub fat_pct: f64,
    pub sugar_pct: f64,
    pub churn_min: i64,
    pub ripen_hours: i64,
    pub overrun_pct: i64,
    pub scoops: i64,
    pub ingredients: Vec<(String, f64, String)>,
    pub warnings: Vec<String>,
}

fn style_ratios(style: &str) -> Option<(&'static str, [(&'static str, f64); 6], i64, i64)> {
    // (label, [(ingredient, fraction of batch)], churn base min, overrun %)
    match style {
        "gelato" => Some(("gelato", [("cream", 0.18), ("milk", 0.53), ("sugar", 0.17),
                                     ("egg yolk", 0.06), ("skim milk powder", 0.04), ("stabilizer", 0.003)], 25, 25)),
        "french" => Some(("french", [("cream", 0.38), ("milk", 0.33), ("sugar", 0.16),
                                     ("egg yolk", 0.09), ("skim milk powder", 0.02), ("stabilizer", 0.002)], 30, 35)),
        "american" => Some(("american", [("cream", 0.45), ("milk", 0.36), ("sugar", 0.17),
                                         ("egg yolk", 0.0), ("skim milk powder", 0.02), ("stabilizer", 0.003)], 25, 60)),
        "sorbet" => Some(("sorbet", [("fruit puree", 0.55), ("water", 0.25), ("sugar", 0.19),
                                     ("glucose", 0.01), ("lemon juice", 0.005), ("stabilizer", 0.002)], 20, 30)),
        _ => None,
    }
}

fn flavor_addin(flavor: &str) -> Option<(&'static str, f64, &'static str)> {
    // (ingredient, grams per litre of batch, note)
    match flavor {
        "vanilla" => Some(("vanilla paste", 10.0, "steep in warm milk 20 min")),
        "chocolate" => Some(("cocoa powder", 60.0, "bloom in hot milk; add 20 g sugar/L")),
        "pistachio" => Some(("pistachio paste", 80.0, "blend into warm base; a pinch of salt")),
        "strawberry" => Some(("strawberry puree", 200.0, "replace the same weight of milk")),
        "coffee" => Some(("espresso", 60.0, "cold, strong; replace the same weight of milk")),
        "mango" => Some(("mango puree", 250.0, "replace the same weight of milk/water")),
        _ => None,
    }
}

fn round1(v: f64) -> f64 { (v * 10.0).round() / 10.0 }

pub fn plan_churn(req: &Value) -> Result<Churn, String> {
    let batch_ml = req.get("batch_ml").and_then(|v| v.as_f64()).unwrap_or(0.0);
    let style = req.get("style").and_then(|v| v.as_str()).unwrap_or("gelato").to_string();
    let flavor = req.get("flavor").and_then(|v| v.as_str()).unwrap_or("vanilla").to_string();
    let scoop_ml = req.get("scoop_ml").and_then(|v| v.as_f64()).unwrap_or(100.0);
    if !(250.0..=5000.0).contains(&batch_ml) {
        return Err("batch_ml must be between 250 and 5000".into());
    }
    if !(40.0..=300.0).contains(&scoop_ml) {
        return Err("scoop_ml must be between 40 and 300".into());
    }
    let (_, ratios, churn_base, overrun) =
        style_ratios(&style).ok_or_else(|| format!("unknown style: {}", style))?;
    let (flavor_ing, flavor_per_l, flavor_note) =
        flavor_addin(&flavor).ok_or_else(|| format!("unknown flavor: {}", flavor))?;

    let mut ingredients: Vec<(String, f64, String)> = Vec::new();
    let (mut cream, mut milk, mut sugar, mut yolk) = (0.0, 0.0, 0.0, 0.0);
    for (name, frac) in ratios {
        let grams = batch_ml * frac;
        match name {
            "cream" => cream = grams,
            "milk" => milk = grams,
            "sugar" => sugar = grams,
            "egg yolk" => yolk = grams,
            _ => {}
        }
        if grams >= 0.5 {
            ingredients.push((name.to_string(), grams.round(), String::new()));
        }
    }
    let flavor_g = flavor_per_l * batch_ml / 1000.0;
    ingredients.push((format!("{} ({})", flavor_ing, flavor), flavor_g.round(), flavor_note.to_string()));

    let total: f64 = ingredients.iter().map(|i| i.1).sum();
    let fat_pct = round1((cream * 0.35 + milk * 0.035 + yolk * 0.27) / total * 100.0);
    let sugar_pct = round1(sugar / total * 100.0);
    let churn_min = churn_base + ((batch_ml - 1000.0) / 500.0).round() as i64 * 3;
    let final_ml = batch_ml * (1.0 + overrun as f64 / 100.0);
    let scoops = (final_ml / scoop_ml).floor() as i64;

    let mut warnings = Vec::new();
    if fat_pct > 18.0 {
        warnings.push("Very rich base: expect a heavy, buttery churn; serve small scoops.".into());
    }
    if style != "sorbet" && fat_pct < 4.0 {
        warnings.push("Low fat: texture may turn icy; check cream/milk choice.".into());
    }
    if sugar_pct < 13.0 {
        warnings.push("Low sugar: the batch will freeze hard and icy.".into());
    }
    if sugar_pct > 22.0 {
        warnings.push("High sugar: the batch may stay too soft to scoop.".into());
    }
    if yolk > 0.0 {
        warnings.push("Custard base: cook to 82-84 C, chill fast, ripen overnight.".into());
    }
    if warnings.is_empty() {
        warnings.push("Balance looks sound for a home churner.".into());
    }

    Ok(Churn {
        style, flavor, batch_ml, fat_pct, sugar_pct,
        churn_min: churn_min.max(10), ripen_hours: if yolk > 0.0 { 12 } else { 4 },
        overrun_pct: overrun, scoops, ingredients, warnings,
    })
}

pub fn demo_request() -> Value {
    crate::json::parse(r#"{"batch_ml":1000,"style":"gelato","flavor":"pistachio","scoop_ml":100}"#)
        .expect("demo json")
}

pub fn churn_json(c: &Churn) -> Value {
    let mut m = BTreeMap::new();
    let s = |v: &str| Value::Str(v.to_string());
    m.insert("style".into(), s(&c.style));
    m.insert("flavor".into(), s(&c.flavor));
    m.insert("batch_ml".into(), Value::Num(c.batch_ml));
    m.insert("fat_pct".into(), Value::Num(c.fat_pct));
    m.insert("sugar_pct".into(), Value::Num(c.sugar_pct));
    m.insert("churn_min".into(), Value::Num(c.churn_min as f64));
    m.insert("ripen_hours".into(), Value::Num(c.ripen_hours as f64));
    m.insert("overrun_pct".into(), Value::Num(c.overrun_pct as f64));
    m.insert("scoops".into(), Value::Num(c.scoops as f64));
    let rows: Vec<Value> = c.ingredients.iter().map(|(name, grams, note)| {
        let mut r = BTreeMap::new();
        r.insert("label".into(), s(name));
        r.insert("value".into(), s(&format!("{:.0} g", grams)));
        r.insert("note".into(), s(note));
        Value::Obj(r)
    }).chain(std::iter::once({
        let mut r = BTreeMap::new();
        r.insert("label".into(), s("process"));
        r.insert("value".into(), s(&format!("churn {} min", c.churn_min)));
        r.insert("note".into(), s(&format!("ripen {} h · overrun ~{}%", c.ripen_hours, c.overrun_pct)));
        Value::Obj(r)
    })).collect();
    m.insert("rows".into(), Value::Arr(rows));
    m.insert("warnings".into(),
             Value::Arr(c.warnings.iter().map(|w| s(w)).collect()));
    let colors = ["#38bdf8", "#a78bfa", "#f9a8d4", "#fbbf24", "#4ade80", "#fb923c", "#f87171"];
    let chart: Vec<Value> = c.ingredients.iter().take(6).enumerate().map(|(i, (name, grams, _))| {
        Value::Arr(vec![s(name), Value::Num(*grams), s(colors[i % colors.len()])])
    }).collect();
    m.insert("chart".into(), Value::Arr(chart));
    Value::Obj(m)
}
