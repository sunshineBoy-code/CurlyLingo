use crate::config::Profile;
use reqwest::{Client, RequestBuilder, StatusCode};
use serde_json::{json, Value};
use std::time::Duration;

pub fn http() -> Client {
    Client::builder()
        .connect_timeout(Duration::from_secs(12))
        .timeout(Duration::from_secs(100))
        .tcp_nodelay(true)
        .tcp_keepalive(Duration::from_secs(30))
        .pool_idle_timeout(Duration::from_secs(90))
        .pool_max_idle_per_host(4)
        .redirect(reqwest::redirect::Policy::none())
        .build().expect("无法创建 HTTPS 客户端")
}

async fn send(request: RequestBuilder, missing: &str) -> Result<reqwest::Response, String> {
    let response = request.send().await.map_err(|e| if e.is_timeout() {
        "请求超时，请检查网络后重试"
    } else { "无法连接 API，请检查地址、网络及证书" })?;
    match response.status() {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => return Err("认证失败，请检查 API Key 和模型权限".into()),
        StatusCode::NOT_FOUND | StatusCode::METHOD_NOT_ALLOWED => return Err(missing.into()),
        StatusCode::TOO_MANY_REQUESTS => return Err("请求过于频繁或额度不足，请稍后重试".into()),
        s if matches!(s.as_u16(), 400 | 422) => return Err("接口拒绝请求，请检查模型和思考参数设置".into()),
        s if !s.is_success() => return Err(format!("接口返回 HTTP {}，请检查接口与模型设置", s.as_u16())),
        _ => {}
    }
    Ok(response)
}

async fn request_json(request: RequestBuilder, missing: &str) -> Result<Value, String> {
    send(request, missing).await?.json().await.map_err(|_| "接口未返回有效 JSON".into())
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

#[derive(Default, serde::Deserialize)]
#[serde(default)]
pub struct Options {
    pub profile: String,
    pub thinking: std::collections::HashMap<String, String>,
    pub cache: bool,
    pub refresh: bool,
    pub parallel: bool,
}

impl Options {
    pub fn thinking_for(&self, profile: &Profile) -> &str {
        self.thinking.get(&profile.id).map(String::as_str).unwrap_or_default()
    }
}

pub type Delta = tauri::ipc::Channel<String>;

pub async fn complete(http: &Client, profile: &Profile, key: &str, system: &str, user: &str,
    delta: Option<Delta>, thinking: &str) -> Result<String, String> {
    let mut on_chunk = delta.map(|channel| {
        move |chunk: &str| channel.send(chunk.to_owned()).map_err(|_| "输出窗口已关闭".to_owned())
    });
    complete_with(http, profile, key, system, user, on_chunk.as_mut(), thinking).await
}

pub async fn complete_with<F>(http: &Client, profile: &Profile, key: &str, system: &str, user: &str,
    mut on_chunk: Option<&mut F>, thinking: &str) -> Result<String, String>
where
    F: FnMut(&str) -> Result<(), String>,
{
    let mut body = json!({
            "model": profile.model, "stream": on_chunk.is_some(),
            "messages": [
                { "role": "system", "content": system },
                { "role": "user", "content": user }
            ]
    });
    match thinking {
        "thinking" => body["thinking"] = json!({"type":"disabled"}),
        "enable_thinking" => body["enable_thinking"] = json!(false),
        "reasoning_effort" => body["reasoning_effort"] = json!("none"),
        _ => {}
    }
    let request = http.post(format!("{}/chat/completions", profile.base_url))
        .bearer_auth(key).json(&body);
    let mut response = send(request, "未找到接口或模型，请检查 Base URL 和模型名").await?;
    if response.headers().get("content-type").and_then(|h| h.to_str().ok())
        .is_some_and(|mime| mime.starts_with("text/event-stream")) {
        let mut stream = Stream::default();
        while let Some(bytes) = response.chunk().await.map_err(|_| "流式连接中断，请重试")? {
            let start = stream.text.len();
            stream.push(&bytes)?;
            if let Some(callback) = on_chunk.as_deref_mut() {
                if stream.text.len() > start {
                    callback(&stream.text[start..])?;
                }
            }
            if stream.done { break; }
        }
        return stream.finish();
    }
    let body: Value = response.json().await.map_err(|_| "接口未返回有效 JSON 或事件流")?;
    let choice = &body["choices"][0];
    check_reason(choice)?;
    choice["message"]["content"].as_str().map(str::trim)
        .filter(|s| !s.is_empty()).map(String::from)
        .ok_or("无有效回复，请使用支持 Chat Completions 的模型".into())
}

fn check_reason(choice: &Value) -> Result<(), String> {
    if let Some(reason) = choice["finish_reason"].as_str() {
        if reason != "stop" {
            return Err(match reason {
                "length" => "输出达到模型上限，请缩短或分段翻译",
                "content_filter" => "服务商未返回译文，请检查内容",
                _ => "模型未正常完成回复，请检查接口兼容性",
            }.into());
        }
    }
    Ok(())
}

#[derive(Default)]
struct Stream {
    pending: Vec<u8>,
    text: String,
    done: bool,
}

impl Stream {
    // UTF-8 characters and SSE records may span HTTP chunks.
    fn push(&mut self, bytes: &[u8]) -> Result<(), String> {
        for &byte in bytes {
            if byte != b'\n' {
                self.pending.push(byte);
                continue;
            }
            let line = std::str::from_utf8(&self.pending).map_err(|_| "流式输出编码错误")?.trim();
            if let Some(data) = line.strip_prefix("data:").map(str::trim) {
                if data == "[DONE]" { self.done = true; break; }
                let event: Value = serde_json::from_str(data).map_err(|_| "无法解析流式输出")?;
                if event.get("error").is_some() { return Err("模型返回流式错误".into()); }
                let choice = &event["choices"][0];
                check_reason(choice)?;
                if let Some(part) = choice["delta"]["content"].as_str() { self.text.push_str(part); }
                if choice["finish_reason"] == "stop" { self.done = true; break; }
            }
            self.pending.clear();
        }
        Ok(())
    }

    fn finish(mut self) -> Result<String, String> {
        if !self.done && !self.pending.is_empty() { self.push(b"\n")?; }
        if !self.done { return Err("流式输出未完成，请重试".into()); }
        if self.text.trim().is_empty() { return Err("模型未返回有效内容".into()); }
        Ok(self.text.trim().to_owned())
    }
}

#[tauri::command]
pub async fn test_profile(mut profile: Profile, key: String, thinking: String, state: tauri::State<'_, crate::AppState>) -> Result<(), String> {
    profile.validate()?;
    let key = profile.key(&key)?;
    complete(&state.http, &profile, &key, "Reply with OK only.", "Test", None, &thinking).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stream_handles_split_unicode_and_incomplete_results() {
        let mut s = Stream::default();
        let line = ": ping\r\ndata: {\"choices\":[{\"delta\":{\"content\":\"中🙂\"}}]}\r\n\r\n";
        for b in line.as_bytes() { s.push(&[*b]).unwrap(); }
        assert_eq!(s.text, "中🙂");
        s.push(b"data: [DONE]\n").unwrap();
        assert_eq!(s.finish().unwrap(),"中🙂");
        let mut truncated = Stream::default();
        truncated.push(line.as_bytes()).unwrap();
        assert!(truncated.finish().is_err());
        assert!(Stream::default().push(b"data: {\"choices\":[{\"finish_reason\":\"length\"}]}\n").is_err());
    }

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
