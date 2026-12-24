use fjell_bridge::{Error, MemoryStore, Store, advance, pack, plan, rollback, unpack, verify};
use fjell_schema::{domain, snapshot};
use serde_json::{Value as V, json};
fn read(n: &str) -> V {
    serde_json::from_str(&std::fs::read_to_string(format!("fixtures/{n}.json")).unwrap()).unwrap()
}
#[test]
fn document_and_wrong_parent() {
    for name in ["ledger", "cup"] {
        let d = domain(&read(name)).unwrap();
        let mut rows = read(&format!("{name}-items"));
        rows.as_array_mut().unwrap().reverse();
        let mut doc = pack(&d, &rows).unwrap();
        let recovered = unpack(&d, &doc).unwrap();
        let p = plan(&d, &rows, &MemoryStore::new("a", &[]).read().unwrap()).unwrap();
        assert_eq!(
            verify(&p, &MemoryStore::new("a", &recovered).read().unwrap()).unwrap()["ok"],
            true
        );
        let roots = doc["roots"].as_array_mut().unwrap();
        let child = roots
            .iter_mut()
            .find_map(|x| x["children"].as_array_mut()?.pop())
            .unwrap();
        roots.push(child);
        assert_eq!(unpack(&d, &doc), Err(Error::Document));
    }
}
fn journey(mut store: impl Store) {
    let d = domain(&read("ledger")).unwrap();
    let rows = read("ledger-items");
    let mut seed = vec![rows[0].clone(), rows[4].clone()];
    seed[1]["key"]["pk"] = json!("other");
    let start = store.read().unwrap();
    store
        .commit("a", start["revision"].as_str().unwrap(), &seed)
        .unwrap()
        .unwrap();
    let p = plan(&d, &rows, &store.read().unwrap()).unwrap();
    assert_eq!(p["create"].as_array().unwrap().len(), 4);
    assert_eq!(verify(&p, &store.read().unwrap()).unwrap()["missing"], 4);
    let mut receipt = None;
    for i in 1..=4 {
        let r = advance(&p, &mut store, receipt.as_ref(), 1).unwrap();
        assert_eq!(r["count"], i);
        assert_eq!(r["complete"], i == 4);
        snapshot(&d, &store.read().unwrap()["items"]).unwrap();
        receipt = Some(serde_json::from_str(&r.to_string()).unwrap());
    }
    let r = receipt.unwrap();
    assert_eq!(verify(&p, &store.read().unwrap()).unwrap()["ok"], true);
    assert_eq!(advance(&p, &mut store, Some(&r), 1).unwrap(), r);
    assert_eq!(advance(&p, &mut store, None, 1), Err(Error::Stale));
    assert_eq!(rollback(&p, &mut store, &r).unwrap()["items"], json!(seed));
    assert_eq!(rollback(&p, &mut store, &r), Err(Error::Stale));
}
#[test]
fn memory() {
    journey(MemoryStore::new("a", &[]));
}
#[cfg(feature = "sqlite")]
#[test]
fn sqlite() {
    use fjell_bridge::SQLiteStore;
    journey(SQLiteStore::open(":memory:", "a").unwrap());
    let name = std::env::temp_dir().join(format!(
        "fjell-catalog-{}-{}.db",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    {
        let d = domain(&read("ledger")).unwrap();
        let mut a = SQLiteStore::open(&name, "a").unwrap();
        let p = plan(&d, &read("ledger-items"), &a.read().unwrap()).unwrap();
        let r = advance(&p, &mut a, None, 2).unwrap();
        drop(a);
        let mut b = SQLiteStore::open(&name, "a").unwrap();
        let other = SQLiteStore::open(&name, "b").unwrap();
        assert_eq!(other.read().unwrap()["items"], json!([]));
        assert!(
            b.commit("a", p["base"]["revision"].as_str().unwrap(), &[])
                .unwrap()
                .is_none()
        );
        assert_eq!(advance(&p, &mut b, Some(&r), 10).unwrap()["complete"], true);
        let before = b.read().unwrap();
        let duplicate = vec![before["items"][0].clone(); 2];
        assert_eq!(
            b.commit("a", before["revision"].as_str().unwrap(), &duplicate),
            Err(Error::Storage)
        );
        assert_eq!(before, b.read().unwrap());
    }
    std::fs::remove_file(name).unwrap();
}
#[test]
fn compare_and_swap() {
    let d = domain(&read("ledger")).unwrap();
    let rows = read("ledger-items");
    let mut store = MemoryStore::new("a", &[]);
    let p = plan(&d, &rows, &store.read().unwrap()).unwrap();
    let mut bad = p.clone();
    bad["create"] = json!([]);
    assert_eq!(advance(&bad, &mut store, None, 1), Err(Error::Plan));
    assert_eq!(
        advance(&p, &mut MemoryStore::new("b", &[]), None, 1),
        Err(Error::Stale)
    );
    assert_eq!(advance(&p, &mut store, None, 0), Err(Error::Progress));
    let r = advance(&p, &mut store, None, 1).unwrap();
    let mut bad = r.clone();
    bad["scope"] = json!("b");
    assert_eq!(advance(&p, &mut store, Some(&bad), 1), Err(Error::Progress));
    store
        .commit("a", r["revision"].as_str().unwrap(), &[])
        .unwrap()
        .unwrap();
    assert_eq!(rollback(&p, &mut store, &r), Err(Error::Stale));
    let mut existing = rows[0].clone();
    existing["label"] = json!("changed");
    let mut conflict = MemoryStore::new("a", &[existing]);
    let p = plan(&d, &rows, &conflict.read().unwrap()).unwrap();
    assert_eq!(verify(&p, &conflict.read().unwrap()).unwrap()["changed"], 1);
    assert_eq!(advance(&p, &mut conflict, None, 1), Err(Error::Conflict));
}
#[test]
fn cycles() {
    let mut def = read("ledger");
    def["items"]["account"]["refs"] = json!({"other":"account"});
    let d = domain(&def).unwrap();
    let mut pair = vec![];
    for (x, y) in [("a", "b"), ("b", "a")] {
        let mut r = read("ledger-items")[0].clone();
        r["key"]["pk"] = json!(x);
        r["refs"] = json!({"other":{"key":{"kt":"account","pk":y}}});
        pair.push(r);
    }
    let mut s = MemoryStore::new("a", &[]);
    let p = plan(&d, &json!(pair), &s.read().unwrap()).unwrap();
    assert_eq!(advance(&p, &mut s, None, 1), Err(Error::Atomic));
    assert_eq!(s.read().unwrap()["items"], json!([]));
    assert_eq!(advance(&p, &mut s, None, 2).unwrap()["complete"], true);
}

#[test]
fn resume_old_integral_plan() {
    let d = domain(&read("ledger")).unwrap();
    let mut store = MemoryStore::new("a", &[]);
    let mut p = plan(&d, &read("ledger-items"), &store.read().unwrap()).unwrap();
    assert!(matches!(
        rollback(&p, &mut store, &V::Null),
        Err(Error::Progress)
    ));
    let mut prior = advance(&p, &mut store, None, 1).unwrap();
    p["source"][2]["key"]["pk"] = json!(-0.0);
    p["source"][2]["amountMinor"] = json!(-1250.0);
    p["atomicFrom"] = json!(p["atomicFrom"].as_f64().unwrap());
    prior["count"] = json!(true);
    assert!(matches!(
        advance(&p, &mut store, Some(&prior), 10),
        Err(Error::Progress)
    ));
    prior["count"] = json!(1.0);
    let end = advance(&p, &mut store, Some(&prior), 10).unwrap();
    let h = store.read().unwrap();
    assert_eq!(verify(&p, &h).unwrap()["ok"], true);
    let entry = h["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["key"]["kt"] == "entry" && r["key"]["pk"].as_f64() == Some(0.))
        .unwrap();
    assert_eq!(entry["amountMinor"], json!(-1250));
    assert_eq!(rollback(&p, &mut store, &end).unwrap()["items"], json!([]));
}
