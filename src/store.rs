use std::path::Path;

use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};

use crate::{
    day::Day,
    error::{AppError, Result},
    game::{Game, GameForm, PerformanceForm, Screenshot, Section, Status},
    system::{System, SystemProfile},
};

#[derive(Clone)]
pub struct Store {
    pool: SqlitePool,
}

impl Store {
    pub async fn open(path: &Path) -> anyhow::Result<Self> {
        let options = SqliteConnectOptions::new().filename(path).create_if_missing(true).foreign_keys(true);
        let pool = SqlitePool::connect_with(options).await?;
        sqlx::migrate!().run(&pool).await?;
        Ok(Self { pool })
    }

    pub async fn game(&self, id: i64) -> Result<Game> {
        sqlx::query_as("SELECT * FROM games WHERE id = ?")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(AppError::NotFound)
    }

    pub async fn with_status(&self, status: Status) -> Result<Vec<Game>> {
        let games = sqlx::query_as("SELECT * FROM games WHERE status = ? ORDER BY id DESC")
            .bind(status.as_str())
            .fetch_all(&self.pool)
            .await?;
        Ok(games)
    }

    pub async fn favs(&self) -> Result<Vec<Game>> {
        let games = sqlx::query_as("SELECT * FROM games WHERE fav AND status = ? ORDER BY id DESC")
            .bind(Status::Reviewed.as_str())
            .fetch_all(&self.pool)
            .await?;
        Ok(games)
    }

    pub async fn create(&self, form: &GameForm) -> Result<i64> {
        let id = sqlx::query_scalar("INSERT INTO games (name, status) VALUES (?, ?) RETURNING id")
            .bind(&form.name)
            .bind(form.status.as_str())
            .fetch_one(&self.pool)
            .await?;
        self.update(id, form).await?;
        Ok(id)
    }

    pub async fn update(&self, id: i64, form: &GameForm) -> Result<()> {
        sqlx::query(
            "UPDATE games SET name = ?, status = ?, score = ?, hours = ?, started_on = ?, finished_on = ?, summary = ?
             WHERE id = ?",
        )
        .bind(&form.name)
        .bind(form.status.as_str())
        .bind(form.score)
        .bind(form.hours)
        .bind(form.started_on)
        .bind(form.finished_on())
        .bind(&form.summary)
        .bind(id)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn delete(&self, id: i64) -> Result<()> {
        sqlx::query("DELETE FROM games WHERE id = ?").bind(id).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn start(&self, id: i64, day: Day) -> Result<()> {
        sqlx::query("UPDATE games SET status = ?, started_on = coalesce(started_on, ?) WHERE id = ?")
            .bind(Status::Playing.as_str())
            .bind(day)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn toggle_fav(&self, id: i64) -> Result<()> {
        sqlx::query("UPDATE games SET fav = NOT fav WHERE id = ?").bind(id).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn set_cover(&self, id: i64, file: &str) -> Result<()> {
        sqlx::query("UPDATE games SET cover = ? WHERE id = ?")
            .bind(file)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn set_text(&self, id: i64, section: Section, text: &str) -> Result<()> {
        let query = match section {
            Section::Review => "UPDATE games SET review = ? WHERE id = ?",
            Section::Notes => "UPDATE games SET notes = ? WHERE id = ?",
        };
        sqlx::query(query).bind(text).bind(id).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn set_system(&self, id: i64, system: &System) -> Result<()> {
        sqlx::query("UPDATE games SET system_name = ?, system_specs = ? WHERE id = ?")
            .bind(&system.name)
            .bind(&system.specs)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn system_profiles(&self) -> Result<Vec<SystemProfile>> {
        let profiles =
            sqlx::query_as("SELECT * FROM system_profiles ORDER BY name").fetch_all(&self.pool).await?;
        Ok(profiles)
    }

    pub async fn save_system_profile(&self, system: &System) -> Result<()> {
        sqlx::query(
            "INSERT INTO system_profiles (name, specs) VALUES (?, ?)
             ON CONFLICT (name) DO UPDATE SET specs = excluded.specs",
        )
        .bind(&system.name)
        .bind(&system.specs)
        .execute(&self.pool)
        .await?;
        Ok(())
    }

    pub async fn delete_system_profile(&self, id: i64) -> Result<()> {
        sqlx::query("DELETE FROM system_profiles WHERE id = ?").bind(id).execute(&self.pool).await?;
        Ok(())
    }

    pub async fn set_performance(&self, id: i64, form: &PerformanceForm) -> Result<()> {
        sqlx::query("UPDATE games SET performance = ?, performance_note = ? WHERE id = ?")
            .bind(form.score)
            .bind(&form.note)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn screenshots(&self, game_id: i64) -> Result<Vec<Screenshot>> {
        let screenshots = sqlx::query_as("SELECT * FROM screenshots WHERE game_id = ? ORDER BY id")
            .bind(game_id)
            .fetch_all(&self.pool)
            .await?;
        Ok(screenshots)
    }

    pub async fn add_screenshot(&self, game_id: i64, file: &str) -> Result<()> {
        sqlx::query("INSERT INTO screenshots (game_id, file) VALUES (?, ?)")
            .bind(game_id)
            .bind(file)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn describe_screenshot(&self, id: i64, description: &str) -> Result<()> {
        sqlx::query("UPDATE screenshots SET description = ? WHERE id = ?")
            .bind(description)
            .bind(id)
            .execute(&self.pool)
            .await?;
        Ok(())
    }

    pub async fn remove_screenshot(&self, id: i64) -> Result<Screenshot> {
        sqlx::query_as("DELETE FROM screenshots WHERE id = ? RETURNING *")
            .bind(id)
            .fetch_optional(&self.pool)
            .await?
            .ok_or(AppError::NotFound)
    }
}
