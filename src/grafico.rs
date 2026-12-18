//! Deterministic SVG bar chart of ingredient grams.
use crate::nucleo::Churn;

pub fn grafico_svg(c: &Churn) -> String {
    let rows: Vec<_> = c.ingredients.iter().take(6).collect();
    let maxv = rows.iter().map(|r| r.1).fold(1.0_f64, f64::max);
    let colors = ["#38bdf8", "#a78bfa", "#f9a8d4", "#fbbf24", "#4ade80", "#fb923c"];
    let h = 90 + rows.len() * 54;
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 {h}\" font-family=\"sans-serif\">\n\
         <rect width=\"760\" height=\"{h}\" fill=\"#0b1220\"/>\n\
         <text x=\"32\" y=\"44\" fill=\"#eef4fb\" font-size=\"24\" font-weight=\"bold\">ARA 1931 · grams per ingredient</text>\n");
    for (i, (label, val, _)) in rows.iter().enumerate() {
        let y = 72 + i * 54;
        let wdt = val / maxv * 380.0;
        out += &format!(
            "<text x=\"32\" y=\"{}\" fill=\"#c8d6e4\" font-size=\"16\">{}</text>\n\
             <rect x=\"300\" y=\"{}\" width=\"{:.1}\" height=\"26\" rx=\"13\" fill=\"{}\"/>\n\
             <text x=\"{:.1}\" y=\"{}\" fill=\"#eef4fb\" font-size=\"16\" font-weight=\"bold\">{:.0} g</text>\n",
            y + 20, label, y, wdt, colors[i % colors.len()], 312.0 + wdt, y + 20, val);
    }
    out += "</svg>\n";
    out
}
