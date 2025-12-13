mod vehicle;
use axum::{
    Router,
    routing::{get, put},
};

use vehicle::{vehicle_get, vehicle_post, vehicle_put};

#[tokio::main]
async fn main() {
    // create the axum router
    let router1 = Router::new()
        .route("/vehicle", get(vehicle_get).post(vehicle_post))
        .route("/vehicle", put(vehicle_put));

    // define the IP and the port listener(TCP)
    let address = "0.0.0.0:3040";
    let listener = tokio::net::TcpListener::bind(address).await.unwrap();

    // 3. call axum serve to launch teh web_server
    axum::serve(listener, router1).await.unwrap();
}
