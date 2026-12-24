use fjell_bridge::{SQLiteStore, Store, advance, plan, rollback, verify};
use fjell_schema::domain;
use serde_json::json;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let d = domain(&serde_json::from_str(include_str!(
        "../fixtures/ledger.json"
    ))?)?;
    let path = std::env::args().nth(1);
    let mut store = SQLiteStore::open(path.as_deref().unwrap_or(":memory:"), "demo/ledger")?;
    let p = plan(
        &d,
        &serde_json::from_str(include_str!("../fixtures/ledger-items.json"))?,
        &store.read()?,
    )?;
    let mut r = advance(&p, &mut store, None, 2)?;
    while r["complete"] != true {
        r = advance(&p, &mut store, Some(&r), 2)?;
    }
    println!(
        "{}",
        json!({"created":r["count"],"verification":verify(&p,&store.read()?)?})
    );
    if path.is_none() {
        rollback(&p, &mut store, &r)?;
    }
    Ok(())
}
