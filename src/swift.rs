//! A synchronous, versioned C boundary. The caller owns both buffers.
use super::{Result, Updater, open_store_updates};
use serde_json::{Value, json};
use std::path::Path;

fn request(input: &[u8]) -> Result<Value> {
    let data: Value = serde_json::from_slice(input)?;
    if data["action"] == "store" {
        open_store_updates()?;
        return Ok(json!({}));
    }
    let field = |key: &str| data[key].as_str().ok_or("Missing updater parameter");
    let updater = Updater {
        repo: field("repo")?,
        dmg_pattern: field("pattern")?,
        app: Path::new(field("app")?),
        flake: Path::new(field("flake")?),
    };
    let install = match field("action")? {
        "check" => None,
        "install" => Some((field("version")?, std::process::id())),
        _ => return Err("Unknown update action".into()),
    };
    updater.check(install)
}

/// # Safety
/// The caller provides disjoint, valid input and output buffers of the indicated lengths.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mac_app_updater_v1(
    input: *const u8,
    len: usize,
    output: *mut u8,
    capacity: usize,
) -> usize {
    if input.is_null() || output.is_null() {
        return 0;
    }
    let input = unsafe { std::slice::from_raw_parts(input, len) };
    let reply = std::panic::catch_unwind(|| match request(input) {
        Ok(value) => value,
        Err(error) => json!({"error":error.to_string()}),
    })
    .unwrap_or_else(|_| json!({"error":"Updater failed"}))
    .to_string();
    if reply.len() > capacity {
        return 0;
    }
    unsafe { std::ptr::copy_nonoverlapping(reply.as_ptr(), output, reply.len()) };
    reply.len()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn malformed_requests_return_errors_without_overflow() {
        let mut output = [0; 512];
        for input in [b"{}".as_slice(), b"invalid", br#"{"action":"install"}"#] {
            let count = unsafe {
                mac_app_updater_v1(
                    input.as_ptr(),
                    input.len(),
                    output.as_mut_ptr(),
                    output.len(),
                )
            };
            assert!(
                serde_json::from_slice::<Value>(&output[..count]).unwrap()["error"].is_string()
            );
            assert_eq!(
                unsafe { mac_app_updater_v1(input.as_ptr(), input.len(), output.as_mut_ptr(), 1) },
                0
            );
        }
    }
}
