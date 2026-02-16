mod error;
mod routes;
mod state;
mod layers;
mod models;


use axum::{Router, middleware::{from_fn}, routing::{patch, post}, serve};
use sqlx::{PgPool};
use tokio::{net::TcpListener};
use tower::ServiceBuilder;
use crate::state::AppState;
use crate::layers::custom::middleware_satu;
use crate::layers::custom::middleware_dua;


#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL").expect("DATABSE_URL must be set");
    let db_pool = PgPool::connect(&database_url).await.expect("could not connect to postgresql database");

    let app_state = AppState {
        db: db_pool
    };

    let app_layer = ServiceBuilder::new()
    .layer(from_fn(middleware_satu))
    .layer(from_fn(middleware_dua));

    let app: Router = Router::new()
    .route("/tasks", post(routes::task::create_task).get(routes::task::list_tasks))
    .route("/tasks/{id}", patch(routes::task::update_task).delete(routes::task::delete_task))
    .route("/login", post(routes::auth::login))
    .with_state(app_state)
    .layer(app_layer);


    let listener = TcpListener::bind("0.0.0.0:4000").await.unwrap();
    serve(listener, app).await.unwrap();
}