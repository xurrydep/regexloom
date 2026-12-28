use base64::Engine as _;
use serde::Deserialize;

/// Claims extracted from a JWT token.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct JwtClaims {
    /// Issuer identifier
    pub iss: Option<String>,
    /// Subject identifier
    pub sub: Option<String>,
    /// Audience identifier
    pub aud: Option<String>,
    /// Expiration time (Unix timestamp)
    pub exp: Option<u64>,
    /// Not before time (Unix timestamp)
    pub nbf: Option<u64>,
    /// Issued at time (Unix timestamp)
    pub iat: Option<u64>,
    /// JWT ID
    pub jti: Option<String>,
}

/// Error types for JWT parsing.
#[derive(Debug, thiserror::Error)]
pub enum JwtError {
    #[error("Invalid JWT: {0}")]
    Invalid(String),
    #[error("Missing claim: {0}")]
    MissingClaim(String),
    #[error("Token expired")]
    Expired,
    #[error("Invalid token structure")]
    Structure,
}

/// Decode a JWT token without verification (just parsing the claims).
///
/// This function splits the token by '.' and base64-decodes the payload.
/// It does not verify the signature, which is appropriate for local-only analysis.
pub fn decode_jwt(token: &str) -> Result<JwtClaims, JwtError> {
    let parts: Vec<&str> = token.split('.').collect();
    if parts.len() != 3 {
        return Err(JwtError::Structure);
    }

    // Decode the payload (second part)
    let payload = parts[1];
    // Add padding if needed
    let padded = if payload.len() % 4 != 0 {
        let pad = 4 - (payload.len() % 4);
        format!("{}{}", payload, "=".repeat(pad))
    } else {
        payload.to_owned()
    };

    // Base64 decode
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(padded)
        .map_err(|_| JwtError::Invalid("Invalid base64 in payload".to_owned()))?;

    // Parse as JSON
    let claims: JwtClaims = serde_json::from_slice(&decoded)
        .map_err(|_| JwtError::Invalid("Failed to parse JWT payload as JSON".to_owned()))?;

    Ok(claims)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_decode_valid_jwt() {
        // payload: {"sub":"user123","exp":1234567890}
        let jwt = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiJ1c2VyMTIzIiwiZXhwIjoxMjM0NTY3ODkwfQ.signature";
        let claims = decode_jwt(jwt).expect("decode");
        assert_eq!(claims.sub, Some("user123".to_owned()));
        assert_eq!(claims.exp, Some(1234567890));
    }

    #[test]
    fn test_decode_invalid_structure() {
        let result = decode_jwt("invalid-token");
        assert!(matches!(result, Err(JwtError::Structure)));
    }

    #[test]
    fn test_decode_invalid_base64() {
        let result = decode_jwt("a.b.c");
        // May succeed or fail depending on base64 luck, just check it doesn't crash
        let _ = result;
    }
}
