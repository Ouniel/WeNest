// WeNest 品牌配置文件
export const BRAND_CONFIG = {
  // 应用信息
  app: {
    name: 'WeNest',
    fullName: 'WeNest - 微信文件整理工具',
    version: '1.0.0',
    author: 'Estrella',
    description: '专业的微信文件整理工具，支持递归扫描和智能分类整理',
    keywords: ['微信文件整理', '文件管理', '文件分类', 'WeNest'],
  },

  // 主题色彩
  colors: {
    primary: {
      50: '#eff6ff',
      100: '#dbeafe',
      200: '#bfdbfe',
      300: '#93c5fd',
      400: '#60a5fa',
      500: '#3b82f6',
      600: '#2563eb',
      700: '#1d4ed8',
      800: '#1e40af',
      900: '#1e3a8a',
    },
    secondary: {
      50: '#f0f9ff',
      100: '#e0f2fe',
      200: '#bae6fd',
      300: '#7dd3fc',
      400: '#38bdf8',
      500: '#0ea5e9',
      600: '#0284c7',
      700: '#0369a1',
      800: '#075985',
      900: '#0c4a6e',
    },
    accent: {
      orange: '#f97316',
      yellow: '#eab308',
      green: '#22c55e',
      red: '#ef4444',
      purple: '#a855f7',
    }
  },

  // Logo 配置
  logo: {
    // SVG Logo 组件
    svg: `
      <svg width="24" height="24" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg">
        <rect x="3" y="8" width="10" height="8" rx="1" fill="currentColor" opacity="0.9"/>
        <rect x="3" y="6" width="4" height="2" rx="0.5" fill="currentColor" opacity="0.9"/>
        <rect x="5" y="4" width="9" height="7" rx="0.8" fill="currentColor" opacity="0.7"/>
        <rect x="2" y="2" width="3" height="1.5" rx="0.3" fill="currentColor" opacity="0.7"/>
        <path d="M8 12 L10 12 L9.5 11 L12 13 L9.5 15 L10 14 L8 14 Z" fill="#FBBF24"/>
      </svg>
    `,
    // 图标文件路径
    iconPath: '/wenest-icon.svg',
    faviconPath: '/wenest-icon.png',
  },

  // 窗口配置
  window: {
    title: 'WeNest - 微信文件整理工具',
    width: 1200,
    height: 800,
    minWidth: 800,
    minHeight: 600,
    center: true,
    resizable: true,
  },

  // 品牌文案
  copy: {
    tagline: '让文件整理变得简单高效',
    description: '专业的微信文件整理工具，一键扫描多层嵌套文件夹，智能分类整理各类文件',
    features: [
      '递归扫描多层文件夹',
      '智能文件类型识别',
      '双模式整理方案',
      '实时进度监控',
      '详细处理报告',
      '高级配置选项'
    ]
  }
};

// 导出常用的品牌元素
export const APP_NAME = BRAND_CONFIG.app.name;
export const APP_VERSION = BRAND_CONFIG.app.version;
export const APP_AUTHOR = BRAND_CONFIG.app.author;
export const PRIMARY_COLORS = BRAND_CONFIG.colors.primary;
export const ACCENT_COLORS = BRAND_CONFIG.colors.accent;