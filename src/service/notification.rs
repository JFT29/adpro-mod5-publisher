use crate::model::subscriber::Subscriber;
use crate::repository::subscriber::SubscriberRepository;
use crate::model::notification::Notification;

pub struct NotificationService;

impl NotificationService {
    pub fn subscribe(product_type: &str, url: &str, name: &str) -> Subscriber {
        let subscriber = Subscriber::new(url.to_string(), name.to_string());
        SubscriberRepository::add(product_type, subscriber)
    }

    pub fn unsubscribe(product_type: &str, url: &str) -> Option<Subscriber> {
        SubscriberRepository::delete(product_type, url)
    }
}