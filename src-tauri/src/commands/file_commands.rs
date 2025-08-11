use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex};
use tauri::{command, State, Window, Emitter, Manager};
use serde::{Deserialize, Serialize};

use crate::modules::file_scanner::{FileScanner, ScanConfig, FileInfo};
use crate::modules::file_organizer::{FileOrganizer, OrganizeConfig};
use crate::modules::progress::ProgressTracker;

// 全局状态管理
pub struct AppState {
    pub progress_tracker: Arc<Mutex<ProgressTracker>>,
    pub current_files: Arc<Mutex<Vec<FileInfo>>>,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            progress_tracker: Arc::new(Mutex::new(ProgressTracker::new())),
            current_files: Arc::new(Mutex::new(Vec::new())),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScanRequest {
    pub source_path: String,
    pub config: ScanConfig,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ScanResponse {
    pub success: bool,
    pub message: String,
    pub files: Vec<FileInfo>,
    pub statistics: std::collections::HashMap<String, usize>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OrganizeRequest {
    pub target_path: String,
    pub config: OrganizeConfig,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct OrganizeResponse {
    pub success: bool,
    pub message: String,
    pub task_id: String,
}

/// 选择文件夹
#[command]
pub async fn select_folder(title: Option<String>) -> Result<String, String> {
    // 使用 rfd 库来显示文件夹选择对话框
    let folder = rfd::FileDialog::new()
        .set_title(&title.unwrap_or_else(|| "选择文件夹".to_string()))
        .pick_folder();
    
    match folder {
        Some(path) => {
            let path_str = path.to_string_lossy().to_string();
            println!("用户选择了文件夹: {}", path_str);
            Ok(path_str)
        }
        None => {
            println!("用户取消了文件夹选择");
            Ok("".to_string())
        }
    }
}

/// 扫描指定目录下的文件
#[command]
pub async fn scan_files(
    request: ScanRequest,
    state: State<'_, AppState>,
    window: Window,
) -> Result<ScanResponse, String> {
    let source_path = PathBuf::from(&request.source_path);
    
    // 验证路径有效性
    if !source_path.exists() {
        return Ok(ScanResponse {
            success: false,
            message: format!("指定的路径不存在: {}", request.source_path),
            files: Vec::new(),
            statistics: std::collections::HashMap::new(),
        });
    }

    if !source_path.is_dir() {
        return Ok(ScanResponse {
            success: false,
            message: format!("指定的路径不是目录: {}", request.source_path),
            files: Vec::new(),
            statistics: std::collections::HashMap::new(),
        });
    }

    // 创建文件扫描器
    let scanner = FileScanner::new(request.config);
    
    // 发送扫描开始事件
    let _ = window.emit("scan_started", &request.source_path);

    match scanner.scan_directory(&source_path) {
        Ok(files) => {
            let statistics = scanner.get_file_statistics(&files);
            
            // 保存扫描结果到全局状态
            if let Ok(mut current_files) = state.current_files.lock() {
                *current_files = files.clone();
            }

            // 发送扫描完成事件
            let _ = window.emit("scan_completed", &files.len());

            Ok(ScanResponse {
                success: true,
                message: format!("成功扫描到 {} 个文件", files.len()),
                files,
                statistics,
            })
        }
        Err(e) => {
            let error_msg = format!("扫描文件失败: {}", e);
            let _ = window.emit("scan_error", &error_msg);
            
            Ok(ScanResponse {
                success: false,
                message: error_msg,
                files: Vec::new(),
                statistics: std::collections::HashMap::new(),
            })
        }
    }
}

/// 开始整理文件
#[command]
pub async fn organize_files(
    request: OrganizeRequest,
    state: State<'_, AppState>,
    window: Window,
) -> Result<OrganizeResponse, String> {
    // 获取当前扫描的文件列表
    let files = {
        if let Ok(current_files) = state.current_files.lock() {
            current_files.clone()
        } else {
            return Ok(OrganizeResponse {
                success: false,
                message: "无法获取文件列表，请先扫描文件".to_string(),
                task_id: String::new(),
            });
        }
    };

    if files.is_empty() {
        return Ok(OrganizeResponse {
            success: false,
            message: "没有文件需要整理，请先扫描文件".to_string(),
            task_id: String::new(),
        });
    }

    // 创建进度追踪任务
    let task_id = {
        if let Ok(tracker) = state.progress_tracker.lock() {
            tracker.create_task(files.len())
        } else {
            return Ok(OrganizeResponse {
                success: false,
                message: "无法创建进度追踪任务".to_string(),
                task_id: String::new(),
            });
        }
    };

    // 更新整理配置的目标目录
    let mut organize_config = request.config;
    organize_config.target_directory = PathBuf::from(&request.target_path);

    // 启动异步整理任务
    let window_clone = window.clone();
    let progress_tracker = state.progress_tracker.clone();
    let task_id_clone = task_id.clone();
    
    tokio::spawn(async move {
        // 开始任务
        if let Ok(tracker) = progress_tracker.lock() {
            let _ = tracker.start_task(&task_id_clone);
        }

        // 创建文件整理器
        let organizer = FileOrganizer::new(organize_config);

        // 执行文件整理（暂时不使用进度回调，避免生命周期问题）
        // 执行文件整理，传入AppHandle和任务ID以支持事件发送
        match organizer.organize_files(
            files, 
            Some(window_clone.app_handle().clone()), 
            Some(task_id_clone.clone()), 
            None
        ).await {
            Ok(result) => {
                // 完成任务
                if let Ok(tracker) = progress_tracker.lock() {
                    let _ = tracker.complete_task(&task_id_clone);
                }
                
                // 发送完成事件
                let _ = window_clone.emit("organize_completed", &result);
            }
            Err(e) => {
                // 标记任务失败
                if let Ok(tracker) = progress_tracker.lock() {
                    let _ = tracker.fail_task(&task_id_clone, &e.to_string());
                }
                
                // 发送错误事件
                let _ = window_clone.emit("organize_error", &e.to_string());
            }
        }
    });

    Ok(OrganizeResponse {
        success: true,
        message: "文件整理任务已开始".to_string(),
        task_id,
    })
}

/// 获取当前扫描的文件列表
#[command]
pub async fn get_scanned_files(state: State<'_, AppState>) -> Result<Vec<FileInfo>, String> {
    if let Ok(current_files) = state.current_files.lock() {
        Ok(current_files.clone())
    } else {
        Err("无法获取文件列表".to_string())
    }
}

/// 清空当前文件列表
#[command]
pub async fn clear_scanned_files(state: State<'_, AppState>) -> Result<(), String> {
    if let Ok(mut current_files) = state.current_files.lock() {
        current_files.clear();
        Ok(())
    } else {
        Err("无法清空文件列表".to_string())
    }
}

/// 验证路径有效性
#[command]
pub async fn validate_path(path: String) -> Result<bool, String> {
    let path_buf = PathBuf::from(&path);
    Ok(path_buf.exists() && path_buf.is_dir())
}

/// 获取路径信息
#[command]
pub async fn get_path_info(path: String) -> Result<PathInfo, String> {
    let path_buf = PathBuf::from(&path);
    
    if !path_buf.exists() {
        return Err("路径不存在".to_string());
    }

    let metadata = std::fs::metadata(&path_buf)
        .map_err(|e| format!("无法获取路径信息: {}", e))?;

    Ok(PathInfo {
        path: path,
        exists: true,
        is_directory: metadata.is_dir(),
        is_file: metadata.is_file(),
        size: if metadata.is_file() { Some(metadata.len()) } else { None },
        readable: true, // 简化处理，实际应该检查权限
        writable: true, // 简化处理，实际应该检查权限
    })
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PathInfo {
    pub path: String,
    pub exists: bool,
    pub is_directory: bool,
    pub is_file: bool,
    pub size: Option<u64>,
    pub readable: bool,
    pub writable: bool,
}

/// 取消正在进行的整理任务
#[command]
pub async fn cancel_organize_task(
    task_id: String,
    state: State<'_, AppState>,
    window: Window,
) -> Result<(), String> {
    if let Ok(tracker) = state.progress_tracker.lock() {
        tracker.cancel_task(&task_id)?;
        let _ = window.emit("organize_cancelled", &task_id);
        Ok(())
    } else {
        Err("无法访问进度追踪器".to_string())
    }
}

/// 暂停整理任务
#[command]
pub async fn pause_organize_task(
    task_id: String,
    state: State<'_, AppState>,
    window: Window,
) -> Result<(), String> {
    if let Ok(tracker) = state.progress_tracker.lock() {
        tracker.pause_task(&task_id)?;
        let _ = window.emit("organize_paused", &task_id);
        Ok(())
    } else {
        Err("无法访问进度追踪器".to_string())
    }
}

/// 恢复整理任务
/// 恢复整理任务
#[command]
pub async fn resume_organize_task(
    task_id: String,
    state: State<'_, AppState>,
    window: Window,
) -> Result<(), String> {
    if let Ok(tracker) = state.progress_tracker.lock() {
        tracker.resume_task(&task_id)?;
        let _ = window.emit("organize_resumed", &task_id);
        Ok(())
    } else {
        Err("无法访问进度追踪器".to_string())
    }
}

/// 打开文件夹
#[command]
pub async fn open_folder(path: String) -> Result<(), String> {
    let path_buf = PathBuf::from(&path);
    
    if !path_buf.exists() {
        return Err("指定的路径不存在".to_string());
    }
    
    if !path_buf.is_dir() {
        return Err("指定的路径不是文件夹".to_string());
    }

    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("无法打开文件夹: {}", e))?;
    }

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("无法打开文件夹: {}", e))?;
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(&path)
            .spawn()
            .map_err(|e| format!("无法打开文件夹: {}", e))?;
    }

    Ok(())
}
