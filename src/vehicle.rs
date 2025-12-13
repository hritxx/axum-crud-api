use axum::{Json, debug_handler, extract::Query};

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub struct Vehicle {
    manufacturer: String,
    model: String,
    year: u32,
    id: Option<String>,
}

#[derive(Debug, serde::Deserialize, serde::Serialize)]
pub struct Customer {
    first_name: String,
    last_name: String,
}

#[debug_handler]
pub async fn vehicle_get() -> Json<Vehicle> {
    Json::from(Vehicle {
        manufacturer: "Ferrari".to_string(),
        model: "GT".to_string(),
        year: 2024,
        id: Some(uuid::Uuid::new_v4().to_string()),
    })
}

// pub async fn vehicle_post(Json(mut v): Json<Vehicle>) -> Json<Vehicle> {
//     println!(
//         "Manufacturer: {0}, mode: {1}, year: {2}",
//         v.manufacturer, v.model, v.year
//     );
//     v.id = Some(uuid::Uuid::new_v4().to_string());
//     Json::from(v)
// }
pub async fn vehicle_post(
    Query(mut v): Query<Vehicle>,
    Query(c): Query<Customer>,
) -> Json<Vehicle> {
    // println!(
    //     "Manufacturer: {0}, mode: {1}, year: {2}",
    //     v.manufacturer, v.model, v.year
    // );
    println!(
        "The name of the customer is {} {}",
        c.first_name, c.last_name
    );
    v.id = Some(uuid::Uuid::new_v4().to_string());
    Json::from(v)
}

pub async fn vehicle_put(Json(p): Json<Customer>) -> Json<Customer> {
    let mut old_c = Customer {
        first_name: String::from("Hriteek"),
        last_name: String::from("Roy"),
    };

    println!("The old customer was {:?} ", old_c);
    old_c.first_name = p.first_name.to_string();
    old_c.last_name = p.last_name.to_string();
    Json::from(old_c)
}
