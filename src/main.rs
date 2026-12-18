use ara1931::grafico::grafico_svg;
use ara1931::json;
use ara1931::nucleo::{demo_request, plan_churn, Churn};
use ara1931::web;
use std::process::exit;

fn print_churn(c: &Churn) {
    println!("{} · {} · {:.0} ml batch · fat {:.1}% · sugar {:.1}% · {} scoops",
             c.style, c.flavor, c.batch_ml, c.fat_pct, c.sugar_pct, c.scoops);
    for (name, grams, note) in &c.ingredients {
        println!("{:<34} {:>6.0} g  {}", name, grams, note);
    }
    println!("churn {} min · ripen {} h · overrun ~{}%", c.churn_min, c.ripen_hours, c.overrun_pct);
    for w in &c.warnings {
        println!("! {}", w);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    let result: Result<(), String> = (|| {
        match cmd {
            "--version" | "version" => println!("ara1931 1.0.0"),
            "demo" => {
                println!("ARA 1931 — Ice Cream Churn Lab (demo, 2026-12-18)");
                print_churn(&plan_churn(&demo_request())?);
            }
            "churn" => {
                let file = args.get(1).ok_or("usage: ara1931 churn exemplo/sorvete.json")?;
                let raw = std::fs::read_to_string(file).map_err(|e| e.to_string())?;
                print_churn(&plan_churn(&json::parse(&raw)?)?);
            }
            "grafico" => {
                let svg = grafico_svg(&plan_churn(&demo_request())?);
                if let Some(path) = args.get(1) {
                    std::fs::write(path, &svg).map_err(|e| e.to_string())?;
                    println!("grafico written to {}", path);
                } else {
                    print!("{}", svg);
                }
            }
            "serve" => web::serve().map_err(|e| e.to_string())?,
            _ => return Err("usage: ara1931 [demo|churn <file>|grafico [path]|serve|--version]".into()),
        }
        Ok(())
    })();
    if let Err(e) = result {
        eprintln!("{}", e);
        exit(1);
    }
}
