use std::{collections::HashMap, ptr, sync::{LazyLock, Mutex}};
use windows_sys::Win32::{Foundation::{GetLastError, ERROR_NOT_FOUND}, Security::Credentials::*};

static KEY_CACHE: LazyLock<Mutex<HashMap<(String, String), String>>> = LazyLock::new(Default::default);

// The service URL is part of the credential name. A changed URL must never inherit a key.
fn target(id: &str, url: &str) -> Vec<u16> {
    format!("DevTranslate/{id}/{url}").encode_utf16().chain([0]).collect()
}

pub fn read(id: &str, url: &str) -> Result<Option<String>, String> {
    let cache_key = (id.to_owned(), url.to_owned());
    if let Some(secret) = KEY_CACHE.lock().unwrap().get(&cache_key) {
        return Ok(Some(secret.clone()));
    }
    let name = target(id, url);
    let mut data = ptr::null_mut();
    // CredReadW owns the returned buffer until CredFree. Copy before releasing it.
    let result = unsafe {
        if CredReadW(name.as_ptr(), CRED_TYPE_GENERIC, 0, &mut data) == 0 {
            return if GetLastError() == ERROR_NOT_FOUND { Ok(None) }
                else { Err("无法读取 Windows 凭据管理器".into()) };
        }
        let len = (*data).CredentialBlobSize as usize;
        let result = if len == 0 { Ok(None) } else {
            let bytes = std::slice::from_raw_parts((*data).CredentialBlob, len);
            String::from_utf8(bytes.to_vec()).map(Some).map_err(|_| "请重新保存 API Key".to_string())
        };
        CredFree(data.cast());
        result
    };
    if let Ok(Some(ref secret)) = result {
        KEY_CACHE.lock().unwrap().insert(cache_key, secret.clone());
    }
    result
}

pub fn write(id: &str, url: &str, value: &str) -> Result<(), String> {
    let mut name = target(id, url);
    let mut secret = value.as_bytes().to_vec();
    let credential = CREDENTIALW {
        TargetName: name.as_mut_ptr(),
        Type: CRED_TYPE_GENERIC,
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        CredentialBlob: secret.as_mut_ptr(),
        CredentialBlobSize: secret.len() as u32,
        ..Default::default()
    };
    // Windows copies both buffers during the call.
    if unsafe { CredWriteW(&credential, 0) } == 0 {
        return Err("无法写入 Windows 凭据管理器，请检查密钥长度和系统权限".into());
    }
    KEY_CACHE.lock().unwrap().insert((id.to_owned(), url.to_owned()), value.to_owned());
    Ok(())
}

pub fn remove(id: &str, url: &str) -> Result<(), String> {
    let name = target(id, url);
    unsafe {
        if CredDeleteW(name.as_ptr(), CRED_TYPE_GENERIC, 0) == 0 && GetLastError() != ERROR_NOT_FOUND {
            return Err("无法删除已保存的凭据".into());
        }
    }
    KEY_CACHE.lock().unwrap().remove(&(id.to_owned(), url.to_owned()));
    Ok(())
}
