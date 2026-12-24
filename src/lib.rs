//! Conditional transfers of bounded, closed Fjell snapshots.
use fjell_schema::{Domain, Invalid, domain, identity, item, parent, snapshot};
use serde_json::{Value as V, json};
use std::collections::{HashMap, HashSet};
#[cfg(feature = "sqlite")]
mod sqlite;
#[cfg(feature = "sqlite")]
pub use sqlite::SQLiteStore;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    Head,
    Plan,
    Progress,
    Conflict,
    Stale,
    Readback,
    Document,
    Atomic,
    Storage,
    Schema(Invalid),
}
impl From<Invalid> for Error {
    fn from(e: Invalid) -> Self {
        Self::Schema(e)
    }
}
impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Schema(e) => f.write_str(e.code),
            _ => f.write_str(&format!("{self:?}").to_uppercase()),
        }
    }
}
impl std::error::Error for Error {}
pub type Result<T> = std::result::Result<T, Error>;
/// Replace one entire namespace only on an exact revision match.
/// Fresh revisions must never be reused. Return None on a stale precondition.
pub trait Store {
    fn read(&self) -> Result<V>;
    fn commit(&mut self, scope: &str, revision: &str, items: &[V]) -> Result<Option<String>>;
}
pub struct MemoryStore {
    head: V,
    seq: u64,
}
impl MemoryStore {
    pub fn new(scope: &str, items: &[V]) -> Self {
        Self {
            head: json!({"scope":scope,"revision":"m0","items":items}),
            seq: 0,
        }
    }
}
impl Store for MemoryStore {
    fn read(&self) -> Result<V> {
        Ok(self.head.clone())
    }
    fn commit(&mut self, scope: &str, revision: &str, items: &[V]) -> Result<Option<String>> {
        if self.head["scope"] != scope || self.head["revision"] != revision {
            return Ok(None);
        }
        self.seq = self.seq.checked_add(1).ok_or(Error::Storage)?;
        let fresh = format!("m{}", self.seq);
        self.head = json!({"scope":scope,"revision":fresh,"items":items});
        Ok(Some(fresh))
    }
}
fn check(ok: bool, err: Error) -> Result<()> {
    if ok { Ok(()) } else { Err(err) }
}
fn token(x: &V) -> bool {
    x.as_str()
        .is_some_and(|s| !s.is_empty() && s.chars().count() <= 128 && !s.contains('\0'))
}
fn list(x: &V) -> Result<&[V]> {
    x.as_array().map(Vec::as_slice).ok_or(Error::Plan)
}
fn text(x: &V) -> Result<&str> {
    x.as_str().ok_or(Error::Plan)
}
fn number(x: &V) -> Result<usize> {
    let n = x.as_f64().ok_or(Error::Progress)?;
    check(
        n.fract() == 0. && (0.0..=9_007_199_254_740_991.0).contains(&n),
        Error::Progress,
    )?;
    usize::try_from(n as u64).map_err(|_| Error::Progress)
}
fn same(x: &V, y: &V) -> bool {
    match (x, y) {
        (V::Number(a), V::Number(b)) => a.as_f64() == b.as_f64(),
        (V::Array(a), V::Array(b)) => {
            a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b))
        }
        (V::Object(a), V::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(k, v)| b.get(k).is_some_and(|w| same(v, w)))
        }
        _ => x == y,
    }
}
fn head(d: &Domain, h: &V) -> Result<V> {
    check(
        h.as_object().is_some_and(|o| o.len() == 3) && token(&h["scope"]) && token(&h["revision"]),
        Error::Head,
    )?;
    Ok(json!({"scope":h["scope"],"revision":h["revision"],"items":snapshot(d,&h["items"])?}))
}
fn index(rows: &[V]) -> Result<HashMap<String, &V>> {
    rows.iter().map(|r| Ok((identity(&r["key"])?, r))).collect()
}
fn equal(a: &[V], b: &[V]) -> Result<bool> {
    let ix = index(b)?;
    if a.len() != ix.len() {
        return Ok(false);
    }
    for row in a {
        if ix
            .get(&identity(&row["key"])?)
            .is_none_or(|r| !same(row, r))
        {
            return Ok(false);
        }
    }
    Ok(true)
}
/// Determine inserts and conflicts without performing a write.
pub fn plan(d: &Domain, raw: &V, target: &V) -> Result<V> {
    let target = head(d, target)?;
    let rows = snapshot(d, raw)?;
    let existing = index(list(&target["items"])?)?;
    let (mut keep, mut conflicts, mut create) = (vec![], vec![], vec![]);
    let mut pending = HashMap::new();
    let mut order = vec![];
    let mut children: HashMap<String, Vec<String>> = HashMap::new();
    for row in &rows {
        let id = identity(&row["key"])?;
        if let Some(prev) = existing.get(&id) {
            if same(prev, row) {
                keep.push(id)
            } else {
                conflicts.push(id)
            }
            continue;
        }
        let mut deps = HashSet::new();
        if let Some(p) = parent(&row["key"])? {
            deps.insert(identity(&p)?);
        }
        if let Some(refs) = row["refs"].as_object() {
            for r in refs.values() {
                deps.insert(identity(&r["key"])?);
            }
        }
        deps.retain(|k| !existing.contains_key(k));
        if deps.is_empty() {
            create.push(id);
            continue;
        }
        order.push(id.clone());
        pending.insert(id.clone(), deps.len());
        for k in deps {
            children.entry(k).or_default().push(id.clone());
        }
    }
    let mut cursor = 0;
    while cursor < create.len() {
        if let Some(dependents) = children.get(&create[cursor]) {
            for child in dependents {
                let n = pending.get_mut(child).ok_or(Error::Plan)?;
                *n -= 1;
                if *n == 0 {
                    create.push(child.clone());
                    pending.remove(child);
                }
            }
        }
        cursor += 1;
    }
    let atomic_from = create.len();
    create.extend(order.into_iter().filter(|k| pending.contains_key(k)));
    Ok(
        json!({"format":"fjell.transfer/1","domain":d.as_value(),"base":target,"source":rows,"create":create,"keep":keep,"conflicts":conflicts,"atomicFrom":atomic_from}),
    )
}
fn validated(p: &V) -> Result<(Domain, V)> {
    check(p["format"] == "fjell.transfer/1", Error::Plan)?;
    let d = domain(&p["domain"])?;
    // Resume legacy plans that used integral JSON decimals. Always use the
    // regenerated, validated plan for writes and receipt comparisons.
    let checked = plan(&d, &p["source"], &p["base"])?;
    check(same(&checked, p), Error::Plan)?;
    Ok((d, checked))
}
fn expected(p: &V, n: usize) -> Result<Vec<V>> {
    let source = index(list(&p["source"])?)?;
    let mut rows = list(&p["base"]["items"])?.to_vec();
    for k in list(&p["create"])?.iter().take(n) {
        let row = source.get(text(k)?).ok_or(Error::Plan)?;
        rows.push((*row).clone());
    }
    Ok(rows)
}
fn progress(p: &V, rev: &str, n: usize) -> Result<V> {
    Ok(
        json!({"format":"fjell.progress/1","scope":p["base"]["scope"],"baseRevision":p["base"]["revision"],"revision":rev,"count":n,"complete":n==list(&p["create"])?.len()}),
    )
}
fn resume(d: &Domain, p: &V, store: &impl Store, prior: Option<&V>) -> Result<V> {
    check(list(&p["conflicts"])?.is_empty(), Error::Conflict)?;
    let base = &p["base"];
    let init = progress(p, text(&base["revision"])?, 0)?;
    let s = prior.unwrap_or(&init);
    let n = number(&s["count"])?;
    let receipt = progress(p, s["revision"].as_str().ok_or(Error::Progress)?, n)?;
    check(
        token(&s["revision"])
            && (n <= number(&p["atomicFrom"])? || n == list(&p["create"])?.len())
            && same(s, &receipt)
            && ((n == 0) == (s["revision"] == base["revision"])),
        Error::Progress,
    )?;
    let h = head(d, &store.read()?)?;
    check(
        h["scope"] == base["scope"]
            && h["revision"] == s["revision"]
            && equal(list(&h["items"])?, &expected(p, n)?)?,
        Error::Stale,
    )?;
    Ok(receipt)
}
fn commit(d: &Domain, p: &V, store: &mut impl Store, rev: &str, items: &[V]) -> Result<V> {
    let scope = text(&p["base"]["scope"])?;
    snapshot(d, &json!(items))?;
    let next = store.commit(scope, rev, items)?.ok_or(Error::Stale)?;
    check(
        token(&json!(next)) && next != rev && p["base"]["revision"] != next,
        Error::Readback,
    )?;
    let h = head(d, &store.read()?)?;
    check(
        h["scope"] == scope && h["revision"] == next && equal(list(&h["items"])?, items)?,
        Error::Readback,
    )?;
    Ok(h)
}
/// Commit and read back one batch. Preserve its progress alongside the plan.
pub fn advance(p: &V, store: &mut impl Store, prior: Option<&V>, limit: usize) -> Result<V> {
    let (d, ref p) = validated(p)?;
    check(
        limit > 0 && (limit as u128) <= 9_007_199_254_740_991,
        Error::Progress,
    )?;
    let s = resume(&d, p, store, prior)?;
    if s["complete"] == true {
        return Ok(s);
    }
    let count = number(&s["count"])?;
    let atomic = number(&p["atomicFrom"])?;
    let total = list(&p["create"])?.len();
    let mut n = count.saturating_add(limit).min(total);
    if n > atomic && n < total {
        n = atomic;
    }
    check(n > count, Error::Atomic)?;
    let h = commit(&d, p, store, text(&s["revision"])?, &expected(p, n)?)?;
    progress(p, text(&h["revision"])?, n)
}
/// Restore exactly the initial snapshot, only at the revision we own.
pub fn rollback(p: &V, store: &mut impl Store, prior: &V) -> Result<V> {
    let (d, ref p) = validated(p)?;
    let s = resume(&d, p, store, Some(prior))?;
    if s["count"] == 0 {
        return Ok(p["base"].clone());
    }
    commit(
        &d,
        p,
        store,
        text(&s["revision"])?,
        list(&p["base"]["items"])?,
    )
}
pub fn verify(p: &V, target: &V) -> Result<V> {
    let (d, ref p) = validated(p)?;
    let target = head(&d, target)?;
    check(target["scope"] == p["base"]["scope"], Error::Stale)?;
    let mut want = index(list(&p["base"]["items"])?)?;
    want.extend(index(list(&p["source"])?)?);
    let actual = index(list(&target["items"])?)?;
    let (mut missing, mut changed) = (0usize, 0usize);
    for (k, row) in &want {
        match actual.get(k) {
            None => missing += 1,
            Some(other) if !same(row, other) => changed += 1,
            _ => {}
        }
    }
    let extra = actual.len() - (want.len() - missing);
    Ok(
        json!({"ok":missing==0&&changed==0&&extra==0&&list(&p["conflicts"])?.is_empty(),"missing":missing,"changed":changed,"extra":extra}),
    )
}
/// Nest by ownership only. References remain complete typed keys.
pub fn pack(d: &Domain, raw: &V) -> Result<V> {
    let rows = snapshot(d, raw)?;
    let mut children: HashMap<Option<String>, Vec<&V>> = HashMap::new();
    for row in &rows {
        let owner = parent(&row["key"])?.as_ref().map(identity).transpose()?;
        children.entry(owner).or_default().push(row);
    }
    fn build(owner: Option<String>, children: &HashMap<Option<String>, Vec<&V>>) -> Result<Vec<V>> {
        let mut out = vec![];
        if let Some(rows) = children.get(&owner) {
            for row in rows {
                out.push(
                    json!({"item":row,"children":build(Some(identity(&row["key"])?),children)?}),
                );
            }
        }
        Ok(out)
    }
    Ok(
        json!({"format":"fjell.documents/1","domain":d.as_value()["name"],"version":d.as_value()["version"],"roots":build(None,&children)?}),
    )
}
pub fn unpack(d: &Domain, raw: &V) -> Result<Vec<V>> {
    check(
        raw.as_object().is_some_and(|o| o.len() == 4)
            && raw["format"] == "fjell.documents/1"
            && raw["domain"] == d.as_value()["name"]
            && same(&raw["version"], &d.as_value()["version"]),
        Error::Document,
    )?;
    fn walk(d: &Domain, nodes: &V, owner: Option<&V>, depth: u8, out: &mut Vec<V>) -> Result<()> {
        let children = nodes.as_array().ok_or(Error::Document)?;
        check(depth <= 5 || children.is_empty(), Error::Document)?;
        for n in children {
            check(
                n.as_object().is_some_and(|o| o.len() == 2)
                    && n.get("item").is_some()
                    && n.get("children").is_some(),
                Error::Document,
            )?;
            let row = item(d, &n["item"])?;
            let p = parent(&row["key"])?;
            check(
                p.as_ref().map(identity).transpose()? == owner.map(identity).transpose()?,
                Error::Document,
            )?;
            out.push(row);
            walk(d, &n["children"], Some(&n["item"]["key"]), depth + 1, out)?;
        }
        Ok(())
    }
    let mut out = vec![];
    walk(d, &raw["roots"], None, 0, &mut out)?;
    Ok(snapshot(d, &V::Array(out))?)
}
