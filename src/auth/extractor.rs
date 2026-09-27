use axum::{RequestPartsExt, extract::FromRequestParts, http::StatusCode, response::IntoResponse};
use axum_extra::{TypedHeader, headers::{Authorization, authorization::Bearer}};
use jsonwebtoken::{Algorithm, DecodingKey, Validation};

use crate::{auth::claims::Claims, state::AppState};

// The actual extractor that spits out the validated Claims struct
pub struct AuthedUser(pub Claims);

// Specific error types for this extractor, IntoResponse impl turns it into a response cut short as error to client
pub enum AuthError {
    MissingToken,
    InvalidToken,
}

// Turn error into valid responses for Axum to handle
impl IntoResponse for AuthError {
    fn into_response(self) -> axum::response::Response {
        let status = match self {
            AuthError::MissingToken | AuthError::InvalidToken => StatusCode::UNAUTHORIZED,
        };
        
        status.into_response()
    }
}

impl FromRequestParts<AppState> for AuthedUser {
    type Rejection = AuthError;

    async fn from_request_parts(
            parts: &mut axum::http::request::Parts,
            state: &AppState,
        ) -> Result<Self, Self::Rejection> 
    {
        // Raw extraction only fails if the token is missing
        let TypedHeader(Authorization( bearer )) = parts
            .extract::<TypedHeader<Authorization<Bearer>>>()
            .await
            .map_err(|_| AuthError::MissingToken) ?;

        let token_data = jsonwebtoken::decode::<Claims>(
            bearer.token(),
            &DecodingKey::from_secret(state.jwt_secret.as_bytes()),
            &Validation::new(Algorithm::HS256)
        ).map_err(|_| AuthError::InvalidToken) ?;
        
        Ok(AuthedUser(token_data.claims))
    }
}
