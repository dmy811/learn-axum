use std::env;

use axum::{extract::Request, http::header::AUTHORIZATION, middleware::Next, response::Response};
use jsonwebtoken::{DecodingKey, Validation, decode};

use crate::{error::AppError, models::auth::{Claim, UserContext}};

tokio::task_local! {
    pub static USER_CONTEXT: UserContext
}

pub async fn validate_token(mut req: Request, next: Next) -> Result<Response, AppError>{
    let token = req.headers()
    .get(AUTHORIZATION)
    .and_then(|v| v.to_str().ok())
    .and_then(|v| v.strip_prefix("Bearer "))
    .ok_or_else(|| AppError::InvalidToken())?;


    let jwt_secret = env::var("JWT_SECRET")
    .map_err(|_| AppError::InvalidToken())?; 

    let claim = decode::<Claim>(
        token,
        &DecodingKey::from_secret(jwt_secret.as_ref()),
        &Validation::default()
    ).map_err(|_| AppError::InvalidToken())?;

    // dibawah cara biasa 
    // req.extensions_mut().insert(UserContext {
    //     username: claim.claims.sub
    // });    

    // Ok(next.run(req).await)
    // jika pakai yang di atas maka di routes yang membutuhkan authenticated credential harus pakai parameter ini Extension(user_ctx): Extension<UserContext>

    // dibawah kalau pakai task local
    let user_context = UserContext {
        username: claim.claims.sub
    };
    Ok(USER_CONTEXT.scope(user_context, next.run(req)).await)
}