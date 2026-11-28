use super::*;
use crate::params::Args;
use serde_json::Map;

#[test]
fn the_importers_name_their_files_and_options() {
    let all = builtin();
    let epr = all.iter().find(|i| i.name == "epr").unwrap();
    assert!(epr.reads("Haus.EPR") && epr.reads("a.b.epr") && !epr.reads("haus.oec") && !epr.reads("epr"));
    assert_eq!(epr.params.iter().map(|p| p.name.as_ref()).collect::<Vec<_>>(), ["fit"]);
    assert!((epr.run)(b"no project", &Args(&Map::new())).is_err());
}
