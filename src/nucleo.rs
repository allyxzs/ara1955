//! Kitchen brigade planning: demand vs capacity per station.
use crate::json::{escape, fmt_num, get_number, get_objects, get_string, round1};

#[derive(Debug, Clone)]
pub struct Station {
    pub name: String,
    pub role: String,
    pub capacity_per_hour: f64,
    pub staff: f64,
    pub share: f64,
}

#[derive(Debug, Clone)]
pub struct Input {
    pub covers: f64,
    pub service_minutes: f64,
    pub stations: Vec<Station>,
}

#[derive(Debug, Clone)]
pub struct StationResult {
    pub name: String,
    pub role: String,
    pub demand: f64,
    pub capacity: f64,
    pub load_pct: f64,
    pub status: String,
    pub suggested_staff: f64,
}

#[derive(Debug, Clone)]
pub struct Result_ {
    pub covers: f64,
    pub service_minutes: f64,
    pub tickets_per_15min: f64,
    pub bottleneck: String,
    pub bottleneck_load_pct: f64,
    pub overloaded: usize,
    pub stations: Vec<StationResult>,
}

pub fn demo_input() -> Input {
    Input {
        covers: 180.0,
        service_minutes: 150.0,
        stations: vec![
            Station { name: "Grill".into(), role: "chef de partie".into(), capacity_per_hour: 45.0, staff: 2.0, share: 0.8 },
            Station { name: "Saute".into(), role: "chef de partie".into(), capacity_per_hour: 35.0, staff: 1.0, share: 0.6 },
            Station { name: "Garde manger".into(), role: "commis".into(), capacity_per_hour: 60.0, staff: 1.0, share: 0.5 },
            Station { name: "Pastry".into(), role: "pastry cook".into(), capacity_per_hour: 30.0, staff: 1.0, share: 0.4 },
            Station { name: "Pass".into(), role: "expediter".into(), capacity_per_hour: 90.0, staff: 1.0, share: 1.0 },
        ],
    }
}

pub fn parse_input(src: &str) -> Result<Input, String> {
    let covers = get_number(src, "covers").ok_or("missing covers")?;
    let service_minutes = get_number(src, "service_minutes").ok_or("missing service_minutes")?;
    let objs = get_objects(src, "stations");
    if objs.is_empty() { return Err("stations must be a non-empty array".into()); }
    let mut stations = Vec::new();
    for o in &objs {
        stations.push(Station {
            name: get_string(o, "name").ok_or("station missing name")?,
            role: get_string(o, "role").unwrap_or_else(|| "cook".into()),
            capacity_per_hour: get_number(o, "capacity_per_hour").ok_or("station missing capacity_per_hour")?,
            staff: get_number(o, "staff").unwrap_or(1.0),
            share: get_number(o, "share").unwrap_or(1.0),
        });
    }
    Ok(Input { covers, service_minutes, stations })
}

pub fn plan(input: &Input) -> Result<Result_, String> {
    if input.covers <= 0.0 { return Err("covers must be positive".into()); }
    if input.service_minutes <= 0.0 { return Err("service_minutes must be positive".into()); }
    if input.stations.is_empty() { return Err("stations must be a non-empty array".into()); }
    let hours = input.service_minutes / 60.0;
    let mut stations = Vec::new();
    for st in &input.stations {
        if st.capacity_per_hour <= 0.0 { return Err(format!("station {} capacity_per_hour must be positive", st.name)); }
        if st.staff <= 0.0 { return Err(format!("station {} staff must be positive", st.name)); }
        if st.share < 0.0 || st.share > 1.0 { return Err(format!("station {} share must be between 0 and 1", st.name)); }
        let demand = input.covers * st.share;
        let capacity = st.capacity_per_hour * st.staff * hours;
        let load = demand / capacity * 100.0;
        let status = if load > 100.0 { "overloaded" } else if load >= 85.0 { "busy" } else { "ok" };
        let suggested = (demand / (st.capacity_per_hour * hours)).ceil().max(1.0);
        stations.push(StationResult {
            name: st.name.clone(), role: st.role.clone(),
            demand: round1(demand), capacity: round1(capacity),
            load_pct: round1(load), status: status.into(), suggested_staff: suggested,
        });
    }
    let bottleneck = stations.iter().max_by(|a, b| a.load_pct.partial_cmp(&b.load_pct).unwrap()).unwrap().clone();
    Ok(Result_ {
        covers: input.covers,
        service_minutes: input.service_minutes,
        tickets_per_15min: round1(input.covers / (input.service_minutes / 15.0)),
        bottleneck: bottleneck.name,
        bottleneck_load_pct: bottleneck.load_pct,
        overloaded: stations.iter().filter(|s| s.status == "overloaded").count(),
        stations,
    })
}

pub fn result_json(r: &Result_) -> String {
    let sts: Vec<String> = r.stations.iter().map(|s| format!(
        "{{\"name\":\"{}\",\"role\":\"{}\",\"demand\":{},\"capacity\":{},\"load_pct\":{},\"status\":\"{}\",\"suggested_staff\":{}}}",
        escape(&s.name), escape(&s.role), fmt_num(s.demand), fmt_num(s.capacity),
        fmt_num(s.load_pct), s.status, fmt_num(s.suggested_staff)
    )).collect();
    format!(
        "{{\n  \"covers\": {},\n  \"service_minutes\": {},\n  \"tickets_per_15min\": {},\n  \"bottleneck\": \"{}\",\n  \"bottleneck_load_pct\": {},\n  \"overloaded_stations\": {},\n  \"stations\": [{}]\n}}",
        fmt_num(r.covers), fmt_num(r.service_minutes), fmt_num(r.tickets_per_15min),
        escape(&r.bottleneck), fmt_num(r.bottleneck_load_pct), r.overloaded,
        sts.join(", ")
    )
}

pub fn run_json(src: &str) -> Result<String, String> {
    Ok(result_json(&plan(&parse_input(src)?)?))
}

pub fn demo_result() -> Result<String, String> {
    Ok(result_json(&plan(&demo_input())?))
}

pub fn demo_bars() -> Vec<(String, f64, String)> {
    plan(&demo_input()).unwrap().stations.iter()
        .map(|s| (format!("{} load", s.name), s.load_pct, "%".to_string())).collect()
}
