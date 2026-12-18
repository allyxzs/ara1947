//! ara1947 core: manioc and cassava guide (pure, testable, no external crates).
//! SAFETY: raw bitter cassava is toxic; tucupi/manicoba need long boiling.

#[derive(Debug, Clone)]
pub struct GuideInput {
    pub preparation: String,
    pub roots_kg: f64,
}

#[derive(Debug, Clone)]
pub struct GuideResult {
    pub preparation: String,
    pub roots_kg: f64,
    pub main_yield: f64,
    pub yield_unit: String,
    pub water_l: f64,
    pub time_h: f64,
    pub boil_min: f64,
    pub steps: Vec<String>,
    pub warnings: Vec<String>,
}

struct Prep {
    yield_per_kg: f64,
    unit: &'static str,
    water_per_kg: f64,
    time_h: f64,
    boil_min: f64,
    steps: &'static [&'static str],
    long_boil: bool,
    press: bool,
}

fn prep(name: &str) -> Option<Prep> {
    Some(match name {
        "farinha" => Prep { yield_per_kg: 0.32, unit: "kg toasted flour", water_per_kg: 0.2,
            time_h: 8.0, boil_min: 0.0, long_boil: false, press: true,
            steps: &["peel_and_grate", "press_in_tipiti", "sieve", "toast_in_pan", "cool_and_store_dry"] },
        "tucupi" => Prep { yield_per_kg: 0.60, unit: "L tucupi", water_per_kg: 0.0,
            time_h: 6.0, boil_min: 240.0, long_boil: true, press: true,
            steps: &["peel_and_grate_bitter_roots", "press_and_collect_juice", "rest_and_separate_starch",
                      "boil_long_with_jambu_and_chicoria", "season_and_serve_hot"] },
        "tapioca_goma" => Prep { yield_per_kg: 0.25, unit: "kg tapioca gum", water_per_kg: 1.5,
            time_h: 12.0, boil_min: 0.0, long_boil: false, press: true,
            steps: &["peel_and_grate", "wash_pulp_in_water", "settle_starch", "drain_and_sieve", "refrigerate_gum"] },
        "beiju" => Prep { yield_per_kg: 0.22, unit: "kg beiju", water_per_kg: 1.5,
            time_h: 12.5, boil_min: 0.0, long_boil: false, press: true,
            steps: &["make_tapioca_gum", "sieve_into_hot_pan", "cook_until_set", "fill_and_fold"] },
        "manicoba" => Prep { yield_per_kg: 0.45, unit: "kg manicoba", water_per_kg: 0.8,
            time_h: 168.0, boil_min: 10080.0, long_boil: true, press: false,
            steps: &["grind_bitter_leaves", "boil_for_days_with_water_changes",
                      "add_salted_meats", "simmer_until_dark_and_thick"] },
        "polvilho_azedo" => Prep { yield_per_kg: 0.20, unit: "kg sour starch", water_per_kg: 1.8,
            time_h: 240.0, boil_min: 0.0, long_boil: false, press: true,
            steps: &["extract_starch", "ferment_in_water", "drain", "sun_dry", "sieve"] },
        "farofa" => Prep { yield_per_kg: 0.30, unit: "kg farofa", water_per_kg: 0.2,
            time_h: 8.5, boil_min: 0.0, long_boil: false, press: true,
            steps: &["make_farinha", "toast_in_butter", "add_onion_and_herbs", "serve_crisp"] },
        _ => return None,
    })
}

pub const PREPARATIONS: [&str; 7] = [
    "farinha", "tucupi", "tapioca_goma", "beiju", "manicoba", "polvilho_azedo", "farofa",
];

fn round2(x: f64) -> f64 { (x * 100.0).round() / 100.0 }

pub fn guide(input: &GuideInput) -> Result<GuideResult, String> {
    let p = prep(&input.preparation).ok_or_else(|| {
        format!("unknown preparation: {} (try {})", input.preparation, PREPARATIONS.join(", "))
    })?;
    if !input.roots_kg.is_finite() || input.roots_kg < 0.5 || input.roots_kg > 500.0 {
        return Err("roots_kg must be between 0.5 and 500".to_string());
    }
    let mut warnings = vec!["bitter_raw_toxic".to_string(), "learn_locally".to_string()];
    if p.long_boil { warnings.push("long_boil".to_string()); }
    if p.press { warnings.push("press_well".to_string()); }
    Ok(GuideResult {
        preparation: input.preparation.clone(),
        roots_kg: input.roots_kg,
        main_yield: round2(p.yield_per_kg * input.roots_kg),
        yield_unit: p.unit.to_string(),
        water_l: round2(p.water_per_kg * input.roots_kg),
        time_h: p.time_h,
        boil_min: p.boil_min,
        steps: p.steps.iter().map(|s| s.to_string()).collect(),
        warnings,
    })
}

pub fn demo_input() -> GuideInput {
    GuideInput { preparation: "tucupi".to_string(), roots_kg: 10.0 }
}

/// Yield from 10 kg of roots for every preparation (chart data).
pub fn chart_data() -> Vec<(String, f64)> {
    let mut rows: Vec<(String, f64)> = PREPARATIONS.iter().map(|name| {
        let r = guide(&GuideInput { preparation: name.to_string(), roots_kg: 10.0 })
            .expect("known preparation");
        (name.replace('_', " "), r.main_yield)
    }).collect();
    rows.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
    rows
}

fn esc(s: &str) -> String { s.replace('\\', "\\\\").replace('"', "\\\"") }

fn num(x: f64) -> String {
    if x == x.trunc() { format!("{}", x as i64) } else { format!("{}", round2(x)) }
}

pub fn result_json(r: &GuideResult) -> String {
    let steps = r.steps.iter().map(|s| format!("\"{}\"", esc(s))).collect::<Vec<_>>().join(",");
    let warnings = r.warnings.iter().map(|s| format!("\"{}\"", esc(s))).collect::<Vec<_>>().join(",");
    format!("{{\"preparation\":\"{}\",\"roots_kg\":{},\"main_yield\":{},\"yield_unit\":\"{}\",\"water_l\":{},\"time_h\":{},\"boil_min\":{},\"steps\":[{}],\"warnings\":[{}]}}",
        esc(&r.preparation), num(r.roots_kg), num(r.main_yield), esc(&r.yield_unit),
        num(r.water_l), num(r.time_h), num(r.boil_min), steps, warnings)
}

pub fn result_json_pretty(r: &GuideResult) -> String {
    let steps = r.steps.iter().map(|s| format!("    \"{}\"", esc(s))).collect::<Vec<_>>().join(",\n");
    let warnings = r.warnings.iter().map(|s| format!("    \"{}\"", esc(s))).collect::<Vec<_>>().join(",\n");
    format!("{{\n  \"preparation\": \"{}\",\n  \"roots_kg\": {},\n  \"main_yield\": {},\n  \"yield_unit\": \"{}\",\n  \"water_l\": {},\n  \"time_h\": {},\n  \"boil_min\": {},\n  \"steps\": [\n{}\n  ],\n  \"warnings\": [\n{}\n  ]\n}}",
        esc(&r.preparation), num(r.roots_kg), num(r.main_yield), esc(&r.yield_unit),
        num(r.water_l), num(r.time_h), num(r.boil_min), steps, warnings)
}
