use super::{Error, Result, Store, V, identity, json};
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use std::path::Path;
impl From<rusqlite::Error> for Error {
    fn from(_: rusqlite::Error) -> Self {
        Error::Storage
    }
}
/// Scoped staging catalog interoperable with the Python and Node.js drivers.
pub struct SQLiteStore {
    db: Connection,
    scope: String,
}
impl SQLiteStore {
    pub fn open(filename: impl AsRef<Path>, scope: &str) -> Result<Self> {
        let db = Connection::open(filename)?;
        db.execute_batch("PRAGMA busy_timeout=5000;
 CREATE TABLE IF NOT EXISTS fjell_bridge_head(scope TEXT PRIMARY KEY, revision TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS fjell_bridge_row(scope TEXT NOT NULL,token TEXT NOT NULL,pos INTEGER NOT NULL,body TEXT NOT NULL,PRIMARY KEY(scope,token),UNIQUE(scope,pos));")?;
        db.execute("INSERT INTO fjell_bridge_head VALUES(?,lower(hex(randomblob(16)))) ON CONFLICT(scope) DO NOTHING",[scope])?;
        Ok(Self {
            db,
            scope: scope.into(),
        })
    }
}
impl Store for SQLiteStore {
    fn read(&self) -> Result<V> {
        let mut stmt=self.db.prepare("SELECT h.revision,r.token,r.body FROM fjell_bridge_head h LEFT JOIN fjell_bridge_row r USING(scope) WHERE h.scope=? ORDER BY r.pos")?;
        let mut rows = stmt.query([&self.scope])?;
        let mut items = vec![];
        let mut revision: Option<String> = None;
        while let Some(r) = rows.next()? {
            revision = Some(r.get(0)?);
            if let Some(body) = r.get::<_, Option<String>>(2)? {
                let row: V = serde_json::from_str(&body).map_err(|_| Error::Head)?;
                if r.get::<_, String>(1)? != identity(&row["key"])? {
                    return Err(Error::Head);
                }
                items.push(row);
            }
        }
        Ok(json!({"scope":self.scope,"revision":revision.ok_or(Error::Head)?,"items":items}))
    }
    fn commit(&mut self, scope: &str, revision: &str, items: &[V]) -> Result<Option<String>> {
        if self.scope != scope {
            return Ok(None);
        }
        let tx = self
            .db
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
        let fresh:Option<String>=tx.query_row("UPDATE fjell_bridge_head SET revision=lower(hex(randomblob(16))) WHERE scope=? AND revision=? RETURNING revision",[scope,revision],|r|r.get(0)).optional()?;
        if fresh.is_none() {
            return Ok(None);
        }
        tx.execute("DELETE FROM fjell_bridge_row WHERE scope=?", [scope])?;
        {
            let mut stmt = tx.prepare("INSERT INTO fjell_bridge_row VALUES(?,?,?,?)")?;
            for (i, row) in items.iter().enumerate() {
                stmt.execute(params![
                    scope,
                    identity(&row["key"])?,
                    i64::try_from(i).map_err(|_| Error::Storage)?,
                    row.to_string()
                ])?;
            }
        }
        tx.commit()?;
        Ok(fresh)
    }
}
