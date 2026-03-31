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

    pub fn notify(product_type: &str, status: &str, product: crate::model::product::Product) {
        let subscribers = SubscriberRepository::list_all(product_type);
        for subscriber in subscribers {
            let notification = Notification {
                product_title: product.title.clone(), // Changed from name to title
                product_type: product_type.to_string(),
                product_url: format!("http://localhost:8000/product/{}", product.id),
                subscriber_name: subscriber.name.clone(),
                status: status.to_string(),
            };
    
            let client = reqwest::blocking::Client::new();
            let _ = client.post(&subscriber.url)
                .json(&notification)
                .send();
        }
    }
}