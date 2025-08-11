use tauri::{command, State};
use std::collections::HashMap;

use crate::modules::progress::{ProgressInfo, TaskStatus};
use crate::commands::file_commands::AppState;

/// 获取指定任务的进度信息
#[command]
pub async fn get_task_progress(
    task_id: String,
    state: State<'_, AppState>,
) -> Result<ProgressInfo, String> {
    if let Ok(tracker) = state.progress_tracker.lock() {
        tracker.get_progress(&task_id)
    } else {
        Err("无法访问进度追踪器".to_string())
    }
}

/// 获取所有任务的进度信息
#[command]
pub async fn get_all_tasks(
    state: State<'_, AppState>,
) -> Result<Vec<ProgressInfo>, String> {
    if let Ok(tracker) = state.progress_tracker.lock() {
        tracker.get_all_tasks()
    } else {
        Err("无法访问进度追踪器".to_string())
    }
}

/// 获取任务统计信息
#[command]
pub async fn get_task_statistics(
    state: State<'_, AppState>,
) -> Result<HashMap<String, usize>, String> {
    if let Ok(tracker) = state.progress_tracker.lock() {
        tracker.get_task_statistics()
    } else {
        Err("无法访问进度追踪器".to_string())
    }
}

/// 清理已完成的任务
#[command]
pub async fn cleanup_completed_tasks(
    state: State<'_, AppState>,
) -> Result<usize, String> {
    if let Ok(tracker) = state.progress_tracker.lock() {
        tracker.cleanup_completed_tasks()
    } else {
        Err("无法访问进度追踪器".to_string())
    }
}

/// 删除指定任务
#[command]
pub async fn remove_task(
    task_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if let Ok(tracker) = state.progress_tracker.lock() {
        tracker.remove_task(&task_id)
    } else {
        Err("无法访问进度追踪器".to_string())
    }
}

/// 检查任务是否正在运行
#[command]
pub async fn is_task_running(
    task_id: String,
    state: State<'_, AppState>,
) -> Result<bool, String> {
    if let Ok(tracker) = state.progress_tracker.lock() {
        if let Ok(progress) = tracker.get_progress(&task_id) {
            Ok(progress.status == TaskStatus::Running)
        } else {
            Ok(false)
        }
    } else {
        Err("无法访问进度追踪器".to_string())
    }
}

/// 获取正在运行的任务列表
#[command]
pub async fn get_running_tasks(
    state: State<'_, AppState>,
) -> Result<Vec<ProgressInfo>, String> {
    if let Ok(tracker) = state.progress_tracker.lock() {
        match tracker.get_all_tasks() {
            Ok(tasks) => {
                let running_tasks = tasks.into_iter()
                    .filter(|task| task.status == TaskStatus::Running)
                    .collect();
                Ok(running_tasks)
            }
            Err(e) => Err(e),
        }
    } else {
        Err("无法访问进度追踪器".to_string())
    }
}

/// 获取已完成的任务列表
#[command]
pub async fn get_completed_tasks(
    state: State<'_, AppState>,
) -> Result<Vec<ProgressInfo>, String> {
    if let Ok(tracker) = state.progress_tracker.lock() {
        match tracker.get_all_tasks() {
            Ok(tasks) => {
                let completed_tasks = tasks.into_iter()
                    .filter(|task| matches!(task.status, TaskStatus::Completed | TaskStatus::Failed | TaskStatus::Cancelled))
                    .collect();
                Ok(completed_tasks)
            }
            Err(e) => Err(e),
        }
    } else {
        Err("无法访问进度追踪器".to_string())
    }
}

/// 获取失败的任务列表
#[command]
pub async fn get_failed_tasks(
    state: State<'_, AppState>,
) -> Result<Vec<ProgressInfo>, String> {
    if let Ok(tracker) = state.progress_tracker.lock() {
        match tracker.get_all_tasks() {
            Ok(tasks) => {
                let failed_tasks = tasks.into_iter()
                    .filter(|task| task.status == TaskStatus::Failed)
                    .collect();
                Ok(failed_tasks)
            }
            Err(e) => Err(e),
        }
    } else {
        Err("无法访问进度追踪器".to_string())
    }
}

/// 暂停任务
#[command]
pub async fn pause_task(
    task_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if let Ok(tracker) = state.progress_tracker.lock() {
        tracker.pause_task(&task_id)
    } else {
        Err("无法访问进度追踪器".to_string())
    }
}

/// 恢复任务
#[command]
pub async fn resume_task(
    task_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if let Ok(tracker) = state.progress_tracker.lock() {
        tracker.resume_task(&task_id)
    } else {
        Err("无法访问进度追踪器".to_string())
    }
}

/// 取消任务
#[command]
pub async fn cancel_task(
    task_id: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if let Ok(tracker) = state.progress_tracker.lock() {
        tracker.cancel_task(&task_id)
    } else {
        Err("无法访问进度追踪器".to_string())
    }
}

/// 添加任务错误信息
#[command]
pub async fn add_task_error(
    task_id: String,
    error: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if let Ok(tracker) = state.progress_tracker.lock() {
        tracker.add_error(&task_id, &error)
    } else {
        Err("无法访问进度追踪器".to_string())
    }
}

/// 更新任务进度
#[command]
pub async fn update_task_progress(
    task_id: String,
    processed_files: usize,
    current_file: String,
    state: State<'_, AppState>,
) -> Result<(), String> {
    if let Ok(tracker) = state.progress_tracker.lock() {
        tracker.update_progress(&task_id, processed_files, &current_file)
    } else {
        Err("无法访问进度追踪器".to_string())
    }
}
