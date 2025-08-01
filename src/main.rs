use actix_web::{post, web, App, HttpResponse, HttpServer, Responder};
use actix_cors::Cors;
use actix_files::Files;
use serde::Deserialize;

#[derive(Deserialize)]
struct Reciever {
    tag: String,
}

#[post("/post")]
async fn post_test(info: web::Json<Reciever>) -> impl Responder {
    println!("Received: {}", info.tag);
    HttpResponse::Ok().body("ok")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    HttpServer::new(|| {
        App::new()
            .wrap(Cors::permissive())
            .service(post_test)
            .service(Files::new("/", "page/build/web").index_file("index.html"))
    })
    .bind(("127.0.0.1", 7080))?
    .run()
    .await
}
