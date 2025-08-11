use tauri::{App, Manager};

pub fn setup_app(app: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    // 设置应用窗口
    let main_window = app.get_webview_window("main").unwrap();
    
    // 设置窗口标题
    main_window.set_title("WeNest - 微信文件整理工具")?;
    
    // 设置窗口最小尺寸
    main_window.set_min_size(Some(tauri::LogicalSize::new(800.0, 600.0)))?;
    
    // 居中显示窗口
    main_window.center()?;
    
    // 设置窗口图标（如果需要动态设置）
    // main_window.set_icon(tauri::Icon::Raw(include_bytes!("../icons/icon.png").to_vec()))?;
    
    println!("WeNest 应用启动完成！");
    println!("版本: v1.0.0");
    println!("作者: Estrella");
    
    Ok(())
}