//! Interop probe for a disposable fixture database and trusted local journal.
use fjell_bridge::{SQLiteStore, advance, rollback};
use serde_json::{Value as V, json};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = std::env::args()
        .nth(1)
        .ok_or("Pass a disposable SQLite file")?;
    let mut store = SQLiteStore::open(file, "demo/ledger")?;
    let input: V = serde_json::from_reader(std::io::stdin().lock())?;
    let plan = &input["plan"];
    if input["rollback"] == true {
        let restored = rollback(plan, &mut store, &input["progress"])?;
        println!(
            "{}",
            json!({"restored":restored["items"].as_array().ok_or("items")?.len()})
        );
    } else {
        let progress = advance(plan, &mut store, input.get("progress"), 2)?;
        println!("{}", json!({"plan":plan,"progress":progress}));
    }
    Ok(())
}
