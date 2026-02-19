//! Auth: JWT issue/verify, password hashing, claims for RBAC.

use argon2::password_hash::{rand_core::OsRng, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use jsonwebtoken::{decode, encode, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};

const DEFAULT_ALG: jsonwebtoken::Algorithm = jsonwebtoken::Algorithm::HS256;

/// Claims carried in the JWT (subject = user id/email, roles for RBAC).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub roles: Vec<String>,
    pub exp: i64,
    pub iat: i64,
}

/// Hash a plain password with Argon2id.
pub fn hash_password(password: &str) -> anyhow::Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| anyhow::anyhow!("hash: {}", e))?;
    Ok(hash.to_string())
}

/// Verify a password against a stored hash.
pub fn verify_password(password: &str, hash: &str) -> anyhow::Result<bool> {
    let parsed = PasswordHash::new(hash).map_err(|e| anyhow::anyhow!("parse hash: {}", e))?;
    Ok(Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok())
}

/// Issue a JWT for the given user (sub + roles).
pub fn encode_jwt(secret: &[u8], sub: &str, roles: Vec<String>, exp_secs: i64) -> anyhow::Result<String> {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64;
    let claims = Claims {
        sub: sub.to_string(),
        roles,
        exp: now + exp_secs,
        iat: now,
    };
    let token = encode(
        &Header::default(),
        &claims,
        &EncodingKey::from_secret(secret),
    )
    .map_err(|e| anyhow::anyhow!("jwt encode: {}", e))?;
    Ok(token)
}

/// Verify a JWT and return claims. Returns error if invalid or expired.
pub fn decode_jwt(secret: &[u8], token: &str) -> anyhow::Result<Claims> {
    let mut validation = Validation::new(DEFAULT_ALG);
    validation.validate_exp = true;
    let token_data = decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret),
        &validation,
    )
    .map_err(|e| anyhow::anyhow!("jwt decode: {}", e))?;
    Ok(token_data.claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_password() {
        let hash = hash_password("hello").unwrap();
        assert!(verify_password("hello", &hash).unwrap());
        assert!(!verify_password("wrong", &hash).unwrap());
    }

    #[test]
    fn roundtrip_jwt() {
        let secret = b"test-secret";
        let token = encode_jwt(secret, "user@example.com", vec!["user".into()], 3600).unwrap();
        let claims = decode_jwt(secret, &token).unwrap();
        assert_eq!(claims.sub, "user@example.com");
        assert_eq!(claims.roles, &["user"]);
    }
}
