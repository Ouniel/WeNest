import React, { useState, useCallback, useRef } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { 
  FolderOpen, 
  Settings, 
  Play, 
  Pause, 
  RotateCcw, 
  CheckCircle, 
  AlertCircle, 
  FileText, 
  Image, 
  Music, 
  Video, 
  Archive,
  Sparkles,
  Upload,
  Download,
  BarChart3,
  Clock,
  HardDrive
} from 'lucide-react';
import WeNestLogo from './components/WeNestLogo';

// 类型定义
interface FileInfo {
  path: string;
  name: string;
  size: number;
  file_type: string;
  modified: string;
}

interface ProcessingStats {
  processedFiles: number;
  failedFiles: number;
  skippedFiles: number;
  totalSizeProcessed: number;
  processingSpeed: number;
  estimatedTimeRemaining: number;
}

interface OrganizeConfig {
  fileTypes: string[];
  organizeMode: 'merge' | 'categorize';
  handleDuplicates: 'skip' | 'rename' | 'overwrite';
  minFileSize: number;
  maxFileSize: number;
  includeHiddenFiles: boolean;
  createDateFolders: boolean;
}

type AppState = 'idle' | 'scanning' | 'organizing' | 'completed' | 'error';

const App: React.FC = () => {
  // 状态管理
  const [appState, setAppState] = useState<AppState>('idle');
  const [selectedFolder, setSelectedFolder] = useState<string>('');
  const [targetFolder, setTargetFolder] = useState<string>('');
  const [scannedFiles, setScannedFiles] = useState<FileInfo[]>([]);
  const [processingStats, setProcessingStats] = useState<ProcessingStats>({
    processedFiles: 0,
    failedFiles: 0,
    skippedFiles: 0,
    totalSizeProcessed: 0,
    processingSpeed: 0,
    estimatedTimeRemaining: 0
  });
  const [config, setConfig] = useState<OrganizeConfig>({
    fileTypes: ['jpg', 'jpeg', 'png', 'gif', 'pdf', 'docx', 'xlsx', 'mp4', 'mp3'],
    organizeMode: 'categorize',
    handleDuplicates: 'rename',
    minFileSize: 0,
    maxFileSize: 1024 * 1024 * 1024, // 1GB
    includeHiddenFiles: false,
    createDateFolders: false
  });
  const [currentProgress, setCurrentProgress] = useState(0);
  const [currentFile, setCurrentFile] = useState<string>('');
  const [showSettings, setShowSettings] = useState(false);

  // 文件夹选择
  const handleSelectSourceFolder = async () => {
    try {
      const result = await invoke<string>('select_folder');
      if (result) {
        setSelectedFolder(result);
      }
    } catch (error) {
      console.error('选择源文件夹失败:', error);
    }
  };

  const handleSelectTargetFolder = async () => {
    try {
      const result = await invoke<string>('select_folder');
      if (result) {
        setTargetFolder(result);
      }
    } catch (error) {
      console.error('选择目标文件夹失败:', error);
    }
  };

  // 开始扫描
  const handleStartScan = async () => {
    if (!selectedFolder) return;
    
    setAppState('scanning');
    try {
      const files = await invoke<FileInfo[]>('scan_files', {
        path: selectedFolder,
        fileTypes: config.fileTypes,
        includeHidden: config.includeHiddenFiles,
        minSize: config.minFileSize,
        maxSize: config.maxFileSize
      });
      setScannedFiles(files);
      setAppState('idle');
    } catch (error) {
      console.error('扫描文件失败:', error);
      setAppState('error');
    }
  };

  // 开始整理
  const handleStartOrganize = async () => {
    if (!selectedFolder || !targetFolder || scannedFiles.length === 0) return;
    
    setAppState('organizing');
    setCurrentProgress(0);
    
    try {
      await invoke('organize_files', {
        sourceDir: selectedFolder,
        targetDir: targetFolder,
        config: config,
        files: scannedFiles
      });
      setAppState('completed');
    } catch (error) {
      console.error('整理文件失败:', error);
      setAppState('error');
    }
  };

  // 重置状态
  const handleReset = () => {
    setAppState('idle');
    setSelectedFolder('');
    setTargetFolder('');
    setScannedFiles([]);
    setCurrentProgress(0);
    setCurrentFile('');
    setProcessingStats({
      processedFiles: 0,
      failedFiles: 0,
      skippedFiles: 0,
      totalSizeProcessed: 0,
      processingSpeed: 0,
      estimatedTimeRemaining: 0
    });
  };

  // 获取文件类型图标
  const getFileTypeIcon = (fileType: string) => {
    const type = fileType.toLowerCase();
    if (['jpg', 'jpeg', 'png', 'gif', 'bmp', 'webp'].includes(type)) {
      return <Image className="w-4 h-4 text-blue-500" />;
    } else if (['pdf', 'doc', 'docx', 'txt', 'rtf'].includes(type)) {
      return <FileText className="w-4 h-4 text-red-500" />;
    } else if (['mp3', 'wav', 'flac', 'aac'].includes(type)) {
      return <Music className="w-4 h-4 text-green-500" />;
    } else if (['mp4', 'avi', 'mkv', 'mov'].includes(type)) {
      return <Video className="w-4 h-4 text-purple-500" />;
    } else if (['zip', 'rar', '7z', 'tar'].includes(type)) {
      return <Archive className="w-4 h-4 text-orange-500" />;
    }
    return <FileText className="w-4 h-4 text-gray-500" />;
  };

  // 格式化文件大小
  const formatFileSize = (bytes: number) => {
    if (bytes === 0) return '0 B';
    const k = 1024;
    const sizes = ['B', 'KB', 'MB', 'GB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
  };

  // 统计文件类型
  const getFileTypeStats = () => {
    const stats: { [key: string]: { count: number; size: number } } = {};
    scannedFiles.forEach(file => {
      const type = file.file_type.toLowerCase();
      if (!stats[type]) {
        stats[type] = { count: 0, size: 0 };
      }
      stats[type].count++;
      stats[type].size += file.size;
    });
    return Object.entries(stats).sort((a, b) => b[1].count - a[1].count);
  };

  return (
    <div className="min-h-screen gradient-bg">
      <div className="container mx-auto px-4 py-6">
        {/* 顶部标题栏 */}
        <div className="flex items-center justify-between mb-8">
          <div className="flex items-center space-x-4">
            <WeNestLogo size={48} />
            <div>
              <h1 className="text-3xl font-bold text-white">WeNest</h1>
              <p className="text-white/80">微信文件智能整理工具</p>
            </div>
          </div>
          <button
            onClick={() => setShowSettings(!showSettings)}
            className="p-3 bg-white/10 backdrop-blur-md rounded-xl border border-white/20 text-white hover:bg-white/20 transition-all duration-200"
          >
            <Settings className="w-6 h-6" />
          </button>
        </div>

        {/* 设置面板覆盖层 */}
        {showSettings && (
          <div className="fixed inset-0 bg-black/50 backdrop-blur-sm z-50 flex items-center justify-center p-4">
            <div className="bg-white rounded-2xl shadow-2xl max-w-2xl w-full max-h-[80vh] overflow-y-auto">
              <div className="p-6 border-b border-gray-200">
                <div className="flex items-center justify-between">
                  <h2 className="text-2xl font-bold text-gray-800 flex items-center">
                    <Settings className="w-6 h-6 mr-3 text-purple-500" />
                    高级设置
                  </h2>
                  <button
                    onClick={() => setShowSettings(false)}
                    className="p-2 hover:bg-gray-100 rounded-lg transition-colors duration-200"
                  >
                    <svg className="w-6 h-6 text-gray-500" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
                    </svg>
                  </button>
                </div>
              </div>
              
              <div className="p-6 space-y-6">
                {/* 文件类型过滤 */}
                <div>
                  <h3 className="text-lg font-semibold mb-3 text-gray-800">文件类型过滤</h3>
                  <div className="grid grid-cols-3 gap-3">
                    {['jpg', 'jpeg', 'png', 'gif', 'bmp', 'webp', 'pdf', 'doc', 'docx', 'txt', 'rtf', 'xlsx', 'xls', 'ppt', 'pptx', 'mp3', 'wav', 'flac', 'aac', 'mp4', 'avi', 'mkv', 'mov', 'zip', 'rar', '7z', 'tar'].map(type => (
                      <label key={type} className="flex items-center space-x-2 p-2 hover:bg-gray-50 rounded-lg">
                        <input
                          type="checkbox"
                          checked={config.fileTypes.includes(type)}
                          onChange={(e) => {
                            if (e.target.checked) {
                              setConfig({...config, fileTypes: [...config.fileTypes, type]});
                            } else {
                              setConfig({...config, fileTypes: config.fileTypes.filter(t => t !== type)});
                            }
                          }}
                          className="rounded border-gray-300 text-blue-600 focus:ring-blue-500"
                        />
                        <span className="text-sm font-medium">.{type}</span>
                      </label>
                    ))}
                  </div>
                </div>

                {/* 文件大小过滤 */}
                <div>
                  <h3 className="text-lg font-semibold mb-3 text-gray-800">文件大小过滤</h3>
                  <div className="grid grid-cols-2 gap-4">
                    <div>
                      <label className="block text-sm font-medium text-gray-700 mb-2">最小文件大小 (KB)</label>
                      <input
                        type="number"
                        value={Math.floor(config.minFileSize / 1024)}
                        onChange={(e) => setConfig({...config, minFileSize: parseInt(e.target.value) * 1024 || 0})}
                        className="w-full px-3 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                        min="0"
                      />
                    </div>
                    <div>
                      <label className="block text-sm font-medium text-gray-700 mb-2">最大文件大小 (MB)</label>
                      <input
                        type="number"
                        value={Math.floor(config.maxFileSize / 1024 / 1024)}
                        onChange={(e) => setConfig({...config, maxFileSize: parseInt(e.target.value) * 1024 * 1024 || 1024 * 1024 * 1024})}
                        className="w-full px-3 py-2 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                        min="1"
                      />
                    </div>
                  </div>
                </div>

                {/* 其他选项 */}
                <div>
                  <h3 className="text-lg font-semibold mb-3 text-gray-800">其他选项</h3>
                  <div className="space-y-3">
                    <label className="flex items-center space-x-3">
                      <input
                        type="checkbox"
                        checked={config.includeHiddenFiles}
                        onChange={(e) => setConfig({...config, includeHiddenFiles: e.target.checked})}
                        className="rounded border-gray-300 text-blue-600 focus:ring-blue-500"
                      />
                      <span className="text-sm font-medium">包含隐藏文件</span>
                    </label>
                    <label className="flex items-center space-x-3">
                      <input
                        type="checkbox"
                        checked={config.createDateFolders}
                        onChange={(e) => setConfig({...config, createDateFolders: e.target.checked})}
                        className="rounded border-gray-300 text-blue-600 focus:ring-blue-500"
                      />
                      <span className="text-sm font-medium">按日期创建子文件夹</span>
                    </label>
                  </div>
                </div>
              </div>
              
              <div className="p-6 border-t border-gray-200 flex justify-end space-x-4">
                <button
                  onClick={() => setShowSettings(false)}
                  className="px-6 py-2 bg-gray-500 text-white rounded-lg hover:bg-gray-600 transition-colors duration-200"
                >
                  关闭
                </button>
                <button
                  onClick={() => {
                    // 保存设置逻辑
                    setShowSettings(false);
                  }}
                  className="px-6 py-2 bg-blue-500 text-white rounded-lg hover:bg-blue-600 transition-colors duration-200"
                >
                  保存设置
                </button>
              </div>
            </div>
          </div>
        )}

        {/* 主要内容区域 - 左右两栏布局 */}
        <div className="grid grid-cols-1 lg:grid-cols-2 gap-8 h-[calc(100vh-200px)]">
          
          {/* 左栏：操作控制区 */}
          <div className="space-y-6">
            
            {/* 文件夹选择卡片 */}
            <div className="bg-white/90 backdrop-blur-sm rounded-2xl shadow-2xl border border-white/20 p-6">
              <h2 className="text-xl font-bold mb-4 flex items-center text-gray-800">
                <FolderOpen className="w-6 h-6 mr-3 text-blue-500" />
                文件夹选择
              </h2>
              
              <div className="space-y-4">
                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-2">源文件夹</label>
                  <div className="flex space-x-3">
                    <input
                      type="text"
                      value={selectedFolder}
                      readOnly
                      placeholder="选择要整理的文件夹"
                      className="flex-1 px-4 py-3 border border-gray-300 rounded-xl focus:ring-2 focus:ring-blue-500 focus:border-transparent bg-gray-50"
                    />
                    <button
                      onClick={handleSelectSourceFolder}
                      className="px-6 py-3 bg-blue-500 text-white rounded-xl hover:bg-blue-600 transition-colors duration-200 flex items-center space-x-2"
                    >
                      <Upload className="w-4 h-4" />
                      <span>选择</span>
                    </button>
                  </div>
                </div>
                
                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-2">目标文件夹</label>
                  <div className="flex space-x-3">
                    <input
                      type="text"
                      value={targetFolder}
                      readOnly
                      placeholder="选择整理后的存放位置"
                      className="flex-1 px-4 py-3 border border-gray-300 rounded-xl focus:ring-2 focus:ring-blue-500 focus:border-transparent bg-gray-50"
                    />
                    <button
                      onClick={handleSelectTargetFolder}
                      className="px-6 py-3 bg-green-500 text-white rounded-xl hover:bg-green-600 transition-colors duration-200 flex items-center space-x-2"
                    >
                      <Download className="w-4 h-4" />
                      <span>选择</span>
                    </button>
                  </div>
                </div>
              </div>
            </div>

            {/* 配置选项卡片 */}
            <div className="bg-white/90 backdrop-blur-sm rounded-2xl shadow-2xl border border-white/20 p-6">
              <h2 className="text-xl font-bold mb-4 flex items-center text-gray-800">
                <Settings className="w-6 h-6 mr-3 text-purple-500" />
                整理配置
              </h2>
              
              <div className="space-y-4">
                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-2">整理模式</label>
                  <div className="flex space-x-4">
                    <label className="flex items-center">
                      <input
                        type="radio"
                        name="organizeMode"
                        value="merge"
                        checked={config.organizeMode === 'merge'}
                        onChange={(e) => setConfig({...config, organizeMode: e.target.value as 'merge' | 'categorize'})}
                        className="mr-2"
                      />
                      <span className="text-sm">合并到单个文件夹</span>
                    </label>
                    <label className="flex items-center">
                      <input
                        type="radio"
                        name="organizeMode"
                        value="categorize"
                        checked={config.organizeMode === 'categorize'}
                        onChange={(e) => setConfig({...config, organizeMode: e.target.value as 'merge' | 'categorize'})}
                        className="mr-2"
                      />
                      <span className="text-sm">按类型分类</span>
                    </label>
                  </div>
                </div>
                
                <div>
                  <label className="block text-sm font-medium text-gray-700 mb-2">重复文件处理</label>
                  <select
                    value={config.handleDuplicates}
                    onChange={(e) => setConfig({...config, handleDuplicates: e.target.value as 'skip' | 'rename' | 'overwrite'})}
                    className="w-full px-4 py-2 border border-gray-300 rounded-xl focus:ring-2 focus:ring-blue-500 focus:border-transparent"
                  >
                    <option value="skip">跳过</option>
                    <option value="rename">重命名</option>
                    <option value="overwrite">覆盖</option>
                  </select>
                </div>
              </div>
            </div>

            {/* 操作按钮区 */}
            <div className="bg-white/90 backdrop-blur-sm rounded-2xl shadow-2xl border border-white/20 p-6">
              <div className="flex flex-col space-y-4">
                {appState === 'idle' && (
                  <>
                    <button
                      onClick={handleStartScan}
                      disabled={!selectedFolder}
                      className="w-full px-6 py-4 bg-gradient-to-r from-blue-500 to-indigo-500 text-white text-lg font-semibold rounded-xl shadow-lg hover:from-blue-600 hover:to-indigo-600 disabled:from-gray-400 disabled:to-gray-500 disabled:cursor-not-allowed transition-all duration-200 flex items-center justify-center space-x-3"
                    >
                      <BarChart3 className="w-5 h-5" />
                      <span>扫描文件</span>
                    </button>
                    
                    {scannedFiles.length > 0 && (
                      <button
                        onClick={handleStartOrganize}
                        disabled={!targetFolder}
                        className="w-full px-6 py-4 bg-gradient-to-r from-orange-500 to-red-500 text-white text-lg font-semibold rounded-xl shadow-lg hover:from-orange-600 hover:to-red-600 disabled:from-gray-400 disabled:to-gray-500 disabled:cursor-not-allowed transition-all duration-200 flex items-center justify-center space-x-3"
                      >
                        <Play className="w-5 h-5" />
                        <span>开始整理</span>
                        <Sparkles className="w-5 h-5" />
                      </button>
                    )}
                  </>
                )}
                
                {appState === 'scanning' && (
                  <div className="text-center py-8">
                    <div className="animate-spin w-12 h-12 border-4 border-blue-500 border-t-transparent rounded-full mx-auto mb-4"></div>
                    <p className="text-lg font-medium text-gray-700">正在扫描文件...</p>
                  </div>
                )}
                
                {appState === 'organizing' && (
                  <div className="space-y-4">
                    <div className="text-center">
                      <div className="text-2xl font-bold text-blue-600 mb-2">{currentProgress}%</div>
                      <div className="w-full bg-gray-200 rounded-full h-3 mb-4">
                        <div 
                          className="bg-gradient-to-r from-blue-500 to-indigo-500 h-3 rounded-full transition-all duration-300"
                          style={{ width: `${currentProgress}%` }}
                        ></div>
                      </div>
                      <p className="text-sm text-gray-600 truncate">{currentFile}</p>
                    </div>
                  </div>
                )}
                
                {appState === 'completed' && (
                  <div className="text-center space-y-4">
                    <div className="w-16 h-16 bg-green-500 rounded-full flex items-center justify-center mx-auto">
                      <CheckCircle className="w-8 h-8 text-white" />
                    </div>
                    <h3 className="text-xl font-bold text-green-600">整理完成！</h3>
                    <div className="flex space-x-4">
                      <button
                        onClick={handleReset}
                        className="flex-1 px-4 py-3 bg-blue-500 text-white rounded-xl hover:bg-blue-600 transition-colors duration-200 flex items-center justify-center space-x-2"
                      >
                        <RotateCcw className="w-4 h-4" />
                        <span>重新整理</span>
                      </button>
                      <button
                        onClick={() => invoke('open_folder', { path: targetFolder })}
                        className="flex-1 px-4 py-3 bg-green-500 text-white rounded-xl hover:bg-green-600 transition-colors duration-200 flex items-center justify-center space-x-2"
                      >
                        <FolderOpen className="w-4 h-4" />
                        <span>打开文件夹</span>
                      </button>
                    </div>
                  </div>
                )}
              </div>
            </div>
          </div>

          {/* 右栏：信息展示区 */}
          <div className="space-y-6">
            
            {/* 文件统计卡片 */}
            <div className="bg-white/90 backdrop-blur-sm rounded-2xl shadow-2xl border border-white/20 p-6">
              <h2 className="text-xl font-bold mb-4 flex items-center text-gray-800">
                <BarChart3 className="w-6 h-6 mr-3 text-green-500" />
                文件统计
              </h2>
              
              {scannedFiles.length > 0 ? (
                <div className="space-y-4">
                  <div className="grid grid-cols-2 gap-4">
                    <div className="text-center p-4 bg-blue-50 rounded-xl">
                      <div className="text-2xl font-bold text-blue-600">{scannedFiles.length}</div>
                      <div className="text-sm text-gray-600">总文件数</div>
                    </div>
                    <div className="text-center p-4 bg-green-50 rounded-xl">
                      <div className="text-2xl font-bold text-green-600">
                        {formatFileSize(scannedFiles.reduce((sum, file) => sum + file.size, 0))}
                      </div>
                      <div className="text-sm text-gray-600">总大小</div>
                    </div>
                  </div>
                  
                  <div>
                    <h3 className="font-semibold mb-2 text-gray-700">文件类型分布</h3>
                    <div className="space-y-2 max-h-40 overflow-y-auto custom-scrollbar">
                      {getFileTypeStats().map(([type, stats]) => (
                        <div key={type} className="flex items-center justify-between p-2 bg-gray-50 rounded-lg">
                          <div className="flex items-center space-x-2">
                            {getFileTypeIcon(type)}
                            <span className="text-sm font-medium">.{type}</span>
                          </div>
                          <div className="text-right">
                            <div className="text-sm font-semibold">{stats.count}</div>
                            <div className="text-xs text-gray-500">{formatFileSize(stats.size)}</div>
                          </div>
                        </div>
                      ))}
                    </div>
                  </div>
                </div>
              ) : (
                <div className="text-center py-8 text-gray-500">
                  <HardDrive className="w-12 h-12 mx-auto mb-4 opacity-50" />
                  <p>请先扫描文件夹以查看统计信息</p>
                </div>
              )}
            </div>

            {/* 处理进度卡片 */}
            {(appState === 'organizing' || appState === 'completed') && (
              <div className="bg-white/90 backdrop-blur-sm rounded-2xl shadow-2xl border border-white/20 p-6">
                <h2 className="text-xl font-bold mb-4 flex items-center text-gray-800">
                  <Clock className="w-6 h-6 mr-3 text-orange-500" />
                  处理进度
                </h2>
                
                <div className="grid grid-cols-2 gap-4 mb-4">
                  <div className="text-center p-3 bg-green-50 rounded-xl">
                    <div className="text-xl font-bold text-green-600">{processingStats.processedFiles}</div>
                    <div className="text-xs text-gray-600">已处理</div>
                  </div>
                  <div className="text-center p-3 bg-red-50 rounded-xl">
                    <div className="text-xl font-bold text-red-600">{processingStats.failedFiles}</div>
                    <div className="text-xs text-gray-600">失败</div>
                  </div>
                </div>
                
                {appState === 'organizing' && (
                  <div className="space-y-2">
                    <div className="flex justify-between text-sm">
                      <span>处理速度</span>
                      <span>{processingStats.processingSpeed} 文件/秒</span>
                    </div>
                    <div className="flex justify-between text-sm">
                      <span>预计剩余时间</span>
                      <span>{Math.ceil(processingStats.estimatedTimeRemaining / 60)} 分钟</span>
                    </div>
                  </div>
                )}
              </div>
            )}

            {/* 文件列表卡片 */}
            <div className="bg-white/90 backdrop-blur-sm rounded-2xl shadow-2xl border border-white/20 p-6 flex-1">
              <h2 className="text-xl font-bold mb-4 flex items-center text-gray-800">
                <FileText className="w-6 h-6 mr-3 text-indigo-500" />
                文件列表
              </h2>
              
              {scannedFiles.length > 0 ? (
                <div className="space-y-2 max-h-96 overflow-y-auto custom-scrollbar">
                  {scannedFiles.slice(0, 50).map((file, index) => (
                    <div key={index} className="flex items-center justify-between p-3 bg-gray-50 rounded-lg hover:bg-gray-100 transition-colors duration-200">
                      <div className="flex items-center space-x-3 flex-1 min-w-0">
                        {getFileTypeIcon(file.file_type)}
                        <div className="flex-1 min-w-0">
                          <div className="text-sm font-medium text-gray-900 truncate">{file.name}</div>
                          <div className="text-xs text-gray-500">{formatFileSize(file.size)}</div>
                        </div>
                      </div>
                    </div>
                  ))}
                  {scannedFiles.length > 50 && (
                    <div className="text-center py-2 text-sm text-gray-500">
                      还有 {scannedFiles.length - 50} 个文件...
                    </div>
                  )}
                </div>
              ) : (
                <div className="text-center py-8 text-gray-500">
                  <FileText className="w-12 h-12 mx-auto mb-4 opacity-50" />
                  <p>暂无文件数据</p>
                </div>
              )}
            </div>
          </div>
        </div>
      </div>
    </div>
  );
};

export default App;