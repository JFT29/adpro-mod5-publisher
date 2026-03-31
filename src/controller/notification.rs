use rocket::serde::json::Json;
use crate::model::subscriber::Subscriber;
use crate::service::notification::NotificationService;

pub struct NotificationController;

#[post("/<product_type>", data = "<subscriber>")]
pub fn subscribe(product_type: &str, subscriber: Json<Subscriber>) -> Json<Subscriber> {

}

#[delete("/<product_type>?<url>")]
pub fn unsubscribe(product_type: &str, url: &str) -> Json<Option<Subscriber>> {

}