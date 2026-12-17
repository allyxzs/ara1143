//! Core of ARA 1143 Hearing Support: hearing-accessibility score per
//! communication environment, practical fixes, ranking and support plan.
//!
//! Transparent formula (0-100):
//!   score = clamp(45 base
//!                 + 20 if captions are available
//!                 + 15 if a hearing loop is available
//!                 + 2 * lighting (0-10)
//!                 - 3 * noise (0-10)
//!                 - min(distance_m, 20),
//!                 0, 100)
//! Bands: >= 75 accessible, >= 55 partial, >= 35 difficult, else very_difficult.
//!
//! Honest limits: practical accessibility/communication support only. This is
//! NOT medical advice or a diagnosis and does not replace an ENT doctor, a
//! speech-language therapist, an audiologist or professional hearing-aid
//! fitting. Sudden hearing loss: seek professional care urgently (same day).
//! Persistent tinnitus: see a professional.

#[derive(Debug, Clone, PartialEq)]
pub struct Environment {
    pub name: String,
    pub noise: f64,       // 0-10
    pub captions: bool,
    pub hearing_loop: bool,
    pub lighting: f64,    // 0-10, face visibility for lip-reading
    pub distance_m: f64,  // metres to the speaker, 0-100
}

#[derive(Debug, Clone, PartialEq)]
pub struct Assessment {
    pub name: String,
    pub noise: f64,
    pub captions: bool,
    pub hearing_loop: bool,
    pub lighting: f64,
    pub distance_m: f64,
    pub score: f64, // 0-100
    pub band: &'static str, // accessible|partial|difficult|very_difficult
    pub fixes: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean_score: f64,
    pub accessible: usize,
    pub difficult_or_worse: usize,
    pub worst: String,
    pub best: String,
    pub ranking: Vec<Assessment>, // worst -> best
    pub plan: Vec<(&'static str, usize)>, // fix code -> environments affected
}

/// Canonical order of the practical fix codes.
pub const FIX_ORDER: [&str; 7] = [
    "enable_captions",
    "hearing_loop",
    "reduce_noise",
    "improve_lighting",
    "sit_closer",
    "written_summary",
    "visual_alerts",
];

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}
fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

pub fn score(e: &Environment) -> f64 {
    let raw = 45.0
        + if e.captions { 20.0 } else { 0.0 }
        + if e.hearing_loop { 15.0 } else { 0.0 }
        + 2.0 * e.lighting
        - 3.0 * e.noise
        - e.distance_m.min(20.0);
    round1(raw.clamp(0.0, 100.0))
}

pub fn band(score: f64) -> &'static str {
    if score >= 75.0 {
        "accessible"
    } else if score >= 55.0 {
        "partial"
    } else if score >= 35.0 {
        "difficult"
    } else {
        "very_difficult"
    }
}

/// Practical fixes for one environment, in canonical order.
pub fn fixes_for(e: &Environment, score: f64) -> Vec<&'static str> {
    let mut fixes = Vec::new();
    if !e.captions {
        fixes.push("enable_captions");
    }
    if !e.hearing_loop && e.noise >= 3.0 {
        fixes.push("hearing_loop");
    }
    if e.noise >= 6.0 {
        fixes.push("reduce_noise");
    }
    if e.lighting < 6.0 {
        fixes.push("improve_lighting");
    }
    if e.distance_m > 4.0 {
        fixes.push("sit_closer");
    }
    if score < 55.0 {
        fixes.push("written_summary");
    }
    if score < 35.0 {
        fixes.push("visual_alerts");
    }
    fixes
}

pub fn assess(envs: &[Environment]) -> Result<Summary, String> {
    if envs.is_empty() {
        return Err("no environments".into());
    }
    let mut ranking = Vec::new();
    for e in envs {
        if e.name.trim().is_empty() {
            return Err("environment without name".into());
        }
        if envs.iter().filter(|x| x.name == e.name).count() > 1 {
            return Err(format!("duplicate environment name: {}", e.name));
        }
        for (label, v) in [("noise", e.noise), ("lighting", e.lighting)] {
            if !v.is_finite() || !(0.0..=10.0).contains(&v) {
                return Err(format!("{} out of 0..10 in {}", label, e.name));
            }
        }
        if !e.distance_m.is_finite() || !(0.0..=100.0).contains(&e.distance_m) {
            return Err(format!("distance_m out of 0..100 in {}", e.name));
        }
        let s = score(e);
        ranking.push(Assessment {
            name: e.name.clone(),
            noise: e.noise,
            captions: e.captions,
            hearing_loop: e.hearing_loop,
            lighting: e.lighting,
            distance_m: e.distance_m,
            score: s,
            band: band(s),
            fixes: fixes_for(e, s),
        });
    }
    // Worst first; name breaks ties deterministically.
    ranking.sort_by(|a, b| {
        a.score
            .partial_cmp(&b.score)
            .unwrap()
            .then_with(|| a.name.cmp(&b.name))
    });
    let mean = round2(ranking.iter().map(|a| a.score).sum::<f64>() / ranking.len() as f64);
    // Consolidated support plan: most-affected fixes first, canonical tie-break.
    let mut plan: Vec<(&'static str, usize)> = FIX_ORDER
        .iter()
        .map(|code| {
            (
                *code,
                ranking.iter().filter(|a| a.fixes.contains(code)).count(),
            )
        })
        .filter(|(_, n)| *n > 0)
        .collect();
    plan.sort_by(|a, b| b.1.cmp(&a.1));
    Ok(Summary {
        count: ranking.len(),
        mean_score: mean,
        accessible: ranking.iter().filter(|a| a.band == "accessible").count(),
        difficult_or_worse: ranking
            .iter()
            .filter(|a| a.band == "difficult" || a.band == "very_difficult")
            .count(),
        worst: ranking[0].name.clone(),
        best: ranking[ranking.len() - 1].name.clone(),
        ranking,
        plan,
    })
}

/// Deterministic fictional demo (reference date 2026-12-17).
pub fn demo_environments() -> Vec<Environment> {
    vec![
        Environment { name: "Classroom A".into(), noise: 3.0, captions: true, hearing_loop: true, lighting: 8.0, distance_m: 4.0 },
        Environment { name: "Cinema".into(), noise: 2.0, captions: true, hearing_loop: false, lighting: 3.0, distance_m: 12.0 },
        Environment { name: "Office meeting".into(), noise: 5.0, captions: false, hearing_loop: false, lighting: 7.0, distance_m: 3.0 },
        Environment { name: "Family dinner".into(), noise: 7.0, captions: false, hearing_loop: false, lighting: 6.0, distance_m: 1.5 },
        Environment { name: "Lecture hall".into(), noise: 4.0, captions: true, hearing_loop: true, lighting: 9.0, distance_m: 8.0 },
        Environment { name: "Busy cafe".into(), noise: 9.0, captions: false, hearing_loop: false, lighting: 5.0, distance_m: 2.0 },
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let items: Vec<String> = s
        .ranking
        .iter()
        .map(|a| {
            let fixes: Vec<String> = a.fixes.iter().map(|x| format!("\"{}\"", x)).collect();
            format!(
                "{{\"name\":\"{}\",\"noise\":{},\"captions\":{},\"hearing_loop\":{},\"lighting\":{},\"distance_m\":{},\"score\":{},\"band\":\"{}\",\"fixes\":[{}]}}",
                crate::json::escape(&a.name), a.noise, a.captions, a.hearing_loop,
                a.lighting, a.distance_m, a.score, a.band, fixes.join(",")
            )
        })
        .collect();
    let plan: Vec<String> = s
        .plan
        .iter()
        .map(|(code, n)| format!("{{\"code\":\"{}\",\"environments\":{}}}", code, n))
        .collect();
    format!(
        "{{\"agent\":\"ara1143\",\"date\":\"2026-12-17\",\"count\":{},\"mean_score\":{},\"accessible\":{},\"difficult_or_worse\":{},\"worst\":\"{}\",\"best\":\"{}\",\"ranking\":[{}],\"plan\":[{}]}}",
        s.count, s.mean_score, s.accessible, s.difficult_or_worse,
        crate::json::escape(&s.worst), crate::json::escape(&s.best),
        items.join(","), plan.join(",")
    )
}
