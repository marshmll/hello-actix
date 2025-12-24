use actix_web::{App, HttpResponse, HttpServer, Responder, get, middleware::Logger, web};
use sqlx::{FromRow, PgPool, postgres::PgPoolOptions};

#[derive(Debug, FromRow, serde::Serialize)]
struct Account {
    account_id: i64,
    email: String,
    account_created_at: chrono::DateTime<chrono::Utc>,
}

#[get("/users")]
async fn list_accounts(pool: web::Data<PgPool>) -> impl Responder {
    match sqlx::query_as::<_, Account>(
        "SELECT account_id, email, account_created_at FROM v4.account",
    )
    .fetch_all(pool.get_ref())
    .await
    {
        Ok(accounts) => HttpResponse::Ok().json(accounts),
        Err(err) => {
            eprintln!("Database error: {:?}", err);
            HttpResponse::InternalServerError().body("Database error")
        }
    }
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    env_logger::init_from_env(env_logger::Env::new().default_filter_or("debug"));

    let database_url = "postgres://postgres:postgres@10.140.0.43:5432/postgres";
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await
        .expect("Failed to connect to database");

    HttpServer::new(move || {
        App::new()
            .wrap(Logger::default())
            .app_data(web::Data::new(pool.clone()))
            .service(list_accounts)
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
