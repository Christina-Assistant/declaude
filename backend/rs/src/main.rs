mod pool;

use actix_web::{web, App, HttpServer, HttpResponse};
use sqlx::MySqlPool;

async fn health(db: web::Data<MySqlPool>) -> HttpResponse {
    match sqlx::query("SELECT 1").execute(db.get_ref()).await {
        Ok(_) => HttpResponse::Ok().body("ok"),
        Err(_) => HttpResponse::ServiceUnavailable().body("db unavailable"),
    }
}

#[actix_web::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();

    let db = pool::create_pool().await?;

    sqlx::query("SELECT 1").execute(&db).await?;

    let db_data = web::Data::new(db);

    HttpServer::new(move || {
        App::new()
            .app_data(db_data.clone())
            .service(health)
    })
    .bind(("0.0.0.0", 3000))?
    .run()
    .await?;

    Ok(())
}