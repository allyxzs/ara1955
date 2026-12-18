use ara1955::grafico::grafico_svg;
use ara1955::nucleo::{demo_input, parse_input, plan, run_json};
use ara1955::web::{handle, health_json, PAGINA};

#[test]
fn demo_bottleneck_is_saute_overloaded() {
    let r = plan(&demo_input()).unwrap();
    assert_eq!(r.bottleneck, "Saute");
    assert_eq!(r.bottleneck_load_pct, 123.4);
    assert_eq!(r.overloaded, 1);
    assert_eq!(r.tickets_per_15min, 18.0);
}

#[test]
fn station_loads_and_suggestions() {
    let r = plan(&demo_input()).unwrap();
    let grill = &r.stations[0];
    assert_eq!(grill.demand, 144.0);
    assert_eq!(grill.capacity, 225.0);
    assert_eq!(grill.load_pct, 64.0);
    assert_eq!(grill.status, "ok");
    assert_eq!(r.stations[1].suggested_staff, 2.0);
    assert_eq!(r.stations[3].status, "busy");
}

#[test]
fn parse_example_file() {
    let src = include_str!("../exemplo/brigade.json");
    let input = parse_input(src).unwrap();
    assert_eq!(input.stations.len(), 5);
    let out = run_json(src).unwrap();
    assert!(out.contains("\"bottleneck\": \"Saute\""));
}

#[test]
fn validation_errors() {
    assert!(run_json("{\"covers\":0,\"service_minutes\":60,\"stations\":[{\"name\":\"A\",\"capacity_per_hour\":10}]}").is_err());
    assert!(run_json("{\"covers\":10,\"service_minutes\":60,\"stations\":[]}").is_err());
    assert!(run_json("{\"covers\":10,\"service_minutes\":60,\"stations\":[{\"name\":\"A\",\"capacity_per_hour\":10,\"share\":2}]}").is_err());
    assert!(run_json("{}").is_err());
}

#[test]
fn health_and_api() {
    assert_eq!(health_json(), "{\"ok\":true,\"agente\":\"ara1955\",\"porta\":19550}");
    let (code, _, body) = handle("GET", "/api/demo", "");
    assert_eq!(code, 200);
    assert!(body.contains("bottleneck_load_pct"));
    let (code, _, _) = handle("POST", "/api/brigade", include_str!("../exemplo/brigade.json"));
    assert_eq!(code, 200);
    let (code, _, _) = handle("POST", "/api/brigade", "{}");
    assert_eq!(code, 400);
    let (code, _, _) = handle("GET", "/nope", "");
    assert_eq!(code, 404);
}

#[test]
fn grafico_is_deterministic_svg() {
    let a = grafico_svg();
    assert_eq!(a, grafico_svg());
    assert!(a.contains("<svg") && a.contains("Saute load") && a.contains("123.4"));
}

#[test]
fn page_is_trilingual() {
    for needle in ["Kitchen Brigade Notebook", "Caderno da Brigada de Cozinha",
                   "Cuaderno de la Brigada de Cocina", "data-lang=\"en\"", "data-lang=\"pt\"",
                   "data-lang=\"es\"", "localStorage", "ara1955-lang", "documentElement.lang"] {
        assert!(PAGINA.contains(needle), "missing {needle}");
    }
    // same i18n key set in the three dictionaries
    for key in ["title", "slogan", "inputLabel", "run", "resultLabel", "disclaimer", "footer", "stat1", "stat4"] {
        assert_eq!(PAGINA.matches(&format!("\"{key}\":")).count(), 3, "key {key}");
    }
}

#[test]
fn readmes_exist_and_link() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let text = std::fs::read_to_string(f).unwrap();
        assert!(text.contains("README.pt-BR.md") && text.contains("README.es.md"), "{f}");
        assert!(text.contains("assets/demo.gif"), "{f}");
    }
}
