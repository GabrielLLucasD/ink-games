use std::fs;
use std::path::Path;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use party_types::PlatformPhase;
use rusqlite::{params, Connection, OptionalExtension};
use serde_json::Value;

use crate::error::CoreError;
use crate::model::{Player, Room};

pub struct SqliteStore {
    conn: Mutex<Connection>,
}

impl SqliteStore {
    pub fn open(path: &Path) -> Result<Self, CoreError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        migrate(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn insert_room(&self, room: &Room) -> Result<(), CoreError> {
        let conn = self.conn.lock().expect("store mutex");
        conn.execute(
            "INSERT INTO rooms (id, code, game_id, phase, match_state, settings, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                room.id,
                room.code,
                room.game_id,
                room.phase.as_str(),
                room.match_state.to_string(),
                room.settings.to_string(),
                now_secs()
            ],
        )?;
        Ok(())
    }

    pub fn insert_player(&self, player: &Player) -> Result<(), CoreError> {
        let conn = self.conn.lock().expect("store mutex");
        conn.execute(
            "INSERT INTO players (id, room_id, token, nickname, is_host, connected, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                player.id,
                player.room_id,
                player.token,
                player.nickname,
                player.is_host as i32,
                player.connected as i32,
                now_secs()
            ],
        )?;
        Ok(())
    }

    pub fn room_by_code(&self, code: &str) -> Result<Room, CoreError> {
        let conn = self.conn.lock().expect("store mutex");
        conn.query_row(
            "SELECT id, code, game_id, phase, match_state, settings FROM rooms WHERE code = ?1",
            [code],
            row_to_room,
        )
        .optional()?
        .ok_or(CoreError::RoomNotFound)
    }

    pub fn room_by_id(&self, id: &str) -> Result<Room, CoreError> {
        let conn = self.conn.lock().expect("store mutex");
        conn.query_row(
            "SELECT id, code, game_id, phase, match_state, settings FROM rooms WHERE id = ?1",
            [id],
            row_to_room,
        )
        .optional()?
        .ok_or(CoreError::RoomNotFound)
    }

    pub fn player_by_token(&self, token: &str) -> Result<Player, CoreError> {
        let conn = self.conn.lock().expect("store mutex");
        conn.query_row(
            "SELECT id, room_id, token, nickname, is_host, connected FROM players WHERE token = ?1",
            [token],
            row_to_player,
        )
        .optional()?
        .ok_or(CoreError::InvalidSession)
    }

    pub fn players_in_room(&self, room_id: &str) -> Result<Vec<Player>, CoreError> {
        let conn = self.conn.lock().expect("store mutex");
        let mut stmt = conn.prepare(
            "SELECT id, room_id, token, nickname, is_host, connected
             FROM players WHERE room_id = ?1 ORDER BY created_at ASC",
        )?;
        let rows = stmt.query_map([room_id], row_to_player)?;
        rows.collect::<Result<Vec<_>, _>>()
            .map_err(CoreError::from)
    }

    pub fn set_nickname(&self, player_id: &str, nickname: &str) -> Result<(), CoreError> {
        let conn = self.conn.lock().expect("store mutex");
        conn.execute(
            "UPDATE players SET nickname = ?1 WHERE id = ?2",
            params![nickname, player_id],
        )?;
        Ok(())
    }

    pub fn set_connected(&self, token: &str, connected: bool) -> Result<(), CoreError> {
        let conn = self.conn.lock().expect("store mutex");
        let n = conn.execute(
            "UPDATE players SET connected = ?1 WHERE token = ?2",
            params![connected as i32, token],
        )?;
        if n == 0 {
            return Err(CoreError::InvalidSession);
        }
        Ok(())
    }

    pub fn update_room(&self, room: &Room) -> Result<(), CoreError> {
        let conn = self.conn.lock().expect("store mutex");
        conn.execute(
            "UPDATE rooms SET phase = ?1, match_state = ?2, settings = ?3 WHERE id = ?4",
            params![
                room.phase.as_str(),
                room.match_state.to_string(),
                room.settings.to_string(),
                room.id
            ],
        )?;
        Ok(())
    }

    pub fn clear_actions(&self, room_id: &str) -> Result<(), CoreError> {
        let conn = self.conn.lock().expect("store mutex");
        conn.execute(
            "DELETE FROM consumed_actions WHERE room_id = ?1",
            [room_id],
        )?;
        Ok(())
    }

    pub fn consume_action(
        &self,
        room_id: &str,
        player_id: &str,
        action_key: &str,
    ) -> Result<(), CoreError> {
        let conn = self.conn.lock().expect("store mutex");
        let result = conn.execute(
            "INSERT INTO consumed_actions (room_id, player_id, action_key) VALUES (?1, ?2, ?3)",
            params![room_id, player_id, action_key],
        );
        match result {
            Ok(_) => Ok(()),
            Err(rusqlite::Error::SqliteFailure(info, _))
                if info.code == rusqlite::ErrorCode::ConstraintViolation =>
            {
                Err(CoreError::DuplicateAction)
            }
            Err(err) => Err(err.into()),
        }
    }

    pub fn code_exists(&self, code: &str) -> Result<bool, CoreError> {
        let conn = self.conn.lock().expect("store mutex");
        let count: i64 = conn.query_row(
            "SELECT COUNT(*) FROM rooms WHERE code = ?1",
            [code],
            |row| row.get(0),
        )?;
        Ok(count > 0)
    }
}

fn migrate(conn: &Connection) -> Result<(), CoreError> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS rooms (
            id TEXT PRIMARY KEY,
            code TEXT NOT NULL UNIQUE,
            game_id TEXT NOT NULL,
            phase TEXT NOT NULL,
            match_state TEXT NOT NULL DEFAULT 'null',
            settings TEXT NOT NULL DEFAULT '{}',
            created_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS players (
            id TEXT PRIMARY KEY,
            room_id TEXT NOT NULL,
            token TEXT NOT NULL UNIQUE,
            nickname TEXT,
            is_host INTEGER NOT NULL,
            connected INTEGER NOT NULL,
            created_at INTEGER NOT NULL,
            FOREIGN KEY(room_id) REFERENCES rooms(id)
        );
        CREATE TABLE IF NOT EXISTS consumed_actions (
            room_id TEXT NOT NULL,
            player_id TEXT NOT NULL,
            action_key TEXT NOT NULL,
            PRIMARY KEY (room_id, player_id, action_key)
        );
        ",
    )?;
    ensure_column(conn, "rooms", "settings", "TEXT NOT NULL DEFAULT '{}'")?;
    Ok(())
}

fn ensure_column(
    conn: &Connection,
    table: &str,
    column: &str,
    decl: &str,
) -> Result<(), CoreError> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let names: Vec<String> = stmt
        .query_map([], |row| row.get::<_, String>(1))?
        .collect::<Result<Vec<_>, _>>()?;
    if !names.iter().any(|n| n == column) {
        conn.execute(
            &format!("ALTER TABLE {table} ADD COLUMN {column} {decl}"),
            [],
        )?;
    }
    Ok(())
}

fn row_to_room(row: &rusqlite::Row<'_>) -> rusqlite::Result<Room> {
    let phase_raw: String = row.get(3)?;
    let state_raw: String = row.get(4)?;
    let phase = PlatformPhase::parse(&phase_raw).ok_or_else(|| {
        rusqlite::Error::FromSqlConversionFailure(
            3,
            rusqlite::types::Type::Text,
            Box::new(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "fase inválida",
            )),
        )
    })?;
    let match_state: Value = serde_json::from_str(&state_raw).unwrap_or(Value::Null);
    let settings_raw: String = row.get(5).unwrap_or_else(|_| "{}".into());
    let settings: Value = serde_json::from_str(&settings_raw).unwrap_or(serde_json::json!({}));
    Ok(Room {
        id: row.get(0)?,
        code: row.get(1)?,
        game_id: row.get(2)?,
        phase,
        match_state,
        settings,
    })
}

fn row_to_player(row: &rusqlite::Row<'_>) -> rusqlite::Result<Player> {
    let is_host: i32 = row.get(4)?;
    let connected: i32 = row.get(5)?;
    Ok(Player {
        id: row.get(0)?,
        room_id: row.get(1)?,
        token: row.get(2)?,
        nickname: row.get(3)?,
        is_host: is_host != 0,
        connected: connected != 0,
    })
}

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}
