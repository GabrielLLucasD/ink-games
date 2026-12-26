use std::sync::Arc;

use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};
use axum::routing::{delete, get};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

use crate::store::QuestionStore;

#[derive(Clone)]
pub struct AdminState {
    pub store: Arc<QuestionStore>,
}

#[derive(Deserialize)]
pub struct CreateQuestionsBody {
    pub questions: Vec<String>,
}

#[derive(Serialize)]
pub struct QuestionBody {
    pub id: i64,
    pub text: String,
}

pub fn router(store: Arc<QuestionStore>) -> Router {
    Router::new()
        .route("/perguntas", get(list_questions).post(create_questions))
        .route("/perguntas/{id}", delete(delete_question))
        .with_state(AdminState { store })
}

fn authorize(headers: &HeaderMap) -> Result<(), StatusCode> {
    let expected = std::env::var("X_API_TOKEN").unwrap_or_default();
    if expected.is_empty() {
        return Err(StatusCode::UNAUTHORIZED);
    }
    let provided = headers
        .get("x-api-token")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    if provided == expected {
        Ok(())
    } else {
        Err(StatusCode::UNAUTHORIZED)
    }
}

async fn list_questions(
    State(state): State<AdminState>,
    headers: HeaderMap,
) -> Result<Json<Vec<QuestionBody>>, StatusCode> {
    authorize(&headers)?;
    let list = state
        .store
        .list()
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok(Json(
        list.into_iter()
            .map(|q| QuestionBody {
                id: q.id,
                text: q.text,
            })
            .collect(),
    ))
}

async fn create_questions(
    State(state): State<AdminState>,
    headers: HeaderMap,
    Json(body): Json<CreateQuestionsBody>,
) -> Result<(StatusCode, Json<Vec<QuestionBody>>), StatusCode> {
    authorize(&headers)?;
    let created = state
        .store
        .insert_many(&body.questions)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    Ok((
        StatusCode::CREATED,
        Json(
            created
                .into_iter()
                .map(|q| QuestionBody {
                    id: q.id,
                    text: q.text,
                })
                .collect(),
        ),
    ))
}

async fn delete_question(
    State(state): State<AdminState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<StatusCode, StatusCode> {
    authorize(&headers)?;
    let deleted = state
        .store
        .delete(id)
        .map_err(|_| StatusCode::INTERNAL_SERVER_ERROR)?;
    if deleted {
        Ok(StatusCode::NO_CONTENT)
    } else {
        Err(StatusCode::NOT_FOUND)
    }
}
