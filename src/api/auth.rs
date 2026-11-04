use axum::{
    extract::{Request, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    middleware::Next,
    response::{IntoResponse, Json, Response},
};
use serde::{Deserialize, Serialize};

use crate::state::AppState;

#[derive(Deserialize)]
pub struct LoginPayload {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub success: bool,
    pub message: String,
    pub token: Option<String>,
    pub username: Option<String>,
}

#[derive(Serialize)]
pub struct AuthStatusResponse {
    pub authenticated: bool,
    pub username: Option<String>,
}

#[derive(Deserialize)]
pub struct ChangePasswordPayload {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Serialize)]
pub struct ActionResponse {
    pub success: bool,
    pub message: String,
}

pub fn extract_token_from_headers(headers: &HeaderMap) -> Option<String> {
    // 1. Tenta header Authorization: Bearer <token>
    if let Some(auth_val) = headers.get(header::AUTHORIZATION).and_then(|h| h.to_str().ok()) {
        if let Some(token) = auth_val.strip_prefix("Bearer ") {
            let trimmed = token.trim();
            if !trimmed.is_empty() {
                return Some(trimmed.to_string());
            }
        }
    }

    // 2. Tenta Cookie nethsecurity_session=<token>
    if let Some(cookie_val) = headers.get(header::COOKIE).and_then(|h| h.to_str().ok()) {
        for cookie in cookie_val.split(';') {
            let trimmed = cookie.trim();
            if let Some(token) = trimmed.strip_prefix("nethsecurity_session=") {
                let trimmed_token = token.trim();
                if !trimmed_token.is_empty() {
                    return Some(trimmed_token.to_string());
                }
            }
        }
    }

    None
}

pub async fn require_auth(
    State(state): State<AppState>,
    headers: HeaderMap,
    request: Request,
    next: Next,
) -> Result<Response, StatusCode> {
    let token = extract_token_from_headers(&headers)
        .or_else(|| {
            // Tenta query param ?token=
            request
                .uri()
                .query()
                .and_then(|q| {
                    for pair in q.split('&') {
                        if let Some((k, v)) = pair.split_once('=') {
                            if k == "token" {
                                return Some(v.to_string());
                            }
                        }
                    }
                    None
                })
        });

    if let Some(tok) = token {
        if state.auth_service.validate_token(&tok).is_some() {
            return Ok(next.run(request).await);
        }
    }

    Err(StatusCode::UNAUTHORIZED)
}

pub async fn login_handler(
    State(state): State<AppState>,
    Json(payload): Json<LoginPayload>,
) -> impl IntoResponse {
    match state.auth_service.login(&payload.username, &payload.password) {
        Ok(token) => {
            let cookie_val = format!(
                "nethsecurity_session={}; Path=/; HttpOnly; SameSite=Lax; Max-Age=604800",
                token
            );

            let mut response = Json(LoginResponse {
                success: true,
                message: "Autenticação realizada com sucesso.".to_string(),
                token: Some(token),
                username: Some(payload.username),
            })
            .into_response();

            if let Ok(hdr) = HeaderValue::from_str(&cookie_val) {
                response.headers_mut().insert(header::SET_COOKIE, hdr);
            }

            response
        }
        Err(err) => (
            StatusCode::UNAUTHORIZED,
            Json(LoginResponse {
                success: false,
                message: err.to_string(),
                token: None,
                username: None,
            }),
        )
            .into_response(),
    }
}

pub async fn status_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Json<AuthStatusResponse> {
    if let Some(token) = extract_token_from_headers(&headers) {
        if let Some(username) = state.auth_service.validate_token(&token) {
            return Json(AuthStatusResponse {
                authenticated: true,
                username: Some(username),
            });
        }
    }

    Json(AuthStatusResponse {
        authenticated: false,
        username: None,
    })
}

pub async fn logout_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Some(token) = extract_token_from_headers(&headers) {
        state.auth_service.logout(&token);
    }

    let cookie_val = "nethsecurity_session=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0";
    let mut response = Json(ActionResponse {
        success: true,
        message: "Sessão encerrada.".to_string(),
    })
    .into_response();

    if let Ok(hdr) = HeaderValue::from_str(cookie_val) {
        response.headers_mut().insert(header::SET_COOKIE, hdr);
    }

    response
}

pub async fn change_password_handler(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(payload): Json<ChangePasswordPayload>,
) -> (StatusCode, Json<ActionResponse>) {
    let username = match extract_token_from_headers(&headers)
        .and_then(|tok| state.auth_service.validate_token(&tok))
    {
        Some(u) => u,
        None => {
            return (
                StatusCode::UNAUTHORIZED,
                Json(ActionResponse {
                    success: false,
                    message: "Não autorizado.".to_string(),
                }),
            );
        }
    };

    match state.auth_service.change_password(
        &username,
        &payload.current_password,
        &payload.new_password,
    ) {
        Ok(_) => (
            StatusCode::OK,
            Json(ActionResponse {
                success: true,
                message: "Senha alterada com sucesso!".to_string(),
            }),
        ),
        Err(e) => (
            StatusCode::BAD_REQUEST,
            Json(ActionResponse {
                success: false,
                message: e,
            }),
        ),
    }
}
