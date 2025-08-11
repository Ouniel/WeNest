import React from 'react';

interface WeNestLogoProps {
  size?: number;
  className?: string;
  showText?: boolean;
  variant?: 'default' | 'white' | 'colored';
}

const WeNestLogo: React.FC<WeNestLogoProps> = ({ 
  size = 24, 
  className = '', 
  showText = false,
  variant = 'default'
}) => {
  const getColors = () => {
    switch (variant) {
      case 'white':
        return {
          folder: 'white',
          arrow: '#FBBF24'
        };
      case 'colored':
        return {
          folder: '#3B82F6',
          arrow: '#FBBF24'
        };
      default:
        return {
          folder: 'currentColor',
          arrow: '#FBBF24'
        };
    }
  };

  const colors = getColors();

  return (
    <div className={`flex items-center space-x-2 ${className}`}>
      <div className="relative">
        <svg 
          width={size} 
          height={size} 
          viewBox="0 0 24 24" 
          fill="none" 
          xmlns="http://www.w3.org/2000/svg"
        >
          {/* 文件夹图标 */}
          <rect x="3" y="8" width="10" height="8" rx="1" fill={colors.folder} opacity="0.9"/>
          <rect x="3" y="6" width="4" height="2" rx="0.5" fill={colors.folder} opacity="0.9"/>
          <rect x="5" y="4" width="9" height="7" rx="0.8" fill={colors.folder} opacity="0.7"/>
          <rect x="2" y="2" width="3" height="1.5" rx="0.3" fill={colors.folder} opacity="0.7"/>
          {/* 整理箭头 */}
          <path d="M8 12 L10 12 L9.5 11 L12 13 L9.5 15 L10 14 L8 14 Z" fill={colors.arrow}/>
        </svg>
      </div>
      {showText && (
        <div className="flex flex-col">
          <span className="font-bold text-lg">WeNest</span>
          <span className="text-xs opacity-75">文件整理工具</span>
        </div>
      )}
    </div>
  );
};

export default WeNestLogo;