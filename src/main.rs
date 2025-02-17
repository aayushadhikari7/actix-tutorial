use actix_web::{web, App, HttpServer, Responder, HttpResponse};
use actix_multipart::Multipart;
use futures_util::StreamExt;
use std::io::Write;
use uuid::Uuid;
use serde_json::json;

async fn upload_file(mut payload: Multipart) -> impl Responder {
    println!("Upload endpoint hit!"); // Debugging print

    while let Some(field) = payload.next().await {
        match field {
            Ok(mut field) => {
                let filename = format!("./uploads/{}.jpg", Uuid::new_v4());
                let mut file = match std::fs::File::create(&filename) {
                    Ok(f) => f,
                    Err(e) => return HttpResponse::InternalServerError().json(json!({ "error": e.to_string() })),
                };

                while let Some(chunk) = field.next().await {
                    if let Ok(data) = chunk {
                        if let Err(e) = file.write_all(&data) {
                            return HttpResponse::InternalServerError().json(json!({ "error": e.to_string() }));
                        }
                    }
                }
            }
            Err(e) => {
                return HttpResponse::BadRequest().json(json!({ "error": e.to_string() }));
            }
        }
    }

    HttpResponse::Ok().json(json!({ "message": "File uploaded successfully" }))
}

async fn index() -> impl Responder {
    HttpResponse::Ok().body("Damn, This is actually working?🔥")
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    std::fs::create_dir_all("./uploads")?;

    println!("🚀 Server running at http://127.0.0.1:8080");

    HttpServer::new(|| {
        App::new()
            .route("/", web::get().to(index)) // Debugging route
            .route("/upload", web::post().to(upload_file))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
