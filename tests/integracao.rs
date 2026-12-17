use ara1143::grafico::chart_svg;
use ara1143::json::parse_environments;
use ara1143::nucleo::{assess, band, demo_environments, fixes_for, score, summary_json, Environment};
use ara1143::web::PAGE;

fn env(name: &str, noise: f64, captions: bool, hearing_loop: bool, lighting: f64, distance_m: f64) -> Environment {
    Environment { name: name.into(), noise, captions, hearing_loop, lighting, distance_m }
}

#[test]
fn demo_ranking_worst_first() {
    let s = assess(&demo_environments()).unwrap();
    assert_eq!(s.count, 6);
    assert_eq!(s.worst, "Busy cafe");
    assert_eq!(s.best, "Classroom A");
    assert_eq!(s.mean_score, 52.58);
    assert_eq!(s.accessible, 2);
    assert_eq!(s.difficult_or_worse, 4);
    for w in s.ranking.windows(2) {
        assert!(w[0].score <= w[1].score);
    }
    assert_eq!(s.ranking[0].score, 26.0);
    assert_eq!(s.ranking[5].score, 83.0);
}

#[test]
fn formula_and_bands() {
    // 45 + 20 + 15 + 2*10 - 0 - 0 = 100 (ceiling)
    assert_eq!(score(&env("x", 0.0, true, true, 10.0, 0.0)), 100.0);
    // 45 - 30 - 20 = -5 -> clamped to 0; distance penalty caps at 20 m
    assert_eq!(score(&env("x", 10.0, false, false, 0.0, 50.0)), 0.0);
    assert_eq!(score(&env("x", 10.0, false, false, 0.0, 20.0)), 0.0);
    // 45 + 14 - 15 - 3 = 41
    assert_eq!(score(&env("x", 5.0, false, false, 7.0, 3.0)), 41.0);
    assert_eq!(band(75.0), "accessible");
    assert_eq!(band(74.9), "partial");
    assert_eq!(band(55.0), "partial");
    assert_eq!(band(35.0), "difficult");
    assert_eq!(band(34.9), "very_difficult");
}

#[test]
fn fixes_by_code() {
    let cafe = env("cafe", 9.0, false, false, 5.0, 2.0);
    assert_eq!(
        fixes_for(&cafe, score(&cafe)),
        vec!["enable_captions", "hearing_loop", "reduce_noise", "improve_lighting", "written_summary", "visual_alerts"]
    );
    let room = env("room", 3.0, true, true, 8.0, 4.0);
    assert!(fixes_for(&room, score(&room)).is_empty());
    let cinema = env("cinema", 2.0, true, false, 3.0, 12.0);
    // quiet room: no hearing_loop fix, but lighting/distance/summary apply
    assert_eq!(fixes_for(&cinema, score(&cinema)), vec!["improve_lighting", "sit_closer", "written_summary"]);
}

#[test]
fn consolidated_plan() {
    let s = assess(&demo_environments()).unwrap();
    // written_summary hits the 4 difficult-or-worse environments, first in plan
    assert_eq!(s.plan[0], ("written_summary", 4));
    assert!(s.plan.contains(&("enable_captions", 3)));
    assert!(s.plan.contains(&("visual_alerts", 2)));
}

#[test]
fn validation_errors() {
    assert!(assess(&[]).is_err());
    assert!(assess(&[env(" ", 1.0, true, true, 5.0, 1.0)]).is_err());
    assert!(assess(&[env("x", 11.0, true, true, 5.0, 1.0)]).is_err());
    assert!(assess(&[env("x", 1.0, true, true, -1.0, 1.0)]).is_err());
    assert!(assess(&[env("x", 1.0, true, true, 5.0, 101.0)]).is_err());
    assert!(assess(&[env("x", f64::NAN, true, true, 5.0, 1.0)]).is_err());
    let dup = vec![env("x", 1.0, true, true, 5.0, 1.0), env("x", 2.0, true, true, 5.0, 1.0)];
    assert!(assess(&dup).is_err());
    assert!(parse_environments("{}").is_err());
    // missing boolean field is an error, not a silent default
    assert!(parse_environments(
        "{\"environments\":[{\"name\":\"x\",\"noise\":1,\"lighting\":5,\"distance_m\":1}]}"
    ).is_err());
}

#[test]
fn parse_example_and_json() {
    let raw = std::fs::read_to_string("exemplo/ambientes.json").unwrap();
    let envs = parse_environments(&raw).unwrap();
    assert_eq!(envs.len(), 6);
    let s = assess(&envs).unwrap();
    let json = summary_json(&s);
    assert!(json.contains("\"worst\":\"Busy cafe\""));
    assert!(json.contains("\"band\":\"very_difficult\""));
    assert!(json.contains("\"code\":\"written_summary\""));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_environments()), chart_svg(&demo_environments()));
    assert!(chart_svg(&demo_environments()).contains("Busy cafe"));
}

#[test]
fn trilingual_page() {
    for needle in ["en:{", "pt:{", "es:{", "localStorage", "ara1143-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"",
                   "captionbar", "/api/support"] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    // Same key set in the three dictionaries: each key appears exactly 3x
    // as a dictionary entry ({key:" or ,key:").
    for key in ["title", "subtitle", "caption", "environments", "fixes", "ranking",
                "plan", "try", "analyze", "limits", "formula", "accessible",
                "very_difficult", "enable_captions", "hearing_loop", "reduce_noise",
                "improve_lighting", "sit_closer", "written_summary", "visual_alerts",
                "mean", "worst", "best", "ok", "err", "nofixes", "speaking"] {
        let n = PAGE.matches(&format!("{{{key}:\"")).count()
            + PAGE.matches(&format!(",{key}:\"")).count();
        assert_eq!(n, 3, "key {key}");
    }
    // Honest health limits in all three languages.
    for needle in ["NOT medical advice", "same day", "tinnitus",
                   "NÃO é aconselhamento médico", "no mesmo dia", "Zumbido persistente",
                   "NO es consejo médico", "el mismo día"] {
        assert!(PAGE.contains(needle), "missing limit: {needle}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.md", "README.pt-BR.md", "README.es.md",
                     "assets/demo.gif", "assets/print.png", "assets/grafico.svg",
                     "assets/logo.svg", "exemplo/ambientes.json", "11430"] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
    let en = std::fs::read_to_string("README.md").unwrap();
    assert!(en.contains("NOT medical advice") && en.contains("same day"));
    let pt = std::fs::read_to_string("README.pt-BR.md").unwrap();
    assert!(pt.contains("NÃO é aconselhamento médico") && pt.contains("no mesmo dia"));
    let es = std::fs::read_to_string("README.es.md").unwrap();
    assert!(es.contains("NO es consejo médico") && es.contains("el mismo día"));
}
