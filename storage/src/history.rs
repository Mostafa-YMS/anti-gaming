//! Time in each app and site, for each day. Only for this system.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    time::Duration,
};

use anti_gaming_rules::AppId;
use jiff::civil::Date;
use rusqlite::{Connection, ErrorCode, params, types::Type};

use crate::{Error, file, totals::a_year_before};

const FILE: &str = "history.db";
const DAMAGED: &str = "history.damaged.db";

/// The steps that make the tables. SQLite keeps the number of steps already
/// done in the file. To change a table, add a step and never edit an old one.
const STEPS: &[&str] = &["
    CREATE TABLE app (
        id   INTEGER PRIMARY KEY,
        key  TEXT NOT NULL UNIQUE,
        name TEXT NOT NULL
    ) STRICT;

    CREATE TABLE use (
        day          TEXT NOT NULL,
        app          INTEGER NOT NULL REFERENCES app (id),
        mark         TEXT NOT NULL CHECK (mark IN ('game', 'unsure', 'other')),
        milliseconds INTEGER NOT NULL,
        PRIMARY KEY (day, app, mark)
    ) STRICT, WITHOUT ROWID;
"];

/// The end of an INSERT that adds to a row if it is already there.
const ADD_UP: &str = "ON CONFLICT (day, app, mark)
    DO UPDATE SET milliseconds = milliseconds + excluded.milliseconds";

/// What an app or site was at the time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    Game,
    Unsure,
    Other,
}

impl Mark {
    fn text(self) -> &'static str {
        match self {
            Self::Game => "game",
            Self::Unsure => "unsure",
            Self::Other => "other",
        }
    }

    fn from_text(text: &str) -> Option<Self> {
        [Self::Game, Self::Unsure, Self::Other]
            .into_iter()
            .find(|mark| mark.text() == text)
    }
}

/// Time in one app or site on one day.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Use {
    pub app: AppId,
    /// The name to show. For a site, its domain.
    pub name: String,
    pub mark: Mark,
    pub time: Duration,
}

impl Use {
    /// A site in a private window. Which site it was is not saved.
    pub fn private_window(mark: Mark, time: Duration) -> Self {
        Self {
            app: AppId("private-window".to_owned()),
            name: "Private window".to_owned(),
            mark,
            time,
        }
    }
}

pub struct History {
    database: Connection,
    started_over: bool,
}

impl History {
    /// Opens the history. A damaged one is set aside and a new one starts.
    pub fn open(own_folder: &Path) -> Result<Self, Error> {
        let path = own_folder.join(FILE);
        match connect(&path) {
            Ok(database) => Ok(Self {
                database,
                started_over: false,
            }),
            Err(Error::Database(error)) if is_damage(&error) => {
                set_aside(&path, &own_folder.join(DAMAGED))?;
                Ok(Self {
                    database: connect(&path)?,
                    started_over: true,
                })
            }
            Err(error) => Err(error),
        }
    }

    /// Whether the old history was damaged, so that a new one had to start.
    pub fn started_over(&self) -> bool {
        self.started_over
    }

    /// Adds time to the totals of a day.
    pub fn add(&mut self, day: Date, uses: &[Use]) -> Result<(), Error> {
        let change = self.database.transaction()?;
        for item in uses {
            change.execute(
                "INSERT INTO app (key, name) VALUES (?1, ?2)
                 ON CONFLICT (key) DO UPDATE SET name = excluded.name",
                params![item.app.0, item.name],
            )?;
            change.execute(
                &format!(
                    "INSERT INTO use (day, app, mark, milliseconds)
                     SELECT ?1, id, ?2, ?3 FROM app WHERE key = ?4
                     {ADD_UP}"
                ),
                params![
                    day.to_string(),
                    item.mark.text(),
                    i64::try_from(item.time.as_millis()).unwrap_or(i64::MAX),
                    item.app.0
                ],
            )?;
        }
        change.commit()?;
        Ok(())
    }

    /// An online check settled what an unsure app is. Its older days change too.
    pub fn settle(&mut self, app: &AppId, mark: Mark) -> Result<(), Error> {
        if mark == Mark::Unsure {
            return Ok(());
        }
        let change = self.database.transaction()?;
        change.execute(
            &format!(
                "INSERT INTO use (day, app, mark, milliseconds)
                 SELECT day, app, ?1, milliseconds FROM use
                 WHERE mark = 'unsure' AND app = (SELECT id FROM app WHERE key = ?2)
                 {ADD_UP}"
            ),
            [mark.text(), &app.0],
        )?;
        change.execute(
            "DELETE FROM use
             WHERE mark = 'unsure' AND app = (SELECT id FROM app WHERE key = ?1)",
            [&app.0],
        )?;
        change.commit()?;
        Ok(())
    }

    /// Follows the days of the time rules. Time on a date that turned out to be
    /// ahead moves to today, and days older than a year are deleted.
    ///
    /// `confirmed` is the newest day an online check has confirmed. Nothing is
    /// deleted without one, because a wrong date could delete everything.
    pub fn tidy(&mut self, today: Date, confirmed: Option<Date>) -> Result<(), Error> {
        let change = self.database.transaction()?;
        let today = today.to_string();
        change.execute(
            &format!(
                "INSERT INTO use (day, app, mark, milliseconds)
                 SELECT ?1, app, mark, SUM(milliseconds) FROM use
                 WHERE day > ?1 GROUP BY app, mark
                 {ADD_UP}"
            ),
            [&today],
        )?;
        change.execute("DELETE FROM use WHERE day > ?1", [&today])?;
        if let Some(day) = confirmed {
            change.execute(
                "DELETE FROM use WHERE day < ?1",
                [a_year_before(day).to_string()],
            )?;
            change.execute("DELETE FROM app WHERE id NOT IN (SELECT app FROM use)", [])?;
        }
        change.commit()?;
        Ok(())
    }

    /// Everything used from one day to another, both included. The days are in
    /// order, with the most used first in each.
    pub fn between(&self, first: Date, last: Date) -> Result<Vec<(Date, Use)>, Error> {
        let mut query = self.database.prepare(
            "SELECT day, key, name, mark, milliseconds
             FROM use JOIN app ON app.id = use.app
             WHERE day BETWEEN ?1 AND ?2
             ORDER BY day, milliseconds DESC, name",
        )?;
        let rows = query.query_map([first.to_string(), last.to_string()], |row| {
            let day: String = row.get(0)?;
            let mark: String = row.get(3)?;
            let milliseconds: i64 = row.get(4)?;
            let wrong =
                |column| rusqlite::Error::InvalidColumnType(column, "use".to_owned(), Type::Text);
            Ok((
                day.parse().map_err(|_| wrong(0))?,
                Use {
                    app: AppId(row.get(1)?),
                    name: row.get(2)?,
                    mark: Mark::from_text(&mark).ok_or_else(|| wrong(3))?,
                    time: Duration::from_millis(milliseconds.unsigned_abs()),
                },
            ))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }
}

fn connect(path: &Path) -> Result<Connection, Error> {
    let mut database = Connection::open(path)?;
    let health: String = database.query_row("PRAGMA quick_check(1)", [], |row| row.get(0))?;
    if health != "ok" {
        return Err(rusqlite::Error::SqliteFailure(
            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CORRUPT),
            Some(health),
        )
        .into());
    }

    let done: i64 = database.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    let mut newest = 0;
    for (number, step) in (1i64..).zip(STEPS) {
        newest = number;
        if number > done {
            // Both the tables and the number change, or neither does.
            let change = database.transaction()?;
            change.execute_batch(step)?;
            change.pragma_update(None, "user_version", number)?;
            change.commit()?;
        }
    }
    if done > newest {
        return Err(Error::NeedsUpdate);
    }
    Ok(database)
}

fn is_damage(error: &rusqlite::Error) -> bool {
    matches!(
        error.sqlite_error_code(),
        Some(ErrorCode::DatabaseCorrupt | ErrorCode::NotADatabase)
    )
}

/// Moves the damaged file away, and the journal that SQLite may keep next to
/// it. The new database must not use the old journal.
fn set_aside(path: &Path, damaged: &Path) -> Result<(), Error> {
    let journal = |path: &Path| {
        let mut name = OsString::from(path);
        name.push("-journal");
        PathBuf::from(name)
    };
    file::remove(&journal(damaged))?;
    if journal(path).exists() {
        file::rename(&journal(path), &journal(damaged))?;
    }
    file::rename(path, damaged)
}
