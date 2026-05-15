#![windows_subsystem = "windows"]

use eframe::egui;
use std::ffi::c_void;
use std::sync::{
    atomic::{AtomicBool, AtomicU8, Ordering},
    Arc,
};
use std::thread;
use std::time::Duration;
use windows::{
    core::*,
    Win32::Foundation::*,
    Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryA},
    Win32::UI::WindowsAndMessaging::*,
};


#[repr(C)]
struct AccentPolicy {
    accent_state: u32,
    accent_flags: u32,
    gradient_color: u32,
    animation_id: u32,
}

#[repr(C)]
struct WindowCompositionAttribData {
    attrib: u32,
    pv_data: *mut c_void,
    cb_data: usize,
}

const WCA_ACCENT_POLICY: u32 = 19;
const ACCENT_DISABLED: u32 = 0; 
const ACCENT_ENABLE_ACRYLICBLURBEHIND: u32 = 4; 

type SetWindowCompositionAttribute =
    unsafe extern "system" fn(HWND, *mut WindowCompositionAttribData) -> BOOL;

fn main() -> eframe::Result<()> {
    
    let is_active = Arc::new(AtomicBool::new(true));
    let alpha_value = Arc::new(AtomicU8::new(10)); 
    let is_dark_tint = Arc::new(AtomicBool::new(false)); 

    
    let is_active_bg = is_active.clone();
    let alpha_bg = alpha_value.clone();
    let is_dark_tint_bg = is_dark_tint.clone();
    
    thread::spawn(move || {
        let user32 = unsafe { LoadLibraryA(s!("user32.dll")).unwrap() };
        let set_window_composition_attribute_ptr =
            unsafe { GetProcAddress(user32, s!("SetWindowCompositionAttribute")) };

        let swca: SetWindowCompositionAttribute =
            unsafe { std::mem::transmute(set_window_composition_attribute_ptr.unwrap()) };

        loop {
            let active = is_active_bg.load(Ordering::Relaxed);
            let alpha = alpha_bg.load(Ordering::Relaxed);
            let dark_tint = is_dark_tint_bg.load(Ordering::Relaxed);

            unsafe {
                let mut hwnd = FindWindowExA(HWND(0), HWND(0), s!("CabinetWClass"), PCSTR::null());
                while hwnd.0 != 0 {
                    apply_liquid_glass(hwnd, swca, active, alpha, dark_tint);
                    hwnd = FindWindowExA(HWND(0), hwnd, s!("CabinetWClass"), PCSTR::null());
                }
            }
            thread::sleep(Duration::from_millis(150));
        }
    });

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([260.0, 190.0]) 
            .with_resizable(false),
        ..Default::default()
    };

    eframe::run_native(
        "hazed",
        options,
        Box::new(|_cc| Box::new(HazedApp { is_active, alpha_value, is_dark_tint })),
    )
}

unsafe fn apply_liquid_glass(hwnd: HWND, swca: SetWindowCompositionAttribute, active: bool, alpha: u8, dark_tint: bool) {
    let policy = if active {
        
        let base_color = if dark_tint { 0x00000000 } else { 0x00FFFFFF };
        let color_with_alpha = ((alpha as u32) << 24) | base_color;

        AccentPolicy {
            accent_state: ACCENT_ENABLE_ACRYLICBLURBEHIND,
            accent_flags: 2,
            gradient_color: color_with_alpha, 
            animation_id: 0,
        }
    } else {
        AccentPolicy {
            accent_state: ACCENT_DISABLED,
            accent_flags: 0,
            gradient_color: 0,
            animation_id: 0,
        }
    };

    let mut data = WindowCompositionAttribData {
        attrib: WCA_ACCENT_POLICY,
        pv_data: &policy as *const _ as *mut c_void,
        cb_data: std::mem::size_of::<AccentPolicy>(),
    };

    swca(hwnd, &mut data);
}


struct HazedApp {
    is_active: Arc<AtomicBool>,
    alpha_value: Arc<AtomicU8>,
    is_dark_tint: Arc<AtomicBool>,
}

impl eframe::App for HazedApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        
        ctx.set_visuals(egui::Visuals::light());

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(10.0);
                ui.heading("💧 hazed");
                ui.add_space(5.0);
                
                let mut active = self.is_active.load(Ordering::Relaxed);
                
                if ui.add(egui::SelectableLabel::new(active, if active { "🟢 ENCENDIDO" } else { "🔴 APAGADO" })).clicked() {
                    active = !active;
                    self.is_active.store(active, Ordering::Relaxed);
                }

                ui.add_space(15.0);

                
                ui.label("Opacidad del Cristal");
                let mut current_alpha = self.alpha_value.load(Ordering::Relaxed);
                
                if ui.add(egui::Slider::new(&mut current_alpha, 0..=255).show_value(true)).changed() {
                    self.alpha_value.store(current_alpha, Ordering::Relaxed);
                }

                ui.add_space(10.0);

                
                ui.label("Tinte del Cristal");
                let mut is_dark = self.is_dark_tint.load(Ordering::Relaxed);
                
                ui.horizontal(|ui| {
                    
                    let total_width = ui.available_width();
                    ui.add_space((total_width - 130.0) / 2.0); 

                    if ui.radio_value(&mut is_dark, false, "⚪ Hielo").clicked() {
                        self.is_dark_tint.store(is_dark, Ordering::Relaxed);
                    }
                    ui.add_space(10.0);
                    if ui.radio_value(&mut is_dark, true, "⚫ Humo").clicked() {
                        self.is_dark_tint.store(is_dark, Ordering::Relaxed);
                    }
                });
            });
        });
    }
}