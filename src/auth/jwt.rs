use jsonwebtoken::{decode, Algorithm, Validation, DecodingKey, TokenData, errors::Result as JwtResult};
use serde::{Serialize, Deserialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,          // user_id
    pub roles: Vec<String>,   // roles assigned
    pub exp: usize,           // expiration timestamp
}

// Decode JWT
pub fn decode_token(token: &str, secret: &str) -> JwtResult<Claims> {
    let token_data: TokenData<Claims> = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_ref()),
        &Validation::new(Algorithm::HS256),
    )?;
    Ok(token_data.claims)
}
