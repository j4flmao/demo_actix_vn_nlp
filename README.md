# API Xử lý ngôn ngữ tiếng Việt

API REST sử dụng [Actix-web](https://actix.rs/) và thư viện [vn-nlp](https://crates.io/crates/vn-nlp) để tách từ, chuẩn hoá và tách câu cho văn bản tiếng Việt.

## Cài đặt

```bash
cargo build --release
```

## Chạy

```bash
cargo run
```

Server chạy tại `http://127.0.0.1:8080`

Swagger UI: [http://127.0.0.1:8080/swagger-ui/](http://127.0.0.1:8080/swagger-ui/)

## API Endpoints

### POST /tokenize

Tách từ trong văn bản tiếng Việt.

```bash
curl -X POST http://127.0.0.1:8080/tokenize \
  -H "Content-Type: application/json" \
  -d '{"text": "Xin chào Việt Nam!"}'
```

Kết quả:

```json
["Xin", "chào", "Việt", "Nam", "!"]
```

### POST /normalize

Chuẩn hoá văn bản (bỏ dấu tiếng Việt).

```bash
curl -X POST http://127.0.0.1:8080/normalize \
  -H "Content-Type: application/json" \
  -d '{"text": "Tiếng Việt"}'
```

Kết quả:

```json
{"normalized": "Tieng Viet"}
```

### POST /segment

Tách câu trong văn bản tiếng Việt.

```bash
curl -X POST http://127.0.0.1:8080/segment \
  -H "Content-Type: application/json" \
  -d '{"text": "Hôm nay trời đẹp. Tôi đi chơi."}'
```

Kết quả:

```json
["Hôm nay trời đẹp.", "Tôi đi chơi."]
```

### GET /health

Kiểm tra trạng thái dịch vụ.

```bash
curl http://127.0.0.1:8080/health
```

Kết quả:

```json
{"status": "ok"}
```
