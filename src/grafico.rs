use crate::nucleo::{assess, Environment};

/// Hearing-accessibility score bars per environment (worst first),
/// deterministic byte-for-byte.
pub fn chart_svg(envs: &[Environment]) -> String {
    let s = assess(envs).expect("demo environments are valid");
    let colors = |band: &str| match band {
        "accessible" => "#38bdf8",
        "partial" => "#60a5fa",
        "difficult" => "#f59e0b",
        _ => "#f43f5e",
    };
    let height = 120 + s.ranking.len() * 64;
    let mut out = String::new();
    out.push_str(&format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 920 {}\" role=\"img\" aria-label=\"Hearing accessibility score by environment\">\n", height));
    out.push_str(&format!("<rect width=\"920\" height=\"{}\" fill=\"#050b18\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#f0f9ff\">ARA 1143 — Hearing accessibility by environment (0-100)</text>\n", height));
    for (i, a) in s.ranking.iter().enumerate() {
        let y = 86 + i * 64;
        let w = a.score / 100.0 * 500.0;
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" fill=\"#bae6fd\">{}</text>",
            y + 22, a.name
        ));
        out.push_str(&format!(
            "<rect x=\"260\" y=\"{}\" width=\"{:.1}\" height=\"34\" rx=\"9\" fill=\"{}\"/>",
            y, w, colors(a.band)
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"16\" font-weight=\"700\" fill=\"#ffffff\">{:.1} {}</text>\n",
            272.0 + w, y + 22, a.score, a.band
        ));
    }
    out.push_str("</svg>\n");
    out
}
