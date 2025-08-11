use std::path::{Path, PathBuf};
use std::collections::HashMap;
use walkdir::WalkDir;
use serde::{Deserialize, Serialize};
use anyhow::{Result, anyhow};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileInfo {
    pub path: PathBuf,
    pub name: String,
    pub extension: String,
    pub size: u64,
    pub file_type: FileType,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum FileType {
    Image,
    Document,
    Video,
    Audio,
    Archive,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScanConfig {
    pub include_images: bool,
    pub include_documents: bool,
    pub include_videos: bool,
    pub include_audio: bool,
    pub include_archives: bool,
    pub include_others: bool,
}

impl Default for ScanConfig {
    fn default() -> Self {
        Self {
            include_images: true,
            include_documents: true,
            include_videos: true,
            include_audio: true,
            include_archives: false,
            include_others: false,
        }
    }
}

pub struct FileScanner {
    config: ScanConfig,
}

impl FileScanner {
    pub fn new(config: ScanConfig) -> Self {
        Self { config }
    }

    /// 扫描指定目录下的所有文件
    pub fn scan_directory(&self, root_path: &Path) -> Result<Vec<FileInfo>> {
        let mut files = Vec::new();
        
        if !root_path.exists() {
            return Err(anyhow!("指定的目录不存在: {}", root_path.display()));
        }

        if !root_path.is_dir() {
            return Err(anyhow!("指定的路径不是目录: {}", root_path.display()));
        }

        for entry in WalkDir::new(root_path)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.file_type().is_file() {
                if let Ok(file_info) = self.create_file_info(entry.path()) {
                    if self.should_include_file(&file_info) {
                        files.push(file_info);
                    }
                }
            }
        }

        Ok(files)
    }

    /// 创建文件信息对象
    fn create_file_info(&self, path: &Path) -> Result<FileInfo> {
        let metadata = std::fs::metadata(path)?;
        let name = path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        
        let extension = path.extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("")
            .to_lowercase();

        let file_type = self.determine_file_type(&extension);

        Ok(FileInfo {
            path: path.to_path_buf(),
            name,
            extension,
            size: metadata.len(),
            file_type,
        })
    }

    /// 根据文件扩展名确定文件类型
    fn determine_file_type(&self, extension: &str) -> FileType {
        match extension {
            // 图片文件
            "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "svg" | "ico" | "tiff" | "tif" => {
                FileType::Image
            }
            // 文档文件
            "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "txt" | "rtf" | "odt" | "ods" | "odp" => {
                FileType::Document
            }
            // 视频文件
            "mp4" | "avi" | "mov" | "wmv" | "flv" | "mkv" | "webm" | "m4v" | "3gp" | "mpg" | "mpeg" => {
                FileType::Video
            }
            // 音频文件
            "mp3" | "wav" | "flac" | "aac" | "ogg" | "wma" | "m4a" | "opus" => {
                FileType::Audio
            }
            // 压缩文件
            "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "cab" | "iso" => {
                FileType::Archive
            }
            // 其他文件
            _ => FileType::Other,
        }
    }

    /// 判断是否应该包含该文件
    fn should_include_file(&self, file_info: &FileInfo) -> bool {
        match file_info.file_type {
            FileType::Image => self.config.include_images,
            FileType::Document => self.config.include_documents,
            FileType::Video => self.config.include_videos,
            FileType::Audio => self.config.include_audio,
            FileType::Archive => self.config.include_archives,
            FileType::Other => self.config.include_others,
        }
    }

    /// 按文件类型分组文件
    pub fn group_files_by_type(&self, files: &[FileInfo]) -> HashMap<FileType, Vec<FileInfo>> {
        let mut groups = HashMap::new();
        
        for file in files {
            groups.entry(file.file_type.clone())
                .or_insert_with(Vec::new)
                .push(file.clone());
        }
        
        groups
    }

    /// 获取文件统计信息
    pub fn get_file_statistics(&self, files: &[FileInfo]) -> HashMap<String, usize> {
        let mut stats = HashMap::new();
        
        for file in files {
            let type_name = match file.file_type {
                FileType::Image => "images",
                FileType::Document => "documents",
                FileType::Video => "videos",
                FileType::Audio => "audio",
                FileType::Archive => "archives",
                FileType::Other => "others",
            };
            
            *stats.entry(type_name.to_string()).or_insert(0) += 1;
        }
        
        stats.insert("total".to_string(), files.len());
        stats
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn test_file_type_determination() {
        let scanner = FileScanner::new(ScanConfig::default());
        
        assert_eq!(scanner.determine_file_type("jpg"), FileType::Image);
        assert_eq!(scanner.determine_file_type("pdf"), FileType::Document);
        assert_eq!(scanner.determine_file_type("mp4"), FileType::Video);
        assert_eq!(scanner.determine_file_type("mp3"), FileType::Audio);
        assert_eq!(scanner.determine_file_type("zip"), FileType::Archive);
        assert_eq!(scanner.determine_file_type("unknown"), FileType::Other);
    }

    #[test]
    fn test_should_include_file() {
        let config = ScanConfig {
            include_images: true,
            include_documents: false,
            include_videos: true,
            include_audio: false,
            include_archives: false,
            include_others: false,
        };
        
        let scanner = FileScanner::new(config);
        
        let image_file = FileInfo {
            path: PathBuf::from("test.jpg"),
            name: "test.jpg".to_string(),
            extension: "jpg".to_string(),
            size: 1024,
            file_type: FileType::Image,
        };
        
        let doc_file = FileInfo {
            path: PathBuf::from("test.pdf"),
            name: "test.pdf".to_string(),
            extension: "pdf".to_string(),
            size: 2048,
            file_type: FileType::Document,
        };
        
        assert!(scanner.should_include_file(&image_file));
        assert!(!scanner.should_include_file(&doc_file));
    }
}