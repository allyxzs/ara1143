use ara1143::grafico::chart_svg;
use ara1143::json::parse_environments;
use ara1143::nucleo::{assess, demo_environments, summary_json, Summary};
use ara1143::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn disclaimer(lang: &str) -> &'static str {
    match lang {
        "pt" => "Limites honestos: apoio prático de acessibilidade/comunicação, NÃO é aconselhamento médico nem diagnóstico; não substitui otorrino, fonoaudiólogo, audiologista nem ajuste profissional de aparelho auditivo. Perda auditiva súbita: procurar atendimento profissional com urgência, no mesmo dia. Zumbido persistente: procurar um profissional.",
        "es" => "Límites honestos: apoyo práctico de accesibilidad/comunicación, NO es consejo médico ni diagnóstico; no sustituye al otorrino, al logopeda, al audiólogo ni al ajuste profesional del audífono. Pérdida auditiva súbita: buscar atención profesional con urgencia, el mismo día. Tinnitus persistente: consultar a un profesional.",
        _ => "Honest limits: practical accessibility/communication support, NOT medical advice or a diagnosis; it does not replace an ENT doctor, a speech-language therapist, an audiologist or professional hearing-aid fitting. Sudden hearing loss: seek professional care urgently, on the same day. Persistent tinnitus: see a professional.",
    }
}

fn show(s: &Summary, lang: &str) {
    let title = match lang {
        "pt" => "ARA 1143 — Apoio de Audição (demo, 2026-12-17)",
        "es" => "ARA 1143 — Apoyo Auditivo (demo, 2026-12-17)",
        _ => "ARA 1143 — Hearing Support (demo, 2026-12-17)",
    };
    println!("{}", title);
    println!("[CC] score = 45 + 20 captions + 15 hearing loop + 2*lighting - 3*noise - min(distance_m, 20), clamped 0-100");
    for a in &s.ranking {
        println!(
            "- {:<16} score {:>5.1} {:<15} noise {:.1} captions {} loop {} lighting {:.1} distance {:.1}m -> {}",
            a.name, a.score, a.band, a.noise, a.captions, a.hearing_loop, a.lighting,
            a.distance_m,
            if a.fixes.is_empty() { "ok".to_string() } else { a.fixes.join(", ") }
        );
    }
    let plan: Vec<String> = s.plan.iter().map(|(c, n)| format!("{} x{}", c, n)).collect();
    println!(
        "{} environments · mean score {:.2} · {} accessible · {} difficult or worse · worst {} · best {}",
        s.count, s.mean_score, s.accessible, s.difficult_or_worse, s.worst, s.best
    );
    println!("support plan: {}", plan.join(", "));
    println!("{}", disclaimer(lang));
}

fn respond(stream: &mut std::net::TcpStream, code: &str, ctype: &str, body: &str) {
    let _ = write!(stream, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
        code, ctype, body.len(), body);
}

fn serve() {
    let listener = TcpListener::bind("127.0.0.1:11430").expect("bind 127.0.0.1:11430");
    println!("ARA 1143 Hearing Support at http://127.0.0.1:11430");
    for stream in listener.incoming() {
        let mut stream = match stream { Ok(s) => s, Err(_) => continue };
        // Read headers + full body (Content-Length), packets may arrive split.
        let mut raw: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let n = stream.read(&mut buf).unwrap_or(0);
            if n == 0 { break; }
            raw.extend_from_slice(&buf[..n]);
            let text = String::from_utf8_lossy(&raw);
            if let Some(pos) = text.find("\r\n\r\n") {
                let want: usize = text[..pos].lines()
                    .find_map(|l| l.to_lowercase().strip_prefix("content-length:")
                        .and_then(|v| v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len() >= pos + 4 + want { break; }
            }
            if raw.len() > 1_000_000 { break; }
        }
        let req = String::from_utf8_lossy(&raw).to_string();
        let first = req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health") {
            respond(&mut stream, "200 OK", "application/json",
                "{\"ok\":true,\"agente\":\"ara1143\",\"porta\":11430}");
        } else if first.starts_with("GET /api/demo") {
            let s = assess(&demo_environments()).unwrap();
            respond(&mut stream, "200 OK", "application/json", &summary_json(&s));
        } else if first.starts_with("POST /api/support") {
            let body = req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_environments(body).and_then(|e| assess(&e)) {
                Ok(s) => respond(&mut stream, "200 OK", "application/json", &summary_json(&s)),
                Err(e) => respond(&mut stream, "400 Bad Request", "application/json",
                    &format!("{{\"error\":\"{}\"}}", e)),
            }
        } else if first.starts_with("GET / ") || first.starts_with("GET /index") {
            respond(&mut stream, "200 OK", "text/html; charset=utf-8", PAGE);
        } else {
            respond(&mut stream, "404 Not Found", "application/json", "{\"error\":\"not found\"}");
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let lang = args.windows(2).find(|w| w[0] == "--lang")
        .map(|w| w[1].as_str()).unwrap_or("en");
    if !["en", "pt", "es"].contains(&lang) {
        eprintln!("--lang must be en, pt or es");
        std::process::exit(2);
    }
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("demo");
    match cmd {
        "--version" | "version" => println!("ara1143 1.0.0"),
        "demo" => show(&assess(&demo_environments()).unwrap(), lang),
        "support" | "apoio" => {
            let path = args.get(1).expect("usage: ara1143 support exemplo/ambientes.json");
            let raw = std::fs::read_to_string(path).expect("read example");
            let envs = parse_environments(&raw).expect("parse environments");
            show(&assess(&envs).expect("support"), lang);
        }
        "grafico" => {
            let out = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out, chart_svg(&demo_environments())).expect("write chart");
            println!("wrote {}", out);
        }
        "serve" => serve(),
        _ => {
            eprintln!("commands: demo | support <file.json> (alias apoio) | grafico [out.svg] | serve | --version [--lang en|pt|es]");
            std::process::exit(2);
        }
    }
}
