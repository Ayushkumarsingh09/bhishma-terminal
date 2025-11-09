#[cfg(test)]
mod tests {
    use bhishma_common::{AuthUser, DataPlane};
    use uuid::Uuid;

    use crate::{
        auth::{decode_token, issue_token},
        config::Config,
    };

    #[test]
    fn jwt_round_trip() {
        let cfg = Config {
            database_url: String::new(),
            jwt_secret: "test-secret-bhishma-jwt-32-bytes-ok".into(),
            jwt_issuer: "bhishma-platform".into(),
            jwt_ttl_secs: 900,
            listen_addr: "127.0.0.1:0".into(),
            service_name: "test".into(),
            ai_worker_url: None,
        };
        let user = AuthUser {
            id: Uuid::now_v7(),
            org_id: Uuid::now_v7(),
            email: "demo@bhishma.local".into(),
            display_name: "Demo".into(),
            roles: vec!["Analyst".into()],
            data_plane: DataPlane::Demo,
        };
        let token = issue_token(&cfg, &user).expect("issue");
        let claims = decode_token(&cfg, &token).expect("decode");
        assert_eq!(claims.email, user.email);
        assert_eq!(claims.data_plane, "demo");
        assert!(claims.roles.contains(&"Analyst".into()));
    }
}
