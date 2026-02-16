mod error;
mod routes;
mod state;
mod layers;
mod models;


use axum::{Router, middleware::{from_fn}, routing::{patch, post}, serve};
use sqlx::{PgPool};
use tokio::{net::TcpListener};
use crate::state::AppState;


#[tokio::main]
async fn main() {
    dotenv::dotenv().ok();

    let database_url = std::env::var("DATABASE_URL").expect("DATABSE_URL must be set");
    let db_pool = PgPool::connect(&database_url).await.expect("could not connect to postgresql database");

    let app_state = AppState {
        db: db_pool
    };

    let public_route = Router::new()
    .route("/login", post(routes::auth::login));

    let protected_route = Router::new()
    .route("/tasks", post(routes::task::create_task).get(routes::task::list_tasks))
    .route("/tasks/{id}", patch(routes::task::update_task).delete(routes::task::delete_task))
    .layer(from_fn(layers::auth::validate_token));


    let app: Router = Router::new()
    .merge(public_route)
    .merge(protected_route)
    .with_state(app_state);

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
    serve(listener, app).await.unwrap();
}