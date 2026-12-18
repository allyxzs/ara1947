use ara1947::grafico::grafico_svg;
use ara1947::json;
use ara1947::nucleo::{chart_data, demo_input, guide, GuideInput, PREPARATIONS};
use ara1947::web::PAGE;
use std::io::{Read, Write};
use std::net::TcpListener;

fn input(prep: &str, kg: f64) -> GuideInput {
    GuideInput { preparation: prep.into(), roots_kg: kg }
}

#[test]
fn demo_tucupi_with_safety_warnings() {
    let r = guide(&demo_input()).unwrap();
    assert_eq!(r.main_yield, 6.0);
    assert_eq!(r.yield_unit, "L tucupi");
    assert_eq!(r.boil_min, 240.0);
    assert!(r.warnings.iter().any(|w| w == "bitter_raw_toxic"));
    assert!(r.warnings.iter().any(|w| w == "long_boil"));
    assert!(r.warnings.iter().any(|w| w == "learn_locally"));
}

#[test]
fn yields_for_all_preparations() {
    assert_eq!(guide(&input("farinha", 10.0)).unwrap().main_yield, 3.2);
    assert_eq!(guide(&input("tapioca_goma", 20.0)).unwrap().main_yield, 5.0);
    assert_eq!(guide(&input("manicoba", 10.0)).unwrap().boil_min, 10080.0);
    for prep in PREPARATIONS {
        let r = guide(&input(prep, 5.0)).unwrap();
        assert!(r.main_yield > 0.0, "{}", prep);
        assert!(!r.steps.is_empty());
        assert!(r.warnings.iter().any(|w| w == "bitter_raw_toxic"), "{}", prep);
    }
    assert_eq!(chart_data().len(), 7);
}

#[test]
fn validation_and_json_parse() {
    assert!(guide(&input("pizza", 10.0)).is_err());
    assert!(guide(&input("tucupi", 0.0)).is_err());
    assert!(guide(&input("tucupi", 9999.0)).is_err());
    let src = "{\"preparation\": \"farinha\", \"roots_kg\": 12.5}";
    assert_eq!(json::get_string(src, "preparation").unwrap(), "farinha");
    assert_eq!(json::get_number(src, "roots_kg").unwrap(), 12.5);
}

#[test]
fn grafico_deterministic() {
    assert_eq!(grafico_svg(), grafico_svg());
    assert!(grafico_svg().contains("tucupi"));
}

#[test]
fn page_trilingual_and_readmes() {
    for lab in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(lab), "{}", lab);
    }
    assert!(PAGE.contains("localStorage"));
    // every i18n key appears once per language (en/pt/es)
    for key in ["title", "subtitle", "hero", "run", "demo", "result", "note", "footer",
                "f_preparation", "f_roots_kg", "opt_tucupi", "r_main_yield",
                "w_bitter_raw_toxic", "w_long_boil"] {
        let pat = format!("\"{}\":", key);
        assert_eq!(PAGE.matches(&pat).count(), 3, "key {}", key);
    }
    for name in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(name).unwrap();
        for other in ["README.md", "README.pt-BR.md", "README.es.md"] {
            assert!(text.contains(other), "{} -> {}", name, other);
        }
        assert!(text.contains("assets/demo.gif"), "{}", name);
    }
}

#[test]
fn server_health_demo_post() {
    let listener = TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || { let _ = ara1947::web::handle(&listener); });
    let request = |req: &str| -> String {
        let mut s = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        s.write_all(req.as_bytes()).unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).unwrap();
        out
    };
    let health = request("GET /api/health HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(health.contains("\"agente\":\"ara1947\""), "{}", health);
    let demo = request("GET /api/demo HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(demo.contains("tucupi"), "{}", demo);
    let body = "{\"preparation\":\"farinha\",\"roots_kg\":10}";
    let post = request(&format!(
        "POST /api/guide HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        body.len(), body));
    assert!(post.contains("200 OK"), "{}", post);
    assert!(post.contains("3.2"), "{}", post);
    let missing = request("GET /nope HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(missing.contains("404"), "{}", missing);
}
