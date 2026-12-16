use crate::config::Profile;
use reqwest::{Client, RequestBuilder, StatusCode};
use serde_json::{json, Value};
use std::time::Duration;

pub fn http() -> Client {
    Client::builder()
        .connect_timeout(Duration::from_secs(12))
        .timeout(Duration::from_secs(100))
        .redirect(reqwest::redirect::Policy::none())
        .build().expect("无法创建 HTTPS 客户端")
}

async fn request_json(request: RequestBuilder, missing: &str) -> Result<Value, String> {
    let response = request.send().await.map_err(|e| if e.is_timeout() {
        "请求超时，请检查网络后重试"
    } else { "无法连接 API，请检查地址、网络及证书" })?;
    match response.status() {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => return Err("认证失败，请检查 API Key 和模型权限".into()),
        StatusCode::NOT_FOUND | StatusCode::METHOD_NOT_ALLOWED => return Err(missing.into()),
        StatusCode::TOO_MANY_REQUESTS => return Err("请求过于频繁或额度不足，请稍后重试".into()),
        s if !s.is_success() => return Err(format!("接口返回 HTTP {}，请检查接口与模型设置", s.as_u16())),
        _ => {}
    }
    response.json().await.map_err(|_| "接口未返回有效 JSON".into())
}

fn model_ids(body: &Value) -> Result<Vec<String>, String> {
    let data = body["data"].as_array().ok_or("模型列表格式不兼容，请手动填写模型 ID")?;
    let mut ids: Vec<_> = data.iter()
        .filter_map(|item| item["id"].as_str())
        .map(str::trim)
        .filter(|id| !id.is_empty())
        .map(str::to_owned)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.is_empty() {
        return Err("接口未返回可用的模型 ID，请检查密钥权限或手动填写".into());
    }
    Ok(ids)
}

#[tauri::command]
pub async fn list_models(mut profile: Profile, key: String, state: tauri::State<'_, crate::AppState>) -> Result<Vec<String>, String> {
    profile.validate_endpoint()?;
    let key = profile.key(&key)?;
    let request = state.http.get(format!("{}/models", profile.base_url))
        .bearer_auth(key)
        .timeout(Duration::from_secs(15));
    let body = request_json(request, "未找到模型列表，请检查 Base URL 或手动填写模型 ID").await?;
    model_ids(&body)
}

pub async fn chat(http: &Client, profile: &Profile, key: &str, system: &str, user: &str) -> Result<String, String> {
    let request = http.post(format!("{}/chat/completions", profile.base_url))
        .bearer_auth(key)
        .json(&json!({
            "model": profile.model, "stream": false,
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": user }
            ]
        }));
    let body = request_json(request, "未找到接口或模型，请检查 Base URL 和模型名").await?;
    let choice = &body["choices"][0];
    if let Some(reason) = choice["finish_reason"].as_str() {
        if reason != "stop" {
            return Err(match reason {
                "length" => "输出达到模型上限，请缩短或分段翻译",
                "content_filter" => "服务商未返回译文，请检查内容",
                _ => "模型未正常完成回复，请检查接口兼容性",
            }.into());
        }
    }
    choice["message"]["content"].as_str().map(str::trim)
        .filter(|s| !s.is_empty()).map(String::from)
        .ok_or("无有效回复，请使用支持 Chat Completions 的模型".into())
}

#[tauri::command]
pub async fn test_profile(mut profile: Profile, key: String, state: tauri::State<'_, crate::AppState>) -> Result<(), String> {
    profile.validate()?;
    let key = profile.key(&key)?;
    chat(&state.http, &profile, &key, "Reply with OK only.", "Test").await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_unique_model_ids_without_requiring_a_selected_model() {
        let mut profile: Profile = serde_json::from_value(json!({
            "id": "", "name": "", "baseUrl": " https://example.com/api/v1/ ", "model": ""
        })).unwrap();
        profile.validate_endpoint().unwrap();
        assert_eq!(profile.base_url, "https://example.com/api/v1");
        assert!(profile.validate().is_err());
        let body = json!({"data": [
            {"id":"vendor/fast:1"}, {"id":" chat-v2 "}, {"id":"chat-v2"}, {}, {"id":" "}
        ]});
        assert_eq!(model_ids(&body).unwrap(), ["chat-v2", "vendor/fast:1"]);
    }

    #[test]
    fn reject_empty_or_incompatible_model_lists() {
        for body in [json!({"data":[]}), json!({"data":[{"id":null}]}), json!({"error":"invalid"})] {
            assert!(model_ids(&body).is_err());
        }
    }
}
