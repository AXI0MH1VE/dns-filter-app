use std::process::Command;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
pub struct DnsStatus {
    pub protected: bool,
    pub level: String,
    pub primary_dns: String,
    pub secondary_dns: String,
}

#[derive(Serialize, Deserialize)]
pub struct DnsResult {
    pub success: bool,
    pub message: String,
}

fn get_active_adapter() -> Option<String> {
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Get-NetAdapter | Where-Object {$_.Status -eq 'Up'} | Select-Object -First 1 -ExpandProperty Name"
        ])
        .output()
        .ok()?;
    
    let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if name.is_empty() { None } else { Some(name) }
}

#[tauri::command]
fn get_dns_status() -> Result<DnsStatus, String> {
    let adapter = get_active_adapter().ok_or("No active network adapter found")?;
    
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!("Get-DnsClientServerAddress -InterfaceAlias '{}' -AddressFamily IPv4 | Select-Object -ExpandProperty ServerAddresses", adapter)
        ])
        .output()
        .map_err(|e| e.to_string())?;
    
    let output_str = String::from_utf8_lossy(&output.stdout);
    let dns_servers: Vec<&str> = output_str
        .trim()
        .lines()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    
    let (primary, secondary) = match dns_servers.as_slice() {
        [p, s] => (p.to_string(), s.to_string()),
        [p] => (p.to_string(), String::new()),
        _ => (String::new(), String::new()),
    };
    
    let (protected, level) = match primary.as_str() {
        "94.140.14.14" => (true, "basic".to_string()),
        "45.90.28.0" | "45.90.28.68" | "45.90.30.0" | "45.90.30.68" => (true, "strict".to_string()),
        _ => (false, "none".to_string()),
    };
    
    Ok(DnsStatus {
        protected,
        level,
        primary_dns: primary,
        secondary_dns: secondary,
    })
}

#[tauri::command]
fn set_dns(level: String) -> Result<DnsResult, String> {
    let adapter = get_active_adapter().ok_or("No active network adapter found")?;
    
    let (primary, secondary) = match level.as_str() {
        "basic" => ("94.140.14.14", "94.140.15.15"),
        "strict" => ("45.90.28.0", "45.90.30.0"),
        _ => return Err("Invalid protection level".to_string()),
    };
    
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!(
                "Set-DnsClientServerAddress -InterfaceAlias '{}' -ServerAddresses ('{}','{}')",
                adapter, primary, secondary
            )
        ])
        .output()
        .map_err(|e| e.to_string())?;
    
    if output.status.success() {
        Ok(DnsResult {
            success: true,
            message: format!("DNS set to {} ({} level)", primary, level),
        })
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

#[tauri::command]
fn reset_dns() -> Result<DnsResult, String> {
    let adapter = get_active_adapter().ok_or("No active network adapter found")?;
    
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            &format!("Set-DnsClientServerAddress -InterfaceAlias '{}' -ResetServerAddresses", adapter)
        ])
        .output()
        .map_err(|e| e.to_string())?;
    
    if output.status.success() {
        Ok(DnsResult {
            success: true,
            message: "DNS reset to default".to_string(),
        })
    } else {
        Err(String::from_utf8_lossy(&output.stderr).to_string())
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_process::init())
        .invoke_handler(tauri::generate_handler![
            get_dns_status,
            set_dns,
            reset_dns
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}