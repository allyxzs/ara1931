use ara1931::grafico::grafico_svg;
use ara1931::json;
use ara1931::nucleo::{churn_json, demo_request, plan_churn};
use ara1931::web::{PAGE, PORT};

#[test]
fn demo_gelato_balance() {
    let c = plan_churn(&demo_request()).unwrap();
    assert_eq!(c.style, "gelato");
    assert!(c.fat_pct > 5.0 && c.fat_pct < 10.0, "fat {}", c.fat_pct);
    assert!(c.sugar_pct > 14.0 && c.sugar_pct < 20.0, "sugar {}", c.sugar_pct);
    assert_eq!(c.scoops, 12);
    assert!(c.ingredients.iter().any(|i| i.0.contains("pistachio")));
}

#[test]
fn example_file_matches_demo() {
    let raw = std::fs::read_to_string("exemplo/sorvete.json").unwrap();
    let c = plan_churn(&json::parse(&raw).unwrap()).unwrap();
    assert_eq!(c.scoops, plan_churn(&demo_request()).unwrap().scoops);
}

#[test]
fn sorbet_has_no_dairy_fat_and_french_is_richer() {
    let sorbet = plan_churn(&json::parse(
        r#"{"batch_ml":1000,"style":"sorbet","flavor":"mango","scoop_ml":100}"#).unwrap()).unwrap();
    assert_eq!(sorbet.fat_pct, 0.0);
    let french = plan_churn(&json::parse(
        r#"{"batch_ml":1000,"style":"french","flavor":"vanilla","scoop_ml":100}"#).unwrap()).unwrap();
    assert!(french.fat_pct > plan_churn(&demo_request()).unwrap().fat_pct);
    assert!(french.warnings.iter().any(|w| w.contains("82-84")));
}

#[test]
fn invalid_inputs_fail() {
    for bad in [r#"{"batch_ml":100}"#, r#"{"batch_ml":1000,"style":"nope"}"#,
                r#"{"batch_ml":1000,"flavor":"nope"}"#, r#"{"batch_ml":1000,"scoop_ml":10}"#] {
        assert!(plan_churn(&json::parse(bad).unwrap()).is_err(), "{}", bad);
    }
}

#[test]
fn grafico_deterministic_and_json_shape() {
    let c = plan_churn(&demo_request()).unwrap();
    assert_eq!(grafico_svg(&c), grafico_svg(&c));
    let j = churn_json(&c).to_json();
    for frag in ["\"fat_pct\"", "\"scoops\"", "\"rows\"", "\"warnings\""] {
        assert!(j.contains(frag), "{}", frag);
    }
}

#[test]
fn page_trilingual_keys_and_readmes() {
    assert_eq!(PORT, 19310);
    for frag in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                 "ara1931-lang", "localStorage"] {
        assert!(PAGE.contains(frag), "{}", frag);
    }
    let seg = PAGE.split("const I18N=").nth(1).unwrap().split(";\nlet lang").next().unwrap();
    for key in ["title", "subtitle", "hero", "plan", "results", "run", "ok", "err",
                "limits", "warnings", "f_batch_ml", "f_style", "k_fat_pct", "k_scoops"] {
        assert_eq!(seg.matches(&format!("\"{}\":", key)).count(), 3, "{}", key);
    }
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md",
                     "assets/demo.gif", "assets/print.png", "assets/grafico.svg"] {
            assert!(txt.contains(link), "{} missing {}", f, link);
        }
    }
}
