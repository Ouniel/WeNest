use std::path::PathBuf;
use tauri::{command, State};
use serde::{Deserialize, Serialize};

use crate::modules::config::{ConfigManager, AppConfig, ConfigSummary};
use crate::modules::file_scanner::ScanConfig;
use crate::modules::file_organizer::OrganizeConfig;

// 配置管理状态
pub struct ConfigState {
    pub config_manager: std::sync::Mutex<ConfigManager>,
}

impl ConfigState {
    pub fn new() -> Result<Self, String> {
        let config_manager = ConfigManager::new()
            .map_err(|e| format!("初始化配置管理器失败: {}", e))?;
        
        Ok(Self {
            config_manager: std::sync::Mutex::new(config_manager),
        })
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ConfigResponse {
    pub success: bool,
    pub message: String,
    pub config: Option<AppConfig>,
}

/// 获取当前配置
#[command]
pub async fn get_config(state: State<'_, ConfigState>) -> Result<ConfigResponse, String> {
    if let Ok(config_manager) = state.config_manager.lock() {
        Ok(ConfigResponse {
            success: true,
            message: "获取配置成功".to_string(),
            config: Some(config_manager.get_config().clone()),
        })
    } else {
        Ok(ConfigResponse {
            success: false,
            message: "无法访问配置管理器".to_string(),
            config: None,
        })
    }
}

/// 更新扫描配置
#[command]
pub async fn update_scan_config(
    scan_config: ScanConfig,
    state: State<'_, ConfigState>,
) -> Result<ConfigResponse, String> {
    if let Ok(mut config_manager) = state.config_manager.lock() {
        match config_manager.update_scan_config(scan_config) {
            Ok(_) => Ok(ConfigResponse {
                success: true,
                message: "扫描配置更新成功".to_string(),
                config: Some(config_manager.get_config().clone()),
            }),
            Err(e) => Ok(ConfigResponse {
                success: false,
                message: format!("更新扫描配置失败: {}", e),
                config: None,
            }),
        }
    } else {
        Ok(ConfigResponse {
            success: false,
            message: "无法访问配置管理器".to_string(),
            config: None,
        })
    }
}

/// 更新整理配置
#[command]
pub async fn update_organize_config(
    organize_config: OrganizeConfig,
    state: State<'_, ConfigState>,
) -> Result<ConfigResponse, String> {
    if let Ok(mut config_manager) = state.config_manager.lock() {
        match config_manager.update_organize_config(organize_config) {
            Ok(_) => Ok(ConfigResponse {
                success: true,
                message: "整理配置更新成功".to_string(),
                config: Some(config_manager.get_config().clone()),
            }),
            Err(e) => Ok(ConfigResponse {
                success: false,
                message: format!("更新整理配置失败: {}", e),
                config: None,
            }),
        }
    } else {
        Ok(ConfigResponse {
            success: false,
            message: "无法访问配置管理器".to_string(),
            config: None,
        })
    }
}

/// 保存配置
#[command]
pub async fn save_config(state: State<'_, ConfigState>) -> Result<ConfigResponse, String> {
    if let Ok(config_manager) = state.config_manager.lock() {
        match config_manager.save_config() {
            Ok(_) => Ok(ConfigResponse {
                success: true,
                message: "配置保存成功".to_string(),
                config: Some(config_manager.get_config().clone()),
            }),
            Err(e) => Ok(ConfigResponse {
                success: false,
                message: format!("保存配置失败: {}", e),
                config: None,
            }),
        }
    } else {
        Ok(ConfigResponse {
            success: false,
            message: "无法访问配置管理器".to_string(),
            config: None,
        })
    }
}

/// 重置配置为默认值
#[command]
pub async fn reset_config(state: State<'_, ConfigState>) -> Result<ConfigResponse, String> {
    if let Ok(mut config_manager) = state.config_manager.lock() {
        match config_manager.reset_to_default() {
            Ok(_) => Ok(ConfigResponse {
                success: true,
                message: "配置已重置为默认值".to_string(),
                config: Some(config_manager.get_config().clone()),
            }),
            Err(e) => Ok(ConfigResponse {
                success: false,
                message: format!("重置配置失败: {}", e),
                config: None,
            }),
        }
    } else {
        Ok(ConfigResponse {
            success: false,
            message: "无法访问配置管理器".to_string(),
            config: None,
        })
    }
}

/// 添加最近使用的源路径
#[command]
pub async fn add_recent_source_path(
    path: String,
    state: State<'_, ConfigState>,
) -> Result<ConfigResponse, String> {
    if let Ok(mut config_manager) = state.config_manager.lock() {
        let path_buf = PathBuf::from(path);
        match config_manager.add_recent_source_path(path_buf) {
            Ok(_) => Ok(ConfigResponse {
                success: true,
                message: "源路径已添加到最近使用列表".to_string(),
                config: Some(config_manager.get_config().clone()),
            }),
            Err(e) => Ok(ConfigResponse {
                success: false,
                message: format!("添加源路径失败: {}", e),
                config: None,
            }),
        }
    } else {
        Ok(ConfigResponse {
            success: false,
            message: "无法访问配置管理器".to_string(),
            config: None,
        })
    }
}

/// 添加最近使用的目标路径
#[command]
pub async fn add_recent_target_path(
    path: String,
    state: State<'_, ConfigState>,
) -> Result<ConfigResponse, String> {
    if let Ok(mut config_manager) = state.config_manager.lock() {
        let path_buf = PathBuf::from(path);
        match config_manager.add_recent_target_path(path_buf) {
            Ok(_) => Ok(ConfigResponse {
                success: true,
                message: "目标路径已添加到最近使用列表".to_string(),
                config: Some(config_manager.get_config().clone()),
            }),
            Err(e) => Ok(ConfigResponse {
                success: false,
                message: format!("添加目标路径失败: {}", e),
                config: None,
            }),
        }
    } else {
        Ok(ConfigResponse {
            success: false,
            message: "无法访问配置管理器".to_string(),
            config: None,
        })
    }
}

/// 获取最近使用的源路径列表
#[command]
pub async fn get_recent_source_paths(
    state: State<'_, ConfigState>,
) -> Result<Vec<String>, String> {
    if let Ok(config_manager) = state.config_manager.lock() {
        let paths = config_manager.get_recent_source_paths()
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect();
        Ok(paths)
    } else {
        Err("无法访问配置管理器".to_string())
    }
}

/// 获取最近使用的目标路径列表
#[command]
pub async fn get_recent_target_paths(
    state: State<'_, ConfigState>,
) -> Result<Vec<String>, String> {
    if let Ok(config_manager) = state.config_manager.lock() {
        let paths = config_manager.get_recent_target_paths()
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect();
        Ok(paths)
    } else {
        Err("无法访问配置管理器".to_string())
    }
}

/// 获取配置摘要
#[command]
pub async fn get_config_summary(
    state: State<'_, ConfigState>,
) -> Result<ConfigSummary, String> {
    if let Ok(config_manager) = state.config_manager.lock() {
        Ok(config_manager.get_config_summary())
    } else {
        Err("无法访问配置管理器".to_string())
    }
}

/// 验证配置
#[command]
pub async fn validate_config(
    state: State<'_, ConfigState>,
) -> Result<Vec<String>, String> {
    if let Ok(config_manager) = state.config_manager.lock() {
        config_manager.validate_config()
            .map_err(|e| format!("验证配置失败: {}", e))
    } else {
        Err("无法访问配置管理器".to_string())
    }
}

/// 导出配置
#[command]
pub async fn export_config(
    export_path: String,
    state: State<'_, ConfigState>,
) -> Result<ConfigResponse, String> {
    if let Ok(config_manager) = state.config_manager.lock() {
        let path_buf = PathBuf::from(export_path);
        match config_manager.export_config(&path_buf) {
            Ok(_) => Ok(ConfigResponse {
                success: true,
                message: format!("配置已导出到: {}", path_buf.display()),
                config: Some(config_manager.get_config().clone()),
            }),
            Err(e) => Ok(ConfigResponse {
                success: false,
                message: format!("导出配置失败: {}", e),
                config: None,
            }),
        }
    } else {
        Ok(ConfigResponse {
            success: false,
            message: "无法访问配置管理器".to_string(),
            config: None,
        })
    }
}

/// 导入配置
#[command]
pub async fn import_config(
    import_path: String,
    state: State<'_, ConfigState>,
) -> Result<ConfigResponse, String> {
    if let Ok(mut config_manager) = state.config_manager.lock() {
        let path_buf = PathBuf::from(import_path);
        match config_manager.import_config(&path_buf) {
            Ok(_) => Ok(ConfigResponse {
                success: true,
                message: format!("配置已从 {} 导入", path_buf.display()),
                config: Some(config_manager.get_config().clone()),
            }),
            Err(e) => Ok(ConfigResponse {
                success: false,
                message: format!("导入配置失败: {}", e),
                config: None,
            }),
        }
    } else {
        Ok(ConfigResponse {
            success: false,
            message: "无法访问配置管理器".to_string(),
            config: None,
        })
    }
}

/// 获取默认配置
#[command]
pub async fn get_default_config() -> Result<AppConfig, String> {
    Ok(AppConfig::default())
}

/// 检查配置文件是否存在
#[command]
pub async fn config_file_exists() -> Result<bool, String> {
    match ConfigManager::new() {
        Ok(_) => Ok(true),
        Err(_) => Ok(false),
    }
}