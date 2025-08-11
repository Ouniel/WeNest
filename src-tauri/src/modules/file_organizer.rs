use std::path::{Path, PathBuf};
use std::fs;
use std::collections::HashMap;
use serde::{Deserialize, Serialize};
use anyhow::{Result, anyhow};
use chrono::{DateTime, Utc};
use tauri::{AppHandle, Emitter};

use super::file_scanner::{FileInfo, FileType};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum OrganizeMode {
    Merge,      // 合并到单个文件夹
    Categorize, // 按类型分类
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrganizeConfig {
    pub mode: OrganizeMode,
    pub target_directory: PathBuf,
    pub create_subdirs: bool,
    pub handle_duplicates: DuplicateHandling,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum DuplicateHandling {
    Skip,      // 跳过重复文件
    Rename,    // 重命名文件
    Overwrite, // 覆盖文件
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrganizeResult {
    pub total_files: usize,
    pub processed_files: usize,
    pub failed_files: usize,
    pub skipped_files: usize,
    pub total_size: u64,
    pub processed_size: u64,
    pub start_time: DateTime<Utc>,
    pub end_time: Option<DateTime<Utc>>,
    pub errors: Vec<OrganizeError>,
    pub file_type_stats: HashMap<String, usize>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OrganizeError {
    pub file_path: PathBuf,
    pub error_message: String,
    pub error_type: ErrorType,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ErrorType {
    FileNotFound,
    PermissionDenied,
    DiskFull,
    InvalidPath,
    Other,
}

pub struct FileOrganizer {
    config: OrganizeConfig,
}

impl FileOrganizer {
    pub fn new(config: OrganizeConfig) -> Self {
        Self { config }
    }

    /// 整理文件列表
    /// 整理文件列表
    pub async fn organize_files(
        &self,
        files: Vec<FileInfo>,
        app_handle: Option<AppHandle>,
        task_id: Option<String>,
        progress_callback: Option<Box<dyn Fn(usize, usize, &str) + Send + Sync>>,
    ) -> Result<OrganizeResult> {
        let mut result = OrganizeResult {
            total_files: files.len(),
            processed_files: 0,
            failed_files: 0,
            skipped_files: 0,
            total_size: files.iter().map(|f| f.size).sum(),
            processed_size: 0,
            start_time: Utc::now(),
            end_time: None,
            errors: Vec::new(),
            file_type_stats: HashMap::new(),
        };

        // 确保目标目录存在
        self.ensure_target_directory_exists()?;

        // 根据模式创建子目录
        if self.config.mode == OrganizeMode::Categorize && self.config.create_subdirs {
            self.create_category_directories(&files)?;
        }

        // 处理每个文件
        // 处理每个文件
        for (index, file_info) in files.iter().enumerate() {
            if let Some(ref callback) = progress_callback {
                callback(index + 1, files.len(), &file_info.name);
            }

            // 发送进度更新事件
            if let (Some(ref app), Some(ref task_id)) = (&app_handle, &task_id) {
                let progress_percentage = ((index as f64 / files.len() as f64) * 100.0) as u32;
                let progress_data = serde_json::json!({
                    "task_id": task_id,
                    "progress_percentage": progress_percentage,
                    "current_file": file_info.name,
                    "processed_files": result.processed_files,
                    "failed_files": result.failed_files,
                    "skipped_files": result.skipped_files,
                    "total_size_processed": result.processed_size,
                    "files_by_type": result.file_type_stats,
                    "current_phase": "正在整理文件",
                    "processing_speed": if index > 0 {
                        let elapsed = Utc::now().signed_duration_since(result.start_time);
                        (result.processed_files as f64 / elapsed.num_seconds() as f64).max(0.0)
                    } else { 0.0 },
                    "estimated_remaining": if index > 0 && result.processed_files > 0 {
                        let elapsed = Utc::now().signed_duration_since(result.start_time);
                        let avg_time_per_file = elapsed.num_seconds() as f64 / result.processed_files as f64;
                        ((files.len() - index) as f64 * avg_time_per_file) as u64
                    } else { 0 }
                });

                let _ = app.emit("progress-update", progress_data);
            }

            match self.process_single_file(file_info).await {
                Ok(processed_size) => {
                    result.processed_files += 1;
                    result.processed_size += processed_size;
                    
                    // 更新文件类型统计
                    let type_name = self.get_file_type_name(&file_info.file_type);
                    *result.file_type_stats.entry(type_name).or_insert(0) += 1;
                }
                Err(e) => {
                    result.failed_files += 1;
                    let error_msg = e.to_string();
                    result.errors.push(OrganizeError {
                        file_path: file_info.path.clone(),
                        error_message: error_msg.clone(),
                        error_type: self.classify_error(&e),
                    });

                    // 发送错误事件
                    if let (Some(ref app), Some(ref task_id)) = (&app_handle, &task_id) {
                        let error_data = serde_json::json!({
                            "task_id": task_id,
                            "error_message": format!("处理文件 {} 失败: {}", file_info.name, error_msg),
                            "file_path": file_info.path
                        });
                        let _ = app.emit("processing-error", error_data);
                    }
                }
            }
        }

        // 发送完成事件
        if let (Some(ref app), Some(ref task_id)) = (&app_handle, &task_id) {
            let complete_data = serde_json::json!({
                "task_id": task_id,
                "total_files": result.total_files,
                "processed_files": result.processed_files,
                "failed_files": result.failed_files,
                "skipped_files": result.skipped_files,
                "total_size_processed": result.processed_size,
                "files_by_type": result.file_type_stats,
                "errors": result.errors.iter().map(|e| e.error_message.clone()).collect::<Vec<_>>()
            });
            let _ = app.emit("processing-complete", complete_data);
        }

        result.end_time = Some(Utc::now());
        Ok(result)
    }

    /// 处理单个文件
    async fn process_single_file(&self, file_info: &FileInfo) -> Result<u64> {
        let target_path = self.get_target_path(file_info)?;
        
        // 检查目标文件是否已存在
        if target_path.exists() {
            match self.config.handle_duplicates {
                DuplicateHandling::Skip => {
                    return Ok(0); // 跳过文件
                }
                DuplicateHandling::Rename => {
                    let renamed_path = self.generate_unique_filename(&target_path)?;
                    self.copy_file(&file_info.path, &renamed_path).await?;
                    return Ok(file_info.size);
                }
                DuplicateHandling::Overwrite => {
                    // 继续执行复制操作
                }
            }
        }

        // 确保目标目录存在
        if let Some(parent) = target_path.parent() {
            fs::create_dir_all(parent)?;
        }

        self.copy_file(&file_info.path, &target_path).await?;
        Ok(file_info.size)
    }

    /// 异步复制文件
    async fn copy_file(&self, source: &Path, target: &Path) -> Result<()> {
        let source = source.to_path_buf();
        let target = target.to_path_buf();
        
        tokio::task::spawn_blocking(move || {
            fs::copy(&source, &target)?;
            Ok::<(), anyhow::Error>(())
        }).await??;
        
        Ok(())
    }

    /// 获取目标文件路径
    fn get_target_path(&self, file_info: &FileInfo) -> Result<PathBuf> {
        let mut target_path = self.config.target_directory.clone();

        match self.config.mode {
            OrganizeMode::Merge => {
                // 合并模式：直接放在目标目录下
                target_path.push(&file_info.name);
            }
            OrganizeMode::Categorize => {
                // 分类模式：根据文件类型创建子目录
                let category_dir = self.get_category_directory_name(&file_info.file_type);
                target_path.push(category_dir);
                target_path.push(&file_info.name);
            }
        }

        Ok(target_path)
    }

    /// 获取分类目录名称
    fn get_category_directory_name(&self, file_type: &FileType) -> &'static str {
        match file_type {
            FileType::Image => "图片",
            FileType::Document => "文档",
            FileType::Video => "视频",
            FileType::Audio => "音频",
            FileType::Archive => "压缩包",
            FileType::Other => "其他",
        }
    }

    /// 获取文件类型名称（用于统计）
    fn get_file_type_name(&self, file_type: &FileType) -> String {
        match file_type {
            FileType::Image => "images".to_string(),
            FileType::Document => "documents".to_string(),
            FileType::Video => "videos".to_string(),
            FileType::Audio => "audio".to_string(),
            FileType::Archive => "archives".to_string(),
            FileType::Other => "others".to_string(),
        }
    }

    /// 确保目标目录存在
    fn ensure_target_directory_exists(&self) -> Result<()> {
        if !self.config.target_directory.exists() {
            fs::create_dir_all(&self.config.target_directory)?;
        }
        Ok(())
    }

    /// 创建分类目录
    fn create_category_directories(&self, files: &[FileInfo]) -> Result<()> {
        let mut categories = std::collections::HashSet::new();
        
        for file in files {
            categories.insert(&file.file_type);
        }

        for category in categories {
            let category_dir = self.config.target_directory
                .join(self.get_category_directory_name(category));
            
            if !category_dir.exists() {
                fs::create_dir_all(category_dir)?;
            }
        }

        Ok(())
    }

    /// 生成唯一文件名
    fn generate_unique_filename(&self, original_path: &Path) -> Result<PathBuf> {
        let parent = original_path.parent()
            .ok_or_else(|| anyhow!("无法获取父目录"))?;
        
        let stem = original_path.file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| anyhow!("无法获取文件名"))?;
        
        let extension = original_path.extension()
            .and_then(|s| s.to_str())
            .unwrap_or("");

        let mut counter = 1;
        loop {
            let new_name = if extension.is_empty() {
                format!("{}_{}", stem, counter)
            } else {
                format!("{}_{}.{}", stem, counter, extension)
            };
            
            let new_path = parent.join(new_name);
            if !new_path.exists() {
                return Ok(new_path);
            }
            
            counter += 1;
            if counter > 9999 {
                return Err(anyhow!("无法生成唯一文件名"));
            }
        }
    }

    /// 分类错误类型
    fn classify_error(&self, error: &anyhow::Error) -> ErrorType {
        let error_str = error.to_string().to_lowercase();
        
        if error_str.contains("not found") || error_str.contains("找不到") {
            ErrorType::FileNotFound
        } else if error_str.contains("permission") || error_str.contains("权限") {
            ErrorType::PermissionDenied
        } else if error_str.contains("disk") || error_str.contains("space") || error_str.contains("磁盘") {
            ErrorType::DiskFull
        } else if error_str.contains("path") || error_str.contains("路径") {
            ErrorType::InvalidPath
        } else {
            ErrorType::Other
        }
    }
}

impl Default for OrganizeConfig {
    fn default() -> Self {
        Self {
            mode: OrganizeMode::Categorize,
            target_directory: PathBuf::from("./organized_files"),
            create_subdirs: true,
            handle_duplicates: DuplicateHandling::Rename,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_get_category_directory_name() {
        let config = OrganizeConfig::default();
        let organizer = FileOrganizer::new(config);
        
        assert_eq!(organizer.get_category_directory_name(&FileType::Image), "图片");
        assert_eq!(organizer.get_category_directory_name(&FileType::Document), "文档");
        assert_eq!(organizer.get_category_directory_name(&FileType::Video), "视频");
    }

    #[test]
    fn test_get_target_path_merge_mode() {
        let temp_dir = TempDir::new().unwrap();
        let config = OrganizeConfig {
            mode: OrganizeMode::Merge,
            target_directory: temp_dir.path().to_path_buf(),
            create_subdirs: false,
            handle_duplicates: DuplicateHandling::Skip,
        };
        
        let organizer = FileOrganizer::new(config);
        let file_info = FileInfo {
            path: PathBuf::from("test.jpg"),
            name: "test.jpg".to_string(),
            extension: "jpg".to_string(),
            size: 1024,
            file_type: FileType::Image,
        };
        
        let target_path = organizer.get_target_path(&file_info).unwrap();
        assert_eq!(target_path.file_name().unwrap(), "test.jpg");
    }

    #[test]
    fn test_get_target_path_categorize_mode() {
        let temp_dir = TempDir::new().unwrap();
        let config = OrganizeConfig {
            mode: OrganizeMode::Categorize,
            target_directory: temp_dir.path().to_path_buf(),
            create_subdirs: true,
            handle_duplicates: DuplicateHandling::Skip,
        };
        
        let organizer = FileOrganizer::new(config);
        let file_info = FileInfo {
            path: PathBuf::from("test.jpg"),
            name: "test.jpg".to_string(),
            extension: "jpg".to_string(),
            size: 1024,
            file_type: FileType::Image,
        };
        
        let target_path = organizer.get_target_path(&file_info).unwrap();
        assert!(target_path.to_string_lossy().contains("图片"));
        assert_eq!(target_path.file_name().unwrap(), "test.jpg");
    }
}