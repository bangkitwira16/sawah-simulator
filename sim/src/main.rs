use sim::*;
fn season(p: Planner) -> String {
    let days: Vec<String> = run(p, 1, 90).iter()
        .map(|d| format!("{{\"inflow\":{},\"short\":{},\"store\":{:?}}}", d.inflow, d.short, d.store))
        .collect();
    format!("[{}]", days.join(","))
}
fn main() {
    println!("{{\"cap\":{},\"rotation\":{},\"deficit\":{}}}", CAP, season(Planner::Rotation), season(Planner::DeficitFirst));
    let total = |p| (0..200).map(|s| run(p, s, 90).iter().map(|d| d.short).sum::<usize>()).sum::<usize>();
    eprintln!("shortage paddy-days, 200 seeds: rotation={} deficit={}", total(Planner::Rotation), total(Planner::DeficitFirst));
}
