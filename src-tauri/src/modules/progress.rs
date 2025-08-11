use std::sync::{Arc, Mutex};
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use chrono::{DateTime, Utc};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgressInfo {
    pub task_id: String,
    pub total_files: usize,
    pub processed_files: usize,
    pub current_file: String,
    pub progress_percentage: f64,
    pub start_time: DateTime<Utc>,
    pub estimated_remaining: Option<u64>, // 预计剩余时间（秒）
    pub status: TaskStatus,
    pub errors: Vec<String>,
    pub processing_speed: f64, // 文件处理速度（文件/秒）
    pub total_size_processed: u64, // 已处理文件总大小（字节）
    pub failed_files: usize,
    pub skipped_files: usize,
    pub current_phase: String, // 当前处理阶段
    pub files_by_type: HashMap<String, usize>, // 按文件类型统计
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DetailedStats {
    pub files_by_type: HashMap<String, usize>,
    pub size_by_type: HashMap<String, u64>,
    pub processing_speed: f64,
    pub average_file_size: u64,
    pub largest_file: Option<String>,
    pub smallest_file: Option<String>,
    pub duplicate_files_found: usize,
    pub duplicate_files_handled: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum TaskStatus {
    Pending,    // 等待开始
    Running,    // 正在运行
    Paused,     // 已暂停
    Completed,  // 已完成
    Failed,     // 失败
    Cancelled,  // 已取消
}

pub struct ProgressTracker {
    tasks: Arc<Mutex<HashMap<String, ProgressInfo>>>,
}

impl ProgressTracker {
    pub fn new() -> Self {
        Self {
            tasks: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// 创建新的进度追踪任务
    pub fn create_task(&self, total_files: usize) -> String {
        let task_id = Uuid::new_v4().to_string();
        let progress_info = ProgressInfo {
            task_id: task_id.clone(),
            total_files,
            processed_files: 0,
            current_file: String::new(),
            progress_percentage: 0.0,
            start_time: Utc::now(),
            estimated_remaining: None,
            status: TaskStatus::Pending,
            errors: Vec::new(),
            processing_speed: 0.0,
            total_size_processed: 0,
            failed_files: 0,
            skipped_files: 0,
            current_phase: "准备中".to_string(),
            files_by_type: HashMap::new(),
        };

        if let Ok(mut tasks) = self.tasks.lock() {
            tasks.insert(task_id.clone(), progress_info);
        }

        task_id
    }

    /// 开始任务
    pub fn start_task(&self, task_id: &str) -> Result<(), String> {
        if let Ok(mut tasks) = self.tasks.lock() {
            if let Some(task) = tasks.get_mut(task_id) {
                task.status = TaskStatus::Running;
                task.start_time = Utc::now();
                Ok(())
            } else {
                Err(format!("任务不存在: {}", task_id))
            }
        } else {
            Err("无法获取任务锁".to_string())
        }
    }

    /// 更新任务进度
    pub fn update_progress(
        &self,
        task_id: &str,
        processed_files: usize,
        current_file: &str,
    ) -> Result<(), String> {
        if let Ok(mut tasks) = self.tasks.lock() {
            if let Some(task) = tasks.get_mut(task_id) {
                task.processed_files = processed_files;
                task.current_file = current_file.to_string();
                task.progress_percentage = if task.total_files > 0 {
                    (processed_files as f64 / task.total_files as f64) * 100.0
                } else {
                    0.0
                };

                // 计算预计剩余时间
                if processed_files > 0 && task.status == TaskStatus::Running {
                    let elapsed = Utc::now().timestamp() - task.start_time.timestamp();
                    let avg_time_per_file = elapsed as f64 / processed_files as f64;
                    let remaining_files = task.total_files.saturating_sub(processed_files);
                    task.estimated_remaining = Some((avg_time_per_file * remaining_files as f64) as u64);
                }

                Ok(())
            } else {
                Err(format!("任务不存在: {}", task_id))
            }
        } else {
            Err("无法获取任务锁".to_string())
        }
    }

    /// 添加错误信息
    pub fn add_error(&self, task_id: &str, error: &str) -> Result<(), String> {
        if let Ok(mut tasks) = self.tasks.lock() {
            if let Some(task) = tasks.get_mut(task_id) {
                task.errors.push(error.to_string());
                Ok(())
            } else {
                Err(format!("任务不存在: {}", task_id))
            }
        } else {
            Err("无法获取任务锁".to_string())
        }
    }

    /// 暂停任务
    pub fn pause_task(&self, task_id: &str) -> Result<(), String> {
        if let Ok(mut tasks) = self.tasks.lock() {
            if let Some(task) = tasks.get_mut(task_id) {
                if task.status == TaskStatus::Running {
                    task.status = TaskStatus::Paused;
                    Ok(())
                } else {
                    Err("只能暂停正在运行的任务".to_string())
                }
            } else {
                Err(format!("任务不存在: {}", task_id))
            }
        } else {
            Err("无法获取任务锁".to_string())
        }
    }

    /// 恢复任务
    pub fn resume_task(&self, task_id: &str) -> Result<(), String> {
        if let Ok(mut tasks) = self.tasks.lock() {
            if let Some(task) = tasks.get_mut(task_id) {
                if task.status == TaskStatus::Paused {
                    task.status = TaskStatus::Running;
                    Ok(())
                } else {
                    Err("只能恢复已暂停的任务".to_string())
                }
            } else {
                Err(format!("任务不存在: {}", task_id))
            }
        } else {
            Err("无法获取任务锁".to_string())
        }
    }

    /// 取消任务
    pub fn cancel_task(&self, task_id: &str) -> Result<(), String> {
        if let Ok(mut tasks) = self.tasks.lock() {
            if let Some(task) = tasks.get_mut(task_id) {
                task.status = TaskStatus::Cancelled;
                Ok(())
            } else {
                Err(format!("任务不存在: {}", task_id))
            }
        } else {
            Err("无法获取任务锁".to_string())
        }
    }

    /// 完成任务
    pub fn complete_task(&self, task_id: &str) -> Result<(), String> {
        if let Ok(mut tasks) = self.tasks.lock() {
            if let Some(task) = tasks.get_mut(task_id) {
                task.status = TaskStatus::Completed;
                task.progress_percentage = 100.0;
                task.estimated_remaining = Some(0);
                Ok(())
            } else {
                Err(format!("任务不存在: {}", task_id))
            }
        } else {
            Err("无法获取任务锁".to_string())
        }
    }

    /// 标记任务失败
    pub fn fail_task(&self, task_id: &str, error: &str) -> Result<(), String> {
        if let Ok(mut tasks) = self.tasks.lock() {
            if let Some(task) = tasks.get_mut(task_id) {
                task.status = TaskStatus::Failed;
                task.errors.push(error.to_string());
                Ok(())
            } else {
                Err(format!("任务不存在: {}", task_id))
            }
        } else {
            Err("无法获取任务锁".to_string())
        }
    }

    /// 获取任务进度信息
    pub fn get_progress(&self, task_id: &str) -> Result<ProgressInfo, String> {
        if let Ok(tasks) = self.tasks.lock() {
            if let Some(task) = tasks.get(task_id) {
                Ok(task.clone())
            } else {
                Err(format!("任务不存在: {}", task_id))
            }
        } else {
            Err("无法获取任务锁".to_string())
        }
    }

    /// 获取所有任务
    pub fn get_all_tasks(&self) -> Result<Vec<ProgressInfo>, String> {
        if let Ok(tasks) = self.tasks.lock() {
            Ok(tasks.values().cloned().collect())
        } else {
            Err("无法获取任务锁".to_string())
        }
    }

    /// 清理已完成的任务
    pub fn cleanup_completed_tasks(&self) -> Result<usize, String> {
        if let Ok(mut tasks) = self.tasks.lock() {
            let initial_count = tasks.len();
            tasks.retain(|_, task| {
                !matches!(task.status, TaskStatus::Completed | TaskStatus::Failed | TaskStatus::Cancelled)
            });
            Ok(initial_count - tasks.len())
        } else {
            Err("无法获取任务锁".to_string())
        }
    }

    /// 删除指定任务
    pub fn remove_task(&self, task_id: &str) -> Result<(), String> {
        if let Ok(mut tasks) = self.tasks.lock() {
            if tasks.remove(task_id).is_some() {
                Ok(())
            } else {
                Err(format!("任务不存在: {}", task_id))
            }
        } else {
            Err("无法获取任务锁".to_string())
        }
    }

    /// 检查任务是否应该继续运行
    pub fn should_continue(&self, task_id: &str) -> bool {
        if let Ok(tasks) = self.tasks.lock() {
            if let Some(task) = tasks.get(task_id) {
                matches!(task.status, TaskStatus::Running)
            } else {
                false
            }
        } else {
            false
        }
    }

    /// 获取任务统计信息
    pub fn get_task_statistics(&self) -> Result<HashMap<String, usize>, String> {
        if let Ok(tasks) = self.tasks.lock() {
            let mut stats = HashMap::new();
            
            for task in tasks.values() {
                let status_key = match task.status {
                    TaskStatus::Pending => "pending",
                    TaskStatus::Running => "running",
                    TaskStatus::Paused => "paused",
                    TaskStatus::Completed => "completed",
                    TaskStatus::Failed => "failed",
                    TaskStatus::Cancelled => "cancelled",
                };
                
                *stats.entry(status_key.to_string()).or_insert(0) += 1;
            }
            
            stats.insert("total".to_string(), tasks.len());
            Ok(stats)
        } else {
            Err("无法获取任务锁".to_string())
        }
    }
}

impl Default for ProgressTracker {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::Duration;

    #[test]
    fn test_create_and_get_task() {
        let tracker = ProgressTracker::new();
        let task_id = tracker.create_task(100);
        
        let progress = tracker.get_progress(&task_id).unwrap();
        assert_eq!(progress.total_files, 100);
        assert_eq!(progress.processed_files, 0);
        assert_eq!(progress.status, TaskStatus::Pending);
    }

    #[test]
    fn test_task_lifecycle() {
        let tracker = ProgressTracker::new();
        let task_id = tracker.create_task(10);
        
        // 开始任务
        tracker.start_task(&task_id).unwrap();
        let progress = tracker.get_progress(&task_id).unwrap();
        assert_eq!(progress.status, TaskStatus::Running);
        
        // 更新进度
        tracker.update_progress(&task_id, 5, "test.jpg").unwrap();
        let progress = tracker.get_progress(&task_id).unwrap();
        assert_eq!(progress.processed_files, 5);
        assert_eq!(progress.progress_percentage, 50.0);
        
        // 完成任务
        tracker.complete_task(&task_id).unwrap();
        let progress = tracker.get_progress(&task_id).unwrap();
        assert_eq!(progress.status, TaskStatus::Completed);
        assert_eq!(progress.progress_percentage, 100.0);
    }

    #[test]
    fn test_pause_and_resume() {
        let tracker = ProgressTracker::new();
        let task_id = tracker.create_task(10);
        
        tracker.start_task(&task_id).unwrap();
        tracker.pause_task(&task_id).unwrap();
        
        let progress = tracker.get_progress(&task_id).unwrap();
        assert_eq!(progress.status, TaskStatus::Paused);
        
        tracker.resume_task(&task_id).unwrap();
        let progress = tracker.get_progress(&task_id).unwrap();
        assert_eq!(progress.status, TaskStatus::Running);
    }

    #[test]
    fn test_error_handling() {
        let tracker = ProgressTracker::new();
        let task_id = tracker.create_task(10);
        
        tracker.add_error(&task_id, "测试错误").unwrap();
        let progress = tracker.get_progress(&task_id).unwrap();
        assert_eq!(progress.errors.len(), 1);
        assert_eq!(progress.errors[0], "测试错误");
    }

    #[test]
    fn test_task_statistics() {
        let tracker = ProgressTracker::new();
        
        let task1 = tracker.create_task(10);
        let task2 = tracker.create_task(20);
        
        tracker.start_task(&task1).unwrap();
        tracker.complete_task(&task2).unwrap();
        
        let stats = tracker.get_task_statistics().unwrap();
        assert_eq!(stats.get("total"), Some(&2));
        assert_eq!(stats.get("running"), Some(&1));
        assert_eq!(stats.get("completed"), Some(&1));
    }
}