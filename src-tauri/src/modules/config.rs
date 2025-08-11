use std::path::PathBuf;
use std::fs;
use serde::{Deserialize, Serialize};
use anyhow::{Result, anyhow};

use super::file_scanner::ScanConfig;
use super::file_organizer::{OrganizeConfig, OrganizeMode, DuplicateHandling};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub scan_config: ScanConfig,
    pub organize_config: OrganizeConfig,
    pub ui_config: UiConfig,
    pub last_used_paths: LastUsedPaths,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiConfig {
    pub window_width: u32,
    pub window_height: u32,
    pub theme: Theme,
    pub language: Language,
    pub auto_save_config: bool,
    pub show_hidden_files: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Theme {
    Light,
    Dark,
    Auto,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Language {
    Chinese,
    English,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LastUsedPaths {
    pub source_directory: Option<PathBuf>,
    pub target_directory: Option<PathBuf>,
    pub recent_source_paths: Vec<PathBuf>,
    pub recent_target_paths: Vec<PathBuf>,
}

pub struct ConfigManager {
    config_path: PathBuf,
    config: AppConfig,
}

impl ConfigManager {
    /// 创建新的配置管理器
    pub fn new() -> Result<Self> {
        let config_path = Self::get_config_path()?;
        let config = Self::load_config(&config_path).unwrap_or_default();
        
        Ok(Self {
            config_path,
            config,
        })
    }

    /// 获取配置文件路径
    fn get_config_path() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .ok_or_else(|| anyhow!("无法获取配置目录"))?
            .join("WeNest");
        
        // 确保配置目录存在
        if !config_dir.exists() {
            fs::create_dir_all(&config_dir)?;
        }
        
        Ok(config_dir.join("config.json"))
    }

    /// 加载配置文件
    fn load_config(config_path: &PathBuf) -> Result<AppConfig> {
        if config_path.exists() {
            let content = fs::read_to_string(config_path)?;
            let config: AppConfig = serde_json::from_str(&content)?;
            Ok(config)
        } else {
            Err(anyhow!("配置文件不存在"))
        }
    }

    /// 保存配置文件
    pub fn save_config(&self) -> Result<()> {
        let content = serde_json::to_string_pretty(&self.config)?;
        fs::write(&self.config_path, content)?;
        Ok(())
    }

    /// 获取当前配置
    pub fn get_config(&self) -> &AppConfig {
        &self.config
    }

    /// 更新扫描配置
    pub fn update_scan_config(&mut self, scan_config: ScanConfig) -> Result<()> {
        self.config.scan_config = scan_config;
        if self.config.ui_config.auto_save_config {
            self.save_config()?;
        }
        Ok(())
    }

    /// 更新整理配置
    pub fn update_organize_config(&mut self, organize_config: OrganizeConfig) -> Result<()> {
        self.config.organize_config = organize_config;
        if self.config.ui_config.auto_save_config {
            self.save_config()?;
        }
        Ok(())
    }

    /// 更新UI配置
    pub fn update_ui_config(&mut self, ui_config: UiConfig) -> Result<()> {
        self.config.ui_config = ui_config;
        if self.config.ui_config.auto_save_config {
            self.save_config()?;
        }
        Ok(())
    }

    /// 添加最近使用的源路径
    pub fn add_recent_source_path(&mut self, path: PathBuf) -> Result<()> {
        // 移除重复项
        self.config.last_used_paths.recent_source_paths.retain(|p| p != &path);
        
        // 添加到开头
        self.config.last_used_paths.recent_source_paths.insert(0, path.clone());
        
        // 限制最大数量
        const MAX_RECENT_PATHS: usize = 10;
        if self.config.last_used_paths.recent_source_paths.len() > MAX_RECENT_PATHS {
            self.config.last_used_paths.recent_source_paths.truncate(MAX_RECENT_PATHS);
        }
        
        // 更新最后使用的路径
        self.config.last_used_paths.source_directory = Some(path);
        
        if self.config.ui_config.auto_save_config {
            self.save_config()?;
        }
        Ok(())
    }

    /// 添加最近使用的目标路径
    pub fn add_recent_target_path(&mut self, path: PathBuf) -> Result<()> {
        // 移除重复项
        self.config.last_used_paths.recent_target_paths.retain(|p| p != &path);
        
        // 添加到开头
        self.config.last_used_paths.recent_target_paths.insert(0, path.clone());
        
        // 限制最大数量
        const MAX_RECENT_PATHS: usize = 10;
        if self.config.last_used_paths.recent_target_paths.len() > MAX_RECENT_PATHS {
            self.config.last_used_paths.recent_target_paths.truncate(MAX_RECENT_PATHS);
        }
        
        // 更新最后使用的路径
        self.config.last_used_paths.target_directory = Some(path);
        
        if self.config.ui_config.auto_save_config {
            self.save_config()?;
        }
        Ok(())
    }

    /// 获取最近使用的源路径列表
    pub fn get_recent_source_paths(&self) -> &Vec<PathBuf> {
        &self.config.last_used_paths.recent_source_paths
    }

    /// 获取最近使用的目标路径列表
    pub fn get_recent_target_paths(&self) -> &Vec<PathBuf> {
        &self.config.last_used_paths.recent_target_paths
    }

    /// 获取最后使用的源目录
    pub fn get_last_source_directory(&self) -> Option<&PathBuf> {
        self.config.last_used_paths.source_directory.as_ref()
    }

    /// 获取最后使用的目标目录
    pub fn get_last_target_directory(&self) -> Option<&PathBuf> {
        self.config.last_used_paths.target_directory.as_ref()
    }

    /// 重置配置为默认值
    pub fn reset_to_default(&mut self) -> Result<()> {
        self.config = AppConfig::default();
        self.save_config()?;
        Ok(())
    }

    /// 导出配置
    pub fn export_config(&self, export_path: &PathBuf) -> Result<()> {
        let content = serde_json::to_string_pretty(&self.config)?;
        fs::write(export_path, content)?;
        Ok(())
    }

    /// 导入配置
    pub fn import_config(&mut self, import_path: &PathBuf) -> Result<()> {
        let content = fs::read_to_string(import_path)?;
        let imported_config: AppConfig = serde_json::from_str(&content)?;
        self.config = imported_config;
        self.save_config()?;
        Ok(())
    }

    /// 验证配置有效性
    pub fn validate_config(&self) -> Result<Vec<String>> {
        let mut warnings = Vec::new();

        // 检查路径有效性
        if let Some(ref source_path) = self.config.last_used_paths.source_directory {
            if !source_path.exists() {
                warnings.push(format!("源目录不存在: {}", source_path.display()));
            }
        }

        if let Some(ref target_path) = self.config.last_used_paths.target_directory {
            if let Some(parent) = target_path.parent() {
                if !parent.exists() {
                    warnings.push(format!("目标目录的父目录不存在: {}", parent.display()));
                }
            }
        }

        // 检查文件类型配置
        let scan_config = &self.config.scan_config;
        if !scan_config.include_images 
            && !scan_config.include_documents 
            && !scan_config.include_videos 
            && !scan_config.include_audio 
            && !scan_config.include_archives 
            && !scan_config.include_others {
            warnings.push("没有选择任何文件类型进行扫描".to_string());
        }

        Ok(warnings)
    }

    /// 获取配置摘要
    pub fn get_config_summary(&self) -> ConfigSummary {
        let enabled_types = vec![
            ("图片", self.config.scan_config.include_images),
            ("文档", self.config.scan_config.include_documents),
            ("视频", self.config.scan_config.include_videos),
            ("音频", self.config.scan_config.include_audio),
            ("压缩包", self.config.scan_config.include_archives),
            ("其他", self.config.scan_config.include_others),
        ].into_iter()
        .filter_map(|(name, enabled)| if enabled { Some(name.to_string()) } else { None })
        .collect();

        ConfigSummary {
            enabled_file_types: enabled_types,
            organize_mode: match self.config.organize_config.mode {
                OrganizeMode::Merge => "合并模式".to_string(),
                OrganizeMode::Categorize => "分类模式".to_string(),
            },
            duplicate_handling: match self.config.organize_config.handle_duplicates {
                DuplicateHandling::Skip => "跳过".to_string(),
                DuplicateHandling::Rename => "重命名".to_string(),
                DuplicateHandling::Overwrite => "覆盖".to_string(),
            },
            recent_paths_count: self.config.last_used_paths.recent_source_paths.len(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ConfigSummary {
    pub enabled_file_types: Vec<String>,
    pub organize_mode: String,
    pub duplicate_handling: String,
    pub recent_paths_count: usize,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            scan_config: ScanConfig::default(),
            organize_config: OrganizeConfig::default(),
            ui_config: UiConfig::default(),
            last_used_paths: LastUsedPaths::default(),
        }
    }
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            window_width: 1200,
            window_height: 800,
            theme: Theme::Auto,
            language: Language::Chinese,
            auto_save_config: true,
            show_hidden_files: false,
        }
    }
}

impl Default for LastUsedPaths {
    fn default() -> Self {
        Self {
            source_directory: None,
            target_directory: None,
            recent_source_paths: Vec::new(),
            recent_target_paths: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_config_creation() {
        let config = AppConfig::default();
        assert!(config.scan_config.include_images);
        assert!(config.scan_config.include_documents);
        assert_eq!(config.ui_config.window_width, 1200);
        assert_eq!(config.ui_config.window_height, 800);
    }

    #[test]
    fn test_config_serialization() {
        let config = AppConfig::default();
        let json = serde_json::to_string(&config).unwrap();
        let deserialized: AppConfig = serde_json::from_str(&json).unwrap();
        
        assert_eq!(config.scan_config.include_images, deserialized.scan_config.include_images);
        assert_eq!(config.ui_config.window_width, deserialized.ui_config.window_width);
    }

    #[test]
    fn test_recent_paths_management() {
        let temp_dir = TempDir::new().unwrap();
        let mut config_manager = ConfigManager::new().unwrap();
        
        let path1 = temp_dir.path().join("path1");
        let path2 = temp_dir.path().join("path2");
        
        config_manager.add_recent_source_path(path1.clone()).unwrap();
        config_manager.add_recent_source_path(path2.clone()).unwrap();
        
        let recent_paths = config_manager.get_recent_source_paths();
        assert_eq!(recent_paths.len(), 2);
        assert_eq!(recent_paths[0], path2); // 最新的在前面
        assert_eq!(recent_paths[1], path1);
    }

    #[test]
    fn test_config_validation() {
        let mut config = AppConfig::default();
        
        // 设置所有文件类型为false
        config.scan_config.include_images = false;
        config.scan_config.include_documents = false;
        config.scan_config.include_videos = false;
        config.scan_config.include_audio = false;
        config.scan_config.include_archives = false;
        config.scan_config.include_others = false;
        
        let config_manager = ConfigManager {
            config_path: PathBuf::from("test"),
            config,
        };
        
        let warnings = config_manager.validate_config().unwrap();
        assert!(!warnings.is_empty());
        assert!(warnings[0].contains("没有选择任何文件类型"));
    }
}