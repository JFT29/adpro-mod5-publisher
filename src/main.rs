#[macro_use] extern crate rocket;

pub mod controller;
pub mod service;
pub mod repository;
pub mod model;

use dotenvy::dotenv;
use crate::controller::route_stage;

#[launch]
fn rocket() -> _ {
    rocket::build()
        .mount("/product", routes![
            crate::controller::product::list,
            crate::controller::product::read,
            crate::controller::product::create,
            crate::controller::product::delete,
        ])
        .mount("/notifications", routes![
            crate::controller::notification::subscribe,
            crate::controller::notification::unsubscribe,
        ])
}
