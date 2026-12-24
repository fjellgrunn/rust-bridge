use fjell_bridge::{MemoryStore, Store, advance, pack, plan, rollback, unpack, verify};
use fjell_schema::domain;
use serde_json::json;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let d = domain(&serde_json::from_str(include_str!(
        "../fixtures/ledger.json"
    ))?)?;
    let doc = pack(
        &d,
        &serde_json::from_str(include_str!("../fixtures/ledger-items.json"))?,
    )?;
    let mut store = MemoryStore::new("demo/ledger", &[]);
    let p = plan(&d, &json!(unpack(&d, &doc)?), &store.read()?)?;
    let mut r = advance(&p, &mut store, None, 2)?;
    while r["complete"] != true {
        r = advance(&p, &mut store, Some(&r), 2)?;
    }
    println!(
        "{}",
        json!({"created":r["count"],"verification":verify(&p,&store.read()?)?})
    );
    rollback(&p, &mut store, &r)?;
    Ok(())
}
