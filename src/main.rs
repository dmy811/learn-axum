mod error;
mod routes;
mod state;
mod layers;
mod models;


use std::net::SocketAddr;

use axum::{Router, ServiceExt, middleware::from_fn, routing::{patch, post}, serve};
use sqlx::{PgPool};
use tokio::{net::TcpListener};
use tower_governor::{GovernorLayer, governor::GovernorConfigBuilder};
use crate::state::AppState;


#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL").expect("DATABSE_URL must be set");
    let storage_path = std::env::var("STORAGE_PATH").expect("STORAGE_PATH must be set");
    let db_pool = PgPool::connect(&database_url).await.expect("could not connect to postgresql database");

    let app_state = AppState {
        db: db_pool,
        storage_path
    };

    let governor_layer = GovernorConfigBuilder::default()
    .per_second(5)
    .burst_size(10) // untuk ngasih kelonggaran pas awal awal kasih 10 request sekaligus ngga papa
    .finish()
    .expect("could not build governor");

    let public_route = Router::new()
    .route("/login", post(routes::auth::login))
    .route("/upload", post(routes::task::upload));

    let protected_route = Router::new()
    .route("/tasks", post(routes::task::create_task).get(routes::task::list_tasks))
    .route("/tasks/{id}", patch(routes::task::update_task).delete(routes::task::delete_task))
    .layer(from_fn(layers::auth::validate_token));


    let app: Router = Router::new()
    .merge(public_route)
    .merge(protected_route)
    .with_state(app_state)
    .layer(GovernorLayer::new(governor_layer));

    //  let app_layer = ServiceBuilder::new()
    // .layer(from_fn(middleware_satu))
    // .layer(from_fn(middleware_dua));

    // let app: Router = Router::new()
    // .route("/tasks", post(routes::task::create_task).get(routes::task::list_tasks))
    // .route("/tasks/{id}", patch(routes::task::update_task).delete(routes::task::delete_task))
    // .route("/login", post(routes::auth::login))
    // .with_state(app_state)
    // .layer(app_layer);


    let listener = TcpListener::bind("0.0.0.0:4000").await.unwrap();
    serve(listener, app.into_make_service_with_connect_info::<SocketAddr>()).await.unwrap();
}