use actix_web::{dev::{ServiceRequest, ServiceResponse, Transform, forward_ready}, Error, HttpResponse};
use futures_util::future::{LocalBoxFuture, ready, Ready};
use std::rc::Rc;
use crate::auth::jwt::decode_token;
use sqlx::MySqlPool;

pub struct RoleMiddleware {
    pub pool: Rc<MySqlPool>,
    pub required_role: String,
    pub jwt_secret: String,
}

impl<S, B> Transform<S, ServiceRequest> for RoleMiddleware
where
    S: actix_web::dev::Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Transform = RoleMiddlewareMiddleware<S>;
    type InitError = ();
    type Future = Ready<Result<Self::Transform, Self::InitError>>;

    fn new_transform(&self, service: S) -> Self::Future {
        ready(Ok(RoleMiddlewareMiddleware {
            service,
            pool: self.pool.clone(),
            required_role: self.required_role.clone(),
            jwt_secret: self.jwt_secret.clone(),
        }))
    }
}

pub struct RoleMiddlewareMiddleware<S> {
    service: S,
    pool: Rc<MySqlPool>,
    required_role: String,
    jwt_secret: String,
}

impl<S, B> actix_web::dev::Service<ServiceRequest> for RoleMiddlewareMiddleware<S>
where
    S: actix_web::dev::Service<ServiceRequest, Response = ServiceResponse<B>, Error = Error> + 'static,
    B: 'static,
{
    type Response = ServiceResponse<B>;
    type Error = Error;
    type Future = LocalBoxFuture<'static, Result<Self::Response, Self::Error>>;

    forward_ready!(service);

    fn call(&self, req: ServiceRequest) -> Self::Future {
        let pool = self.pool.clone();
        let required_role = self.required_role.clone();
        let jwt_secret = self.jwt_secret.clone();
        let fut = self.service.call(req);

        Box::pin(async move {
            let auth_header = fut.request().headers().get("Authorization")
                .and_then(|h| h.to_str().ok());

            if let Some(auth_header) = auth_header {
                if let Some(token) = auth_header.strip_prefix("Bearer ") {
                    if let Ok(claims) = decode_token(token, &jwt_secret) {
                        if claims.roles.contains(&required_role) {
                            return fut.await;
                        } else {
                            return Ok(fut.request().into_response(
                                HttpResponse::Forbidden().json({"error": "Forbidden, insufficient role"}).map_into_right_body()
                            ));
                        }
                    }
                }
            }

            Ok(fut.request().into_response(
                HttpResponse::Unauthorized().json({"error": "Unauthorized, missing or invalid token"}).map_into_right_body()
            ))
        })
    }
}
