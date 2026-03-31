use rocket::serde::json::Json;
use crate::model::subscriber::Subscriber;
use crate::service::notification::NotificationService;

pub struct NotificationController;

#[post("/<product_type>", data = "<subscriber>")]
pub fn subscribe(product_type: &str, subscriber: Json<Subscriber>) -> Json<Subscriber> {
    #[post("/<product_type>", data = "<subscriber>")]
    pub fn subscribe(product_type: &str, subscriber: Json<Subscriber>) -> Json<Subscriber> {
        let result = NotificationService::subscribe(product_type, &subscriber.url, &subscriber.name);
        Json(result)
    }
}

#[delete("/<product_type>?<url>")]
pub fn unsubscribe(product_type: &str, url: &str) -> Json<Option<Subscriber>> {
    #[delete("/<product_type>?<url>")]
    pub fn unsubscribe(product_type: &str, url: &str) -> Json<Option<Subscriber>> {
        let result = NotificationService::unsubscribe(product_type, url);
        Json(result)
    }
}