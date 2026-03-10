use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};
use utoipa::{OpenApi, ToSchema};
use utoipa_swagger_ui::SwaggerUi;
use vn_nlp::{segment, tokenize};
use vn_nlp::normalize::strip_diacritics;

#[derive(Deserialize, ToSchema)]
struct AnalyzeRequest {
    /// Văn bản tiếng Việt cần xử lý
    text: String,
}

#[derive(Serialize, ToSchema)]
struct NormalizeResponse {
    /// Văn bản đã được chuẩn hoá (bỏ dấu)
    normalized: String,
}

#[derive(Serialize, ToSchema)]
struct HealthResponse {
    /// Trạng thái dịch vụ
    status: String,
}

#[utoipa::path(
    request_body = AnalyzeRequest,
    responses(
        (status = 200, description = "Danh sách các token", body = Vec<String>)
    )
)]
#[post("/tokenize")]
async fn tokenize_endpoint(body: web::Json<AnalyzeRequest>) -> impl Responder {
    let tokens = tokenize(&body.text).unwrap_or_default();
    let result: Vec<&str> = tokens.iter().map(|t| t.text).collect();
    HttpResponse::Ok().json(result)
}

#[utoipa::path(
    request_body = AnalyzeRequest,
    responses(
        (status = 200, description = "Văn bản đã chuẩn hoá", body = NormalizeResponse)
    )
)]
#[post("/normalize")]
async fn normalize_endpoint(body: web::Json<AnalyzeRequest>) -> impl Responder {
    let normalized = strip_diacritics(&body.text);
    HttpResponse::Ok().json(NormalizeResponse { normalized })
}

#[utoipa::path(
    request_body = AnalyzeRequest,
    responses(
        (status = 200, description = "Danh sách các câu đã tách", body = Vec<String>)
    )
)]
#[post("/segment")]
async fn segment_endpoint(body: web::Json<AnalyzeRequest>) -> impl Responder {
    let sentences = segment(&body.text).unwrap_or_default();
    let texts: Vec<&str> = sentences.iter().map(|s| s.text).collect();
    HttpResponse::Ok().json(texts)
}

#[utoipa::path(
    responses(
        (status = 200, description = "Kiểm tra trạng thái dịch vụ", body = HealthResponse)
    )
)]
#[get("/health")]
async fn health() -> impl Responder {
    HttpResponse::Ok().json(HealthResponse {
        status: "ok".to_string(),
    })
}

#[derive(OpenApi)]
#[openapi(
    paths(tokenize_endpoint, normalize_endpoint, segment_endpoint, health),
    components(schemas(AnalyzeRequest, NormalizeResponse, HealthResponse)),
    info(
        title = "API Xử lý ngôn ngữ tiếng Việt",
        version = "0.1.0",
        description = "API tách từ, chuẩn hoá và tách câu cho văn bản tiếng Việt"
    )
)]
struct ApiDoc;

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Swagger UI: http://127.0.0.1:8080/swagger-ui/");
    HttpServer::new(|| {
        App::new()
            .service(health)
            .service(tokenize_endpoint)
            .service(normalize_endpoint)
            .service(segment_endpoint)
            .service(SwaggerUi::new("/swagger-ui/{_:.*}").url("/api-docs/openapi.json", ApiDoc::openapi()))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
