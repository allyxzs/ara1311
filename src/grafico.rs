use crate::nucleo::{build_route, Request};

/// Appeal bars per room (turquoise = on the route, grey = skipped),
/// deterministic byte-for-byte.
pub fn chart_svg(req: &Request) -> String {
    let r = build_route(req).expect("demo request is valid");
    let height = 120 + r.plan.len() * 56;
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 {}\" role=\"img\" aria-label=\"Museum room appeal and route\">\n",
        height
    ));
    out.push_str(&format!(
        "<rect width=\"880\" height=\"{}\" fill=\"#03181a\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"24\" font-weight=\"700\" fill=\"#e6fffa\">ARA 1311 — Room appeal (0-100), route in turquoise</text>\n",
        height
    ));
    out.push_str(&format!(
        "<text x=\"40\" y=\"76\" font-family=\"monospace\" font-size=\"15\" fill=\"#7dd8d2\">budget {} min · interest {} · step-free only {} · total {} min · {} stops</text>\n",
        r.budget_minutes, r.interest, r.step_free_only, r.total_minutes, r.stops.len()
    ));
    for (i, p) in r.plan.iter().enumerate() {
        let y = 104 + i * 56;
        let w = p.appeal / 100.0 * 430.0;
        let (fill, tag) = if p.stop_order > 0 {
            ("#14e0d4", format!("#{} · {} min", p.stop_order, p.minutes))
        } else {
            ("#3f5a5c", format!("skipped ({}) · {} min", p.skip_reason, p.minutes))
        };
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#c9f5f1\">{}</text>",
            y + 20, p.name
        ));
        out.push_str(&format!(
            "<rect x=\"270\" y=\"{}\" width=\"{:.1}\" height=\"28\" rx=\"8\" fill=\"{}\"/>",
            y, w, fill
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#ffffff\">{} {}</text>\n",
            282.0 + w, y + 20, p.appeal, tag
        ));
    }
    out.push_str("</svg>\n");
    out
}
