use laravel::prelude::*;
use serde_json::json;

pub async fn index() -> Json<serde_json::Value> {
    Json(json!({
        "status_code": 200, "success":true 
    }))
}
