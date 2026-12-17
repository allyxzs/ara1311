//! Core of ARA 1311 Museum Guide: build a visit route with stories.
//!
//! Selection is greedy by appeal density: effective appeal (appeal plus a
//! +25 interest bonus when the room theme matches) divided by minutes.
//! Rooms are then visited in the order they were listed (the floor-plan
//! order), so the route walks the building instead of zig-zagging by score.

#[derive(Debug, Clone, PartialEq)]
pub struct Room {
    pub name: String,
    pub theme: String,
    pub minutes: f64,
    pub appeal: f64,
    pub step_free: bool,
    pub highlight: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub budget_minutes: f64,
    pub interest: String,
    pub step_free_only: bool,
    pub rooms: Vec<Room>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Stop {
    pub order: usize,
    pub name: String,
    pub theme: String,
    pub minutes: f64,
    pub appeal: f64,
    pub step_free: bool,
    pub highlight: String,
    pub density: f64,
    pub interest_match: bool,
    pub cumulative: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Skipped {
    pub name: String,
    pub reason: &'static str, // step_free | budget
    pub minutes: f64,
    pub appeal: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    pub budget_minutes: f64,
    pub interest: String,
    pub step_free_only: bool,
    pub total_minutes: f64,
    pub remaining_minutes: f64,
    pub total_appeal: f64,
    pub stops: Vec<Stop>,
    pub skipped: Vec<Skipped>,
    /// Every room in input order with its fate, for the floor plan.
    pub plan: Vec<PlanRoom>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlanRoom {
    pub name: String,
    pub theme: String,
    pub minutes: f64,
    pub appeal: f64,
    pub step_free: bool,
    pub highlight: String,
    pub stop_order: usize, // 0 = not on the route
    pub skip_reason: &'static str, // "" | step_free | budget
}

pub const INTEREST_BONUS: f64 = 25.0;

pub fn interest_match(room: &Room, interest: &str) -> bool {
    !interest.trim().is_empty()
        && room.theme.trim().eq_ignore_ascii_case(interest.trim())
}

/// Appeal per minute, with the interest bonus folded in.
pub fn density(room: &Room, interest: &str) -> f64 {
    let bonus = if interest_match(room, interest) { INTEREST_BONUS } else { 0.0 };
    round2((room.appeal + bonus) / room.minutes)
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

fn validate(req: &Request) -> Result<(), String> {
    if !(req.budget_minutes > 0.0 && req.budget_minutes <= 720.0) {
        return Err("budgetMinutes must be in (0, 720]".into());
    }
    if req.rooms.is_empty() {
        return Err("no rooms".into());
    }
    for r in &req.rooms {
        if r.name.trim().is_empty() {
            return Err("room without name".into());
        }
        if !(r.minutes > 0.0 && r.minutes <= 240.0) {
            return Err(format!("minutes out of (0, 240] in {}", r.name));
        }
        if !(0.0..=100.0).contains(&r.appeal) {
            return Err(format!("appeal out of 0..100 in {}", r.name));
        }
    }
    Ok(())
}

pub fn build_route(req: &Request) -> Result<Route, String> {
    validate(req)?;
    // Rank candidates by density, then appeal, then name (deterministic).
    let mut ranked: Vec<usize> = (0..req.rooms.len()).collect();
    ranked.sort_by(|&a, &b| {
        let (ra, rb) = (&req.rooms[a], &req.rooms[b]);
        density(rb, &req.interest)
            .partial_cmp(&density(ra, &req.interest))
            .unwrap()
            .then(rb.appeal.partial_cmp(&ra.appeal).unwrap())
            .then(ra.name.cmp(&rb.name))
    });

    let mut chosen = vec![false; req.rooms.len()];
    let mut reason: Vec<&'static str> = vec![""; req.rooms.len()];
    let mut total = 0.0;
    for &i in &ranked {
        let r = &req.rooms[i];
        if req.step_free_only && !r.step_free {
            reason[i] = "step_free";
        } else if total + r.minutes <= req.budget_minutes {
            chosen[i] = true;
            total += r.minutes;
        } else {
            reason[i] = "budget";
        }
    }

    // Walk the route in floor-plan (input) order.
    let mut stops = Vec::new();
    let mut cumulative = 0.0;
    let mut stop_order = vec![0usize; req.rooms.len()];
    for (i, r) in req.rooms.iter().enumerate() {
        if chosen[i] {
            cumulative += r.minutes;
            let order = stops.len() + 1;
            stop_order[i] = order;
            stops.push(Stop {
                order,
                name: r.name.clone(),
                theme: r.theme.clone(),
                minutes: r.minutes,
                appeal: r.appeal,
                step_free: r.step_free,
                highlight: r.highlight.clone(),
                density: density(r, &req.interest),
                interest_match: interest_match(r, &req.interest),
                cumulative,
            });
        }
    }
    let skipped: Vec<Skipped> = req
        .rooms
        .iter()
        .enumerate()
        .filter(|(i, _)| !chosen[*i])
        .map(|(i, r)| Skipped {
            name: r.name.clone(),
            reason: reason[i],
            minutes: r.minutes,
            appeal: r.appeal,
        })
        .collect();
    let plan: Vec<PlanRoom> = req
        .rooms
        .iter()
        .enumerate()
        .map(|(i, r)| PlanRoom {
            name: r.name.clone(),
            theme: r.theme.clone(),
            minutes: r.minutes,
            appeal: r.appeal,
            step_free: r.step_free,
            highlight: r.highlight.clone(),
            stop_order: stop_order[i],
            skip_reason: reason[i],
        })
        .collect();

    Ok(Route {
        budget_minutes: req.budget_minutes,
        interest: req.interest.clone(),
        step_free_only: req.step_free_only,
        total_minutes: total,
        remaining_minutes: round2(req.budget_minutes - total),
        total_appeal: stops.iter().map(|s| s.appeal).sum(),
        stops,
        skipped,
        plan,
    })
}

fn room(name: &str, theme: &str, minutes: f64, appeal: f64, step_free: bool, highlight: &str) -> Room {
    Room {
        name: name.into(),
        theme: theme.into(),
        minutes,
        appeal,
        step_free,
        highlight: highlight.into(),
    }
}

/// Fictional, fixed demo museum (reference date 2026-12-17).
pub fn demo_request() -> Request {
    Request {
        budget_minutes: 120.0,
        interest: "art".into(),
        step_free_only: true,
        rooms: vec![
            room("Atrium of Maps", "history", 15.0, 82.0, true,
                 "A floor mosaic charts every coastline the museum's founders ever sailed."),
            room("Maritime Gallery", "sea", 25.0, 90.0, true,
                 "The lighthouse lens still turns once an hour, exactly as it did in 1911."),
            room("Print Workshop", "art", 20.0, 88.0, true,
                 "A working press prints a fresh poster for whoever turns the crank."),
            room("Clock Tower Stairs", "engineering", 15.0, 95.0, false,
                 "Ninety-two steps climb past the gears that ring the harbour bell."),
            room("Portrait Rooms", "art", 30.0, 92.0, true,
                 "Three centuries of faces watch you back; the last room is all mirrors."),
            room("Natural Curiosities", "nature", 25.0, 76.0, true,
                 "A two-headed calf, a meteorite, and a drawer of impossible shells."),
            room("Ceramic Court", "craft", 15.0, 68.0, true,
                 "Tiles from forty kilns tile the walls in one continuous blue wave."),
            room("Archive Vault", "history", 20.0, 60.0, true,
                 "Letters, tickets and ship manifests sleep in cedar drawers."),
        ],
    }
}

pub fn route_json(r: &Route) -> String {
    let esc = crate::json::escape;
    let stops: Vec<String> = r
        .stops
        .iter()
        .map(|s| {
            format!(
                "{{\"order\":{},\"name\":\"{}\",\"theme\":\"{}\",\"minutes\":{},\"appeal\":{},\"stepFree\":{},\"highlight\":\"{}\",\"density\":{},\"interestMatch\":{},\"cumulative\":{}}}",
                s.order, esc(&s.name), esc(&s.theme), s.minutes, s.appeal, s.step_free,
                esc(&s.highlight), s.density, s.interest_match, s.cumulative
            )
        })
        .collect();
    let skipped: Vec<String> = r
        .skipped
        .iter()
        .map(|s| {
            format!(
                "{{\"name\":\"{}\",\"reason\":\"{}\",\"minutes\":{},\"appeal\":{}}}",
                esc(&s.name), s.reason, s.minutes, s.appeal
            )
        })
        .collect();
    let plan: Vec<String> = r
        .plan
        .iter()
        .map(|p| {
            format!(
                "{{\"name\":\"{}\",\"theme\":\"{}\",\"minutes\":{},\"appeal\":{},\"stepFree\":{},\"highlight\":\"{}\",\"stopOrder\":{},\"skipReason\":\"{}\"}}",
                esc(&p.name), esc(&p.theme), p.minutes, p.appeal, p.step_free,
                esc(&p.highlight), p.stop_order, p.skip_reason
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1311\",\"date\":\"2026-12-17\",\"budgetMinutes\":{},\"interest\":\"{}\",\"stepFreeOnly\":{},\"totalMinutes\":{},\"remainingMinutes\":{},\"totalAppeal\":{},\"stops\":[{}],\"skipped\":[{}],\"plan\":[{}]}}",
        r.budget_minutes, esc(&r.interest), r.step_free_only, r.total_minutes,
        r.remaining_minutes, r.total_appeal, stops.join(","), skipped.join(","), plan.join(",")
    )
}
