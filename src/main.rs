#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui::{self, ColorImage, Vec2, Pos2, Rect};
use screenshots::Screen;
use chrono::Local;
use std::sync::Arc;
use std::path::Path;
use image;

fn main() -> eframe::Result {
    env_logger::init();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([180.0, 60.0])
            .with_min_inner_size([200.0, 60.0])
            .with_resizable(true),
        ..Default::default()
    };
    eframe::run_native(
        "ScreamShoot 截图工具",
        options,
        Box::new(|cc| {
            setup_custom_fonts(&cc.egui_ctx);
            Ok(Box::new(ScreenshotApp::default()))
        }),
    )
}

// 将字体文件嵌入到程序中
const STSONG_FONT: &[u8] = include_bytes!("../STSong.ttf");

fn setup_custom_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    // 使用嵌入的字体数据
    fonts.font_data.insert(
        "STSong".to_owned(),
        egui::FontData::from_owned(STSONG_FONT.to_vec()).into(),
    );

    fonts.families.entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "STSong".to_owned());

    fonts.families.entry(egui::FontFamily::Monospace)
        .or_default()
        .push("STSong".to_owned());

    ctx.set_fonts(fonts);
    println!("✅ STSong字体已嵌入并加载成功");
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum SelectionState {
    None,
    Selecting,
    Selected,
}

struct ScreenshotApp {
    screenshot: Option<Arc<ColorImage>>,
    texture: Option<egui::TextureHandle>,
    save_path: String,
    // 框选状态
    selection_state: SelectionState,
    selection_start: Option<Pos2>,
    selection_end: Option<Pos2>,
    // 全屏截图用于框选
    fullscreen_screenshot: Option<Arc<ColorImage>>,
    fullscreen_texture: Option<egui::TextureHandle>,
    // 是否显示框选窗口
    show_selection_window: bool,
    // UI显示区域，用于坐标转换
    ui_display_rect: Option<Rect>,
    screens: Vec<Screen>,
    selected_screen: usize,
}

impl Default for ScreenshotApp {
    fn default() -> Self {
        let screens = Screen::all().unwrap_or_default();
        
        Self {
            screenshot: None,
            texture: None,
            save_path: "screenshot.png".to_string(),
            selection_state: SelectionState::None,
            selection_start: None,
            selection_end: None,
            fullscreen_screenshot: None,
            fullscreen_texture: None,
            show_selection_window: false,
            ui_display_rect: None,
            screens,
            selected_screen: 0,
        }
    }
}

impl ScreenshotApp {
    fn generate_filename(&self) -> String {
        let now = Local::now();
        format!("screenshot_{}.png", now.format("%Y%m%d_%H%M%S"))
    }

    fn take_fullscreen_screenshot(&mut self) {
        if let Some(screen) = self.screens.get(self.selected_screen) {
            match screen.capture() {
                Ok(image) => {
                    let width = image.width() as usize;
                    let height = image.height() as usize;
                    let pixels: Vec<egui::Color32> = image
                        .as_raw()
                        .chunks_exact(4)
                        .map(|chunk| egui::Color32::from_rgba_unmultiplied(chunk[0], chunk[1], chunk[2], chunk[3]))
                        .collect();

                    let color_image = ColorImage {
                        size: [width, height],
                        pixels,
                        source_size: Vec2::new(width as f32, height as f32),
                    };
                    self.screenshot = Some(Arc::new(color_image));

                    // 自动生成文件名并保存
                    self.save_path = self.generate_filename();
                    self.save_screenshot();
                    println!("✅ 全屏截图完成");
                }
                Err(e) => {
                    eprintln!("❌ 全屏截图失败: {}", e);
                }
            }
        }
    }

    fn start_selection_screenshot(&mut self) {
        // 先进行全屏截图
        if let Some(screen) = self.screens.get(self.selected_screen) {
            match screen.capture() {
                Ok(image) => {
                    let width = image.width() as usize;
                    let height = image.height() as usize;
                    let pixels: Vec<egui::Color32> = image
                        .as_raw()
                        .chunks_exact(4)
                        .map(|chunk| egui::Color32::from_rgba_unmultiplied(chunk[0], chunk[1], chunk[2], chunk[3]))
                        .collect();

                    let color_image = ColorImage {
                        size: [width, height],
                        pixels,
                        source_size: Vec2::new(width as f32, height as f32),
                    };
                    self.fullscreen_screenshot = Some(Arc::new(color_image));
                    self.selection_state = SelectionState::Selecting;
                    self.show_selection_window = true;
                    self.selection_start = None;
                    self.selection_end = None;

                    println!("✅ 全屏截图完成，进入框选模式，尺寸: {}x{}", width, height);
                }
                Err(e) => {
                    eprintln!("❌ 全屏截图失败: {}", e);
                }
            }
        }
    }

    fn save_screenshot(&mut self) {
        if let Some(screenshot) = &self.screenshot {
            let path = Path::new(&self.save_path);
            let width = screenshot.size[0] as u32;
            let height = screenshot.size[1] as u32;

            // 转换RGBA数据
            let rgba_data: Vec<u8> = screenshot
                .pixels
                .iter()
                .flat_map(|color| [color.r(), color.g(), color.b(), color.a()])
                .collect();

            match image::save_buffer(
                path,
                &rgba_data,
                width,
                height,
                image::ColorType::Rgba8,
            ) {
                Ok(_) => {
                    println!("✅ 截图已保存到: {}", self.save_path);
                }
                Err(e) => {
                    eprintln!("❌ 保存截图失败: {}", e);
                }
            }
        } else {
            eprintln!("❌ 没有截图可保存");
        }
    }
}

impl eframe::App for ScreenshotApp {
    fn update(&mut self, ctx: &egui::Context, frame: &mut eframe::Frame) {
        // 更新纹理
        if let Some(screenshot) = self.screenshot.take() {
            self.texture = Some(ctx.load_texture(
                "screenshot",
                screenshot,
                Default::default(),
            ));
        }

        // 更新全屏截图纹理（只在需要时更新，不移除原数据）
        if self.fullscreen_screenshot.is_some() && self.fullscreen_texture.is_none() {
            if let Some(fullscreen) = &self.fullscreen_screenshot {
                self.fullscreen_texture = Some(ctx.load_texture(
                    "fullscreen",
                    fullscreen.as_ref().clone(),
                    Default::default(),
                ));
            }
        }

        // 显示框选窗口
        if self.show_selection_window {
            self.show_selection_overlay(ctx, frame);
            return; // 框选模式时不显示主界面
        }

        // 简单的主界面 - 只显示两个按钮
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                // 全屏截图按钮
                if ui.add_sized([70.0, 20.0], egui::Button::new("📸 全屏")).clicked() {
                    self.take_fullscreen_screenshot();
                }

                ui.add_space(3.0);

                // 框选截图按钮
                if ui.add_sized([70.0, 20.0], egui::Button::new("🔲 框选")).clicked() {
                    self.start_selection_screenshot();
                }
                
                ui.add_space(5.0);
                
                // 显示最后保存的文件名（如果有的话）
                if !self.save_path.is_empty() && self.save_path != "screenshot.png" {
                    ui.small(&format!("已保存: {}", self.save_path));
                }
            });
        });
    }
}

impl ScreenshotApp {
    fn show_selection_overlay(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::new())
            .show(ctx, |ui| {
                let available_rect = ui.available_rect_before_wrap();

                // 存储UI显示区域，用于坐标转换
                self.ui_display_rect = Some(available_rect);

                // 处理鼠标输入
                let response = ui.allocate_rect(available_rect, egui::Sense::click_and_drag());

                if response.drag_started() {
                    self.selection_start = response.interact_pointer_pos();
                    self.selection_state = SelectionState::Selecting;
                }

                if response.dragged() {
                    self.selection_end = response.interact_pointer_pos();
                }

                if response.drag_stopped() {
                    if self.selection_start.is_some() && self.selection_end.is_some() {
                        self.selection_state = SelectionState::Selected;
                    }
                }

                // 绘制全屏截图作为背景
                if let Some(texture) = &self.fullscreen_texture {
                    let painter = ui.painter();
                    painter.image(
                        texture.id(),
                        available_rect,
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        egui::Color32::WHITE,
                    );

                    // 调试信息：显示UI矩形和纹理尺寸
                    println!("🖼️ UI显示区域: {:?}, 纹理尺寸: {:?}", available_rect, texture.size_vec2());
                }

                // 绘制选择区域
                if let (Some(start), Some(end)) = (self.selection_start, self.selection_end) {
                    let rect = Rect::from_two_pos(start, end);

                    // 绘制半透明遮罩
                    let painter = ui.painter();

                    // 上方遮罩
                    painter.rect_filled(
                        Rect::from_min_max(available_rect.min, Pos2::new(available_rect.max.x, rect.min.y)),
                        0.0,
                        egui::Color32::from_black_alpha(128),
                    );
                    // 下方遮罩
                    painter.rect_filled(
                        Rect::from_min_max(Pos2::new(available_rect.min.x, rect.max.y), available_rect.max),
                        0.0,
                        egui::Color32::from_black_alpha(128),
                    );
                    // 左侧遮罩
                    painter.rect_filled(
                        Rect::from_min_max(Pos2::new(available_rect.min.x, rect.min.y), Pos2::new(rect.min.x, rect.max.y)),
                        0.0,
                        egui::Color32::from_black_alpha(128),
                    );
                    // 右侧遮罩
                    painter.rect_filled(
                        Rect::from_min_max(Pos2::new(rect.max.x, rect.min.y), Pos2::new(available_rect.max.x, rect.max.y)),
                        0.0,
                        egui::Color32::from_black_alpha(128),
                    );

                    // 绘制选择区域边框
                    painter.rect_stroke(
                        rect,
                        0.0,
                        egui::Stroke::new(2.0, egui::Color32::RED),
                        egui::StrokeKind::Outside,
                    );

                    // 显示尺寸信息
                    let size_text = format!("{}x{}", rect.width() as i32, rect.height() as i32);
                    painter.text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        size_text,
                        egui::FontId::default(),
                        egui::Color32::WHITE,
                    );
                }

                // 显示提示信息
                let control_rect = Rect::from_min_size(Pos2::new(10.0, 10.0), Vec2::new(300.0, 100.0));
                ui.scope_builder(egui::UiBuilder::new().max_rect(control_rect), |ui| {
                        ui.vertical(|ui| {
                            ui.colored_label(egui::Color32::WHITE, "拖拽鼠标选择截图区域");
                            if self.selection_state == SelectionState::Selected {
                                if ui.button("✅ 确认截图").clicked() {
                                    self.finish_selection_screenshot();
                                }
                                if ui.button("❌ 取消").clicked() {
                                    self.show_selection_window = false;
                                    self.selection_state = SelectionState::None;
                                    self.fullscreen_screenshot = None;
                                    self.fullscreen_texture = None;
                                }
                            } else {
                                if ui.button("❌ 取消").clicked() {
                                    self.show_selection_window = false;
                                    self.selection_state = SelectionState::None;
                                    self.fullscreen_screenshot = None;
                                    self.fullscreen_texture = None;
                                }
                            }
                        });
                    }
                );

                // ESC键取消
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    self.show_selection_window = false;
                    self.selection_state = SelectionState::None;
                    self.fullscreen_screenshot = None;
                    self.fullscreen_texture = None;
                }
            });
    }

    fn finish_selection_screenshot(&mut self) {
        println!("🔍 开始处理框选截图...");

        if let (Some(start), Some(end), Some(fullscreen), Some(ui_display_rect)) =
            (self.selection_start, self.selection_end, &self.fullscreen_screenshot, self.ui_display_rect) {

            // 获取全屏截图的原始尺寸
            let full_width = fullscreen.size[0];
            let full_height = fullscreen.size[1];

            println!("🖼️ 全屏尺寸: {}x{}", full_width, full_height);
            println!("🖼️ UI显示区域: {:?}", ui_display_rect);

            // 选择区域的UI坐标
            let ui_rect = Rect::from_two_pos(start, end);
            println!("📐 UI选择区域: {:?}", ui_rect);

            // 计算UI显示区域与全屏截图的比例
            let scale_x = full_width as f32 / ui_display_rect.width();
            let scale_y = full_height as f32 / ui_display_rect.height();

            // 将UI坐标转换为屏幕坐标
            // 需要考虑UI坐标相对于显示区域的偏移
            let relative_x = ui_rect.min.x - ui_display_rect.min.x;
            let relative_y = ui_rect.min.y - ui_display_rect.min.y;

            let screen_x = (relative_x * scale_x).max(0.0) as i32;
            let screen_y = (relative_y * scale_y).max(0.0) as i32;
            let screen_width = (ui_rect.width() * scale_x).max(1.0) as u32;
            let screen_height = (ui_rect.height() * scale_y).max(1.0) as u32;

            println!("📐 比例: scale_x={:.2}, scale_y={:.2}", scale_x, scale_y);
            println!("📐 相对坐标: relative_x={:.2}, relative_y={:.2}", relative_x, relative_y);
            println!("📐 屏幕坐标: x={}, y={}, width={}, height={}", screen_x, screen_y, screen_width, screen_height);

            // 确保坐标在有效范围内
            let x = screen_x.max(0).min(full_width as i32 - 1);
            let y = screen_y.max(0).min(full_height as i32 - 1);
            let width = screen_width.min((full_width as i32 - x) as u32);
            let height = screen_height.min((full_height as i32 - y) as u32);

            println!("📐 最终裁剪坐标: x={}, y={}, width={}, height={}", x, y, width, height);

            if x >= 0 && y >= 0 && (x as usize) < full_width && (y as usize) < full_height && width > 0 && height > 0 {
                let mut cropped_pixels = Vec::new();
                let actual_width = width.min((full_width as i32 - x) as u32) as usize;
                let actual_height = height.min((full_height as i32 - y) as u32) as usize;

                println!("✂️ 实际裁剪尺寸: {}x{}", actual_width, actual_height);

                for row in 0..actual_height {
                    for col in 0..actual_width {
                        let src_x = x as usize + col;
                        let src_y = y as usize + row;
                        let index = src_y * full_width + src_x;

                        if index < fullscreen.pixels.len() {
                            cropped_pixels.push(fullscreen.pixels[index]);
                        } else {
                            // 如果超出范围，填充黑色像素
                            cropped_pixels.push(egui::Color32::BLACK);
                        }
                    }
                }

                if !cropped_pixels.is_empty() {
                    let cropped_image = ColorImage {
                        size: [actual_width, actual_height],
                        pixels: cropped_pixels,
                        source_size: Vec2::new(actual_width as f32, actual_height as f32),
                    };

                    self.screenshot = Some(Arc::new(cropped_image));
                    println!("✅ 框选截图完成！");

                    // 自动生成文件名并保存
                    self.save_path = self.generate_filename();
                    self.save_screenshot();
                } else {
                    println!("❌ 裁剪后的像素数组为空");
                }

                self.show_selection_window = false;
                self.selection_state = SelectionState::None;
                // 清理全屏截图数据
                self.fullscreen_screenshot = None;
                self.fullscreen_texture = None;
            } else {
                println!("❌ 选择区域无效: x={}, y={}, width={}, height={}, full_size={}x{}",
                    x, y, width, height, full_width, full_height);
                self.show_selection_window = false;
                self.selection_state = SelectionState::None;
                // 清理全屏截图数据
                self.fullscreen_screenshot = None;
                self.fullscreen_texture = None;
            }
        } else {
            println!("❌ 缺少必要的数据: start={:?}, end={:?}, fullscreen={}",
                self.selection_start.is_some(),
                self.selection_end.is_some(),
                self.fullscreen_screenshot.is_some());
            self.show_selection_window = false;
            self.selection_state = SelectionState::None;
            // 清理全屏截图数据
            self.fullscreen_screenshot = None;
            self.fullscreen_texture = None;
        }
    }
}
