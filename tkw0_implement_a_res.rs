use actix_web::{web, App, HttpServer, Responder};
use actix_web::http::header::ContentType;
use serde::{Deserialize, Serialize};

// Define a struct to hold notification data
#[derive(Serialize, Deserialize)]
struct Notification {
    title: String,
    message: String,
    timestamp: i64,
}

// Define a struct to hold the notifier app state
struct Notifier {
    notifications: Vec<Notification>,
}

impl Notifier {
    fn new() -> Self {
        Notifier { notifications: Vec::new() }
    }

    fn add_notification(&mut self, notification: Notification) {
        self.notifications.push(notification);
    }

    fn get_notifications(&self) -> Vec<Notification> {
        self.notifications.clone()
    }
}

// Define a handler for the notifications endpoint
async fn get_notifications(notifier: web::Data<Notifier>) -> impl Responder {
    let notifications = notifier.get_notifications();
    web::Json(notifications)
}

// Define a handler for adding new notifications
async fn add_notification(notifier: web::Data<Notifier>, req: web::Json<Notification>) -> impl Responder {
    notifier.add_notification(req.into_inner());
    web::HttpResponse::Ok()
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let notifier = web::Data::new(Notifier::new());

    HttpServer::new(move || {
        App::new()
            .app_data(notifier.clone())
            .service(web::resource("/notifications").route(web::get().to(get_notifications)))
            .service(web::resource("/notifications").route(web::post().to(add_notification)))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}