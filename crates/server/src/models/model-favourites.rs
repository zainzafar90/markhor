use markhor_contract::harness::Harness;
use markhor_contract::model_favourites::{ModelFavourite, SetModelFavourite};
use rusqlite::{Connection, params};

use crate::conversation::settings::valid_model_name;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::store::handle::Store;

const ALL: [Harness; 5] = [
    Harness::Claude,
    Harness::Codex,
    Harness::Opencode,
    Harness::Pi,
    Harness::Fake,
];

fn harness_named(text: &str) -> Result<Harness, OpError> {
    ALL.into_iter()
        .find(|harness| harness.as_str() == text)
        .ok_or_else(|| OpError::Persistence(format!("stored harness {text} is unknown")))
}

pub fn list_favourites(conn: &Connection) -> Result<Vec<ModelFavourite>, OpError> {
    let mut statement =
        conn.prepare("SELECT harness, model FROM model_favourites ORDER BY rowid")?;
    let rows = statement.query_map([], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
    })?;

    rows.map(|row| {
        let (harness, model) = row?;

        Ok(ModelFavourite {
            harness: harness_named(&harness)?,
            model,
        })
    })
    .collect()
}

/* starring twice keeps the first position */
pub async fn set_favourite(
    store: &Store,
    body: SetModelFavourite,
) -> Result<Vec<ModelFavourite>, OpError> {
    let model = valid_model_name(&body.model)?;
    let harness = body.harness.as_str();

    store
        .write(move |tx| {
            if body.favourite {
                tx.execute(
                    "INSERT OR IGNORE INTO model_favourites (harness, model, added_at)
                     VALUES (?1, ?2, ?3)",
                    params![harness, model, now(tx)?],
                )?;
            } else {
                tx.execute(
                    "DELETE FROM model_favourites WHERE harness = ?1 AND model = ?2",
                    params![harness, model],
                )?;
            }

            list_favourites(tx)
        })
        .await
}
