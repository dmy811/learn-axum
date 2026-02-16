use axum::{Extension, Json};
use axum::extract::{Path, State};
use axum::http::StatusCode;

use crate::error::AppError;
use crate::AppState;
use crate::layers::auth::USER_CONTEXT;
use crate::models::auth::UserContext;
use crate::models::task::CreateTask;
use crate::models::task::Task;
use crate::models::task::UpdateTask;


pub async fn create_task(
    State(app_state): State<AppState>,
    Json(payload): Json<CreateTask>,
) -> Result<Json<Task>, AppError> {
    let user_ctx = USER_CONTEXT.with(|u| u.clone());
    
    let data_result = sqlx::query_as!(
        Task,
        "INSERT INTO tasks (title, created_by) VALUES ($1, $2) RETURNING id, title, completed, created_by",
        payload.title,
        user_ctx.username
    ).fetch_one(&app_state.db).await?;

    Ok(Json(data_result))
}

pub async fn list_tasks(
    State(app_state): State<AppState>
) -> Result<Json<Vec<Task>>, AppError>{
    let data_result = sqlx::query_as!(
        Task,
        "SELECT id, title, completed, created_by FROM tasks ORDER BY id"
    ).fetch_all(&app_state.db).await?;

    Ok(Json(data_result))
}

pub async fn update_task(
    State(app_state): State<AppState>,
    Path(id): Path<i32>,
    Json(payload): Json<UpdateTask>
) -> Result<StatusCode, AppError> {
    let updated = sqlx::query!(
        "UPDATE tasks SET title = COALESCE($1, title), completed = COALESCE($2, completed) WHERE id = $3",
        payload.title,
        payload.completed,
        id,
    ).execute(&app_state.db).await?;

    if updated.rows_affected() > 0 {
        Ok(StatusCode::OK)
    } else {
        Err(AppError::NotFound(format!("task with id {} not found", id)))
    }

    // Ok(StatusCode::OK)
    // match updated {
    //     Ok(result) => {
            // if result.rows_affected() > 0 {
            //     StatusCode::OK
            // } else {
            //     StatusCode::NOT_FOUND
            // }
    //     },
    //     Err(_) => StatusCode::INTERNAL_SERVER_ERROR
    // }
}

pub async fn delete_task(
    State(app_state): State<AppState>,
    Path(id): Path<i32>
) -> Result<StatusCode, AppError> {
    let deleted = sqlx::query!(
        "DELETE FROM tasks WHERE id = $1",
        id
    ).execute(&app_state.db).await?;

    if deleted.rows_affected() > 0 {
        Ok(StatusCode::OK)
    } else {
        Err(AppError::NotFound(format!("task with id {} not found", id)))
    }
}