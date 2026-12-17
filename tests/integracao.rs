use ara1311::grafico::chart_svg;
use ara1311::json::parse_request;
use ara1311::nucleo::{build_route, demo_request, density, route_json, Request, Room};
use ara1311::web::PAGE;
use std::collections::BTreeSet;

fn room(name: &str, theme: &str, minutes: f64, appeal: f64, step_free: bool) -> Room {
    Room {
        name: name.into(),
        theme: theme.into(),
        minutes,
        appeal,
        step_free,
        highlight: format!("Story of {}", name),
    }
}

#[test]
fn demo_route() {
    let r = build_route(&demo_request()).unwrap();
    assert_eq!(r.stops.len(), 5);
    assert_eq!(r.total_minutes, 105.0);
    assert_eq!(r.remaining_minutes, 15.0);
    assert_eq!(r.total_appeal, 420.0);
    // Walking order follows the floor plan, not the score ranking.
    let names: Vec<&str> = r.stops.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(
        names,
        ["Atrium of Maps", "Maritime Gallery", "Print Workshop", "Portrait Rooms", "Ceramic Court"]
    );
    assert_eq!(r.stops[4].cumulative, 105.0);
    assert!(r.stops.iter().all(|s| !s.highlight.is_empty()));
    let clock = r.skipped.iter().find(|s| s.name == "Clock Tower Stairs").unwrap();
    assert_eq!(clock.reason, "step_free");
    assert_eq!(r.skipped.iter().filter(|s| s.reason == "budget").count(), 2);
    assert_eq!(r.plan.len(), 8);
    assert_eq!(r.plan[3].stop_order, 0);
}

#[test]
fn interest_bonus_and_density() {
    let art = room("A", "art", 20.0, 80.0, true);
    assert_eq!(density(&art, "art"), 5.25); // (80+25)/20
    assert_eq!(density(&art, "sea"), 4.0);
    assert_eq!(density(&art, ""), 4.0);
    // Without the bonus the sea room wins the single slot; with it, art does.
    let base = Request {
        budget_minutes: 20.0,
        interest: "sea".into(),
        step_free_only: false,
        rooms: vec![room("Art Room", "art", 20.0, 80.0, true), room("Sea Room", "sea", 20.0, 90.0, true)],
    };
    // interest sea: Sea (90+25)/20=5.75 beats Art 4.0
    assert_eq!(build_route(&base).unwrap().stops[0].name, "Sea Room");
    let mut flipped = base.clone();
    flipped.interest = "art".into();
    assert_eq!(build_route(&flipped).unwrap().stops[0].name, "Art Room");
}

#[test]
fn step_free_filter_and_smaller_room_fills_gap() {
    let req = Request {
        budget_minutes: 30.0,
        interest: String::new(),
        step_free_only: true,
        rooms: vec![
            room("Tower", "engineering", 10.0, 100.0, false),
            room("Big Hall", "history", 25.0, 90.0, true),
            room("Nook", "craft", 5.0, 40.0, true),
        ],
    };
    let r = build_route(&req).unwrap();
    assert_eq!(r.stops.len(), 2);
    assert_eq!(r.total_minutes, 30.0);
    assert_eq!(r.skipped[0].reason, "step_free");
    // Same rooms without the filter: the tower takes the slot instead.
    let mut open = req.clone();
    open.step_free_only = false;
    let r2 = build_route(&open).unwrap();
    assert!(r2.stops.iter().any(|s| s.name == "Tower"));
}

#[test]
fn errors() {
    let mut req = demo_request();
    req.budget_minutes = 0.0;
    assert!(build_route(&req).is_err());
    let mut req = demo_request();
    req.rooms[0].appeal = 101.0;
    assert!(build_route(&req).is_err());
    let mut req = demo_request();
    req.rooms[0].minutes = 0.0;
    assert!(build_route(&req).is_err());
    let mut req = demo_request();
    req.rooms.clear();
    assert!(build_route(&req).is_err());
    assert!(parse_request("{}").is_err());
    assert!(parse_request("not json").is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/museu.json").unwrap();
    let req = parse_request(&raw).unwrap();
    assert_eq!(req.rooms.len(), 8);
    assert_eq!(req.budget_minutes, 120.0);
    assert_eq!(req.interest, "art");
    assert!(req.step_free_only);
    assert!(!req.rooms[3].step_free);
    let r = build_route(&req).unwrap();
    let json = route_json(&r);
    assert!(json.contains("\"agent\":\"ara1311\""));
    assert!(json.contains("\"totalMinutes\":105"));
    assert!(json.contains("\"reason\":\"step_free\""));
    // Escaped quotes inside a highlight survive parsing and re-escaping.
    let tricky = parse_request(
        "{\"budgetMinutes\":30,\"rooms\":[{\"name\":\"A\",\"theme\":\"art\",\"minutes\":10,\"appeal\":50,\"stepFree\":true,\"highlight\":\"the \\\"blue\\\" room } here\"}]}",
    )
    .unwrap();
    assert_eq!(tricky.rooms[0].highlight, "the \"blue\" room } here");
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_request()), chart_svg(&demo_request()));
    let svg = chart_svg(&demo_request());
    assert!(svg.contains("Atrium of Maps"));
    assert!(svg.contains("#14e0d4"));
    assert!(svg.contains("skipped (step_free)"));
}

fn dict_keys(lang: &str) -> BTreeSet<String> {
    let start = PAGE.find(&format!("\n{}:{{", lang)).unwrap() + lang.len() + 3;
    let rest = &PAGE[start..];
    let end = rest.find('\n').unwrap(); // each dictionary is one line
    let seg = &rest[..end];
    // Keys are identifiers outside string values, followed by `:"`.
    let mut keys = BTreeSet::new();
    let bytes: Vec<char> = seg.chars().collect();
    let mut i = 0;
    let mut in_str = false;
    while i < bytes.len() {
        let c = bytes[i];
        if in_str {
            if c == '\\' {
                i += 1;
            } else if c == '"' {
                in_str = false;
            }
        } else if c == '"' {
            in_str = true;
        } else if c.is_ascii_alphabetic() {
            let s = i;
            while i < bytes.len() && (bytes[i].is_ascii_alphanumeric() || bytes[i] == '_') {
                i += 1;
            }
            if i + 1 < bytes.len() && bytes[i] == ':' && bytes[i + 1] == '"' {
                keys.insert(bytes[s..i].iter().collect());
            }
            continue;
        }
        i += 1;
    }
    keys
}

#[test]
fn trilingual_page() {
    for needle in [
        "en:{", "pt:{", "es:{", "localStorage", "ara1311-lang",
        "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
        "document.documentElement.lang",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    let en = dict_keys("en");
    assert!(en.len() >= 25, "only {} keys", en.len());
    assert_eq!(en, dict_keys("pt"));
    assert_eq!(en, dict_keys("es"));
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in [
            "README.md", "README.pt-BR.md", "README.es.md",
            "assets/demo.gif", "assets/print.png", "assets/grafico.svg", "assets/logo.svg",
            "127.0.0.1:13110", "/api/route",
        ] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
