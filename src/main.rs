use ara1311::grafico::chart_svg;
use ara1311::json::parse_request;
use ara1311::nucleo::{build_route, demo_request, route_json, Route};
use ara1311::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn show(r: &Route, lang: &str) {
    let (title, budget, interest, stepfree, total, remaining, stops, skipped, why_step, why_budget) =
        match lang {
            "pt" => (
                "ARA 1311 — Guia de Museus (demo, 2026-12-17)", "Tempo", "interesse",
                "só sem degraus", "Total", "restante", "paradas", "Fora",
                "tem degraus", "estourou o tempo",
            ),
            "es" => (
                "ARA 1311 — Guía de Museos (demo, 2026-12-17)", "Tiempo", "interés",
                "solo sin escalones", "Total", "restante", "paradas", "Fuera",
                "tiene escalones", "supera el tiempo",
            ),
            _ => (
                "ARA 1311 — Museum Guide (demo, 2026-12-17)", "Budget", "interest",
                "step-free only", "Total", "remaining", "stops", "Skipped",
                "not step-free", "over budget",
            ),
        };
    println!("{}", title);
    println!(
        "{} {} min · {} {}{}",
        budget,
        r.budget_minutes,
        interest,
        if r.interest.is_empty() { "-" } else { &r.interest },
        if r.step_free_only { format!(" · {}", stepfree) } else { String::new() }
    );
    for s in &r.stops {
        println!(
            "{}. {:<24} {:>4} min · appeal {:>3} · {}{}",
            s.order,
            s.name,
            s.minutes,
            s.appeal,
            s.theme,
            if s.interest_match { " *" } else { "" }
        );
        if !s.highlight.is_empty() {
            println!("   {}", s.highlight);
        }
    }
    println!(
        "{} {} min · {} {} min · {} {} · appeal {}",
        total, r.total_minutes, remaining, r.remaining_minutes, r.stops.len(), stops, r.total_appeal
    );
    if !r.skipped.is_empty() {
        let list: Vec<String> = r
            .skipped
            .iter()
            .map(|s| {
                format!(
                    "{} ({})",
                    s.name,
                    if s.reason == "step_free" { why_step } else { why_budget }
                )
            })
            .collect();
        println!("{}: {}", skipped, list.join(", "));
    }
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(
        stream,
        "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code,
        ctype,
        body.len(),
        body
    );
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:13110").expect("bind 127.0.0.1:13110");
    println!("ARA 1311 Museum Guide at http://127.0.0.1:13110");
    for stream in listener.incoming() {
        let mut stream = match stream {
            Ok(s) => s,
            Err(_) => continue,
        };
        // Read headers + full body (Content-Length), packets may arrive split.
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 {
                break;
            }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos]
                    .lines()
                    .find_map(|l| {
                        l.to_lowercase()
                            .strip_prefix("content-length:")
                            .and_then(|v| v.trim().parse().ok())
                    })
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want {
                    break;
                }
            }
            if raw.len() > 1_000_000 {
                break;
            }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(
                &mut stream,
                "200 OK",
                "application/json",
                "{\"ok\":true,\"agente\":\"ara1311\",\"porta\":13110}",
            );
        } else if first.starts_with("GET /api/demo") {
            let r = build_route(&demo_request()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &route_json(&r));
        } else if first.starts_with("POST /api/route") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_request(body).and_then(|q| build_route(&q)) {
                Ok(r) => respond(&mut stream, "200 OK", "application/json", &route_json(&r)),
                Err(e) => respond(
                    &mut stream,
                    "400 Bad Request",
                    "application/json",
                    &format!("{{\"error\":\"{}\"}}", ara1311::json::escape(&e)),
                ),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(
                &mut stream,
                "404 Not Found",
                "application/json",
                "{\"error\":\"not found\"}",
            );
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args
        .windows(2)
        .find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str())
        .unwrap_or("en");
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1311 1.0.0"),
        "demo" => show(&build_route(&demo_request()).unwrap(), lang),
        "route" | "roteiro" | "ruta" => {
            let path = args.get(1).expect("usage: ara1311 route exemplo/museu.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let req = parse_request(&raw).expect("parse request");
            show(&build_route(&req).expect("build route"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_request())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | route <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
