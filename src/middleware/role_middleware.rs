use actix_web::dev::{Service, ServiceRequest, ServiceResponse, Transform, forward_ready};
use actix_web::{Error, HttpResponse, body::BoxBody};
use futures_util::future::{LocalBoxFuture, ready, Ready};
use sqlx::MySqlPool;
use serde_json::json;
use std::sync::Arc;
use crate::auth::jwt::decode_token;

pub struct RoleMiddleware {
    pub pool: Arc<MySqlPool>,
    pub required_role: String,
    pub jwt_secret: String,
}

impl<S> Transform<S, ServiceRequest> for RoleMiddleware
where
    S: Service<ServiceRequest, Response = ServiceResponse<BoxBody>, Error = Error> + 'static,
{
    type Response = ServiceResponse<BoxBody>;
    type Error = Error;
    type Transform = RoleMiddlewareService<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(RoleMiddlewareService {
            service,
            pool: self.pool.clone(),
            required_role: self.required_role.clone(),
            jwt_secret: self.jwt_secret.clone(),
        }))
    }
}

pub struct RoleMiddlewareService<S> {
    service: S,
    pool: Arc<MySqlPool>,
    required_role: String,
    jwt_secret: String,
}

impl<S> Service<ServiceRequest> for RoleMiddlewareService<S>
where
    S: Service<ServiceRequest, Response = ServiceResponse<BoxBody>, Error = Error> + 'static,
{
    type Response = ServiceResponse<BoxBody>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let required_role = self.required_role.clone();
        let jwt_secret = self.jwt_secret.clone();

        // Extract the Authorization header as a String early
        let header_opt = req.headers().get("Authorization").and_then(|h| h.to_str().ok()).map(|s| s.to_string());

        // Unauthorized/Forbidden response ready
        let unauthorized = HttpResponse::Unauthorized()
            .json(json!({"error": "Unauthorized or insufficient role"}))
            .map_into_boxed_body();

        // Check header
        if let Some(header) = header_opt {
            if let Some(token) = header.strip_prefix("Bearer ") {
                if let Ok(claims) = decode_token(token, &jwt_secret) {
                    if claims.roles.contains(&required_role) {
                        // Authorized, call inner service
                        let fut = self.service.call(req);
                        return Box::pin(async move {
                            fut.await
                        });
                    }
                }
            }
        }

        // If not authorized, return immediately
        Box::pin(async move { Ok(req.into_response(unauthorized)) })
    }
}
