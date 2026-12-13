// TODO: I think I can just flash firmware on the pico, wire then map buttons to
// the gpio pins, then connect via usb https://gp2040-ce.info/web-configurator/menu-pages/gpio-pin-mapping
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub mod gui;
pub mod session;
pub mod utils;

use std::{
    mem::take,
    time::{Duration, Instant},
};

use egui_macroquad;
use macroquad::{miniquad::conf::Platform, prelude::*};
use shared::{EmulatorId, EmulatorState, config::load_config, structs::PendingDialog};
use spin_sleep::sleep_until;

use crate::{
    gui::{
        input::{detect_hot_keys, keybinding},
        menu::{show_emulation_menu, show_file_menu, show_settings_menu, show_status_section, show_tools_menu},
        windows::{
            set_data_directories, set_rewind_settings, show_controller_bindings, show_debugger_pages,
            show_destructive_action_popup, show_gif_settings, show_hotkey_bindings, show_lua_lab,
        },
    },
    session::Session,
    utils::UiState,
};

fn conf() -> Conf {
    let display = load_config().display;

    Conf {
        window_title: "Engram".to_string(),
        window_width: display.width.unwrap_or(1600),
        window_height: display.height.unwrap_or(1200),
        fullscreen: display.fullscreen,
        high_dpi: true,
        // apparantly vsync is kinda sorta togglelable in miniquad: https://docs.rs/miniquad/0.4.11/miniquad/conf/struct.Platform.html
        platform: Platform {
            swap_interval: Some(0),
            ..Default::default()
        },
        ..Default::default()
    }
}

// TODO: moved contents to several files, clean more later
#[macroquad::main(conf)]
async fn main() {
    let mut session = Session::new();
    let mut ui_state = UiState::new();

    egui_phosphor::add_to_fonts(&mut ui_state.fonts, egui_phosphor::Variant::Regular);
    ui_state.fonts.font_data.insert(
        "lua_icon".to_owned(),
        egui::FontData::from_static(include_bytes!("../icons/icomoon.ttf")).into(),
    );
    ui_state
        .fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .push("lua_icon".to_owned());

    loop {
        // i swear my pc wasnt overheating this badly even with vsync off,
        // limiting fixes that
        let fps_limit = Instant::now() + Duration::from_secs_f64(1.0 / 60.0);

        match session.save() {
            Err(err) => {
                session.toasts.warning(format!("Could not save: {err}"));
            }
            _ => {}
        };

        if is_quit_requested() {
            session.state = EmulatorState::Quit;
        }

        session.record_window_size();

        session.pause_on_minimize();

        let gamepad_update = session.drain_gamepad_events();

        if let (Some(connected), Some(text)) = (gamepad_update.connected, gamepad_update.event_text.as_ref()) {
            if connected {
                session.toasts.info(text)
            } else {
                session.toasts.warning(text)
            };
        }

        if let Some(text) = gamepad_update.active_text.as_ref() {
            session.toasts.warning(text);
        }

        let input_source_changed =
            session.detect_input_source(gamepad_update.last_pressed, ui_state.key_rebinding.is_some());

        detect_hot_keys(&mut session, &mut ui_state);

        let running = session.is_running() && !session.rewind_in_action;
        if let Some(emulator) = &mut session.emulator {
            emulator.set_rewind_running(running);
        }

        match session.state {
            EmulatorState::RomSelection => {
                if session.rom_dialog.is_none() {
                    session.rom_dialog = Some(PendingDialog::open_rom());
                }

                if let Some(dialog) = session.rom_dialog.as_ref().map(|dialog| dialog.poll())
                    && let Some(result) = dialog
                {
                    session.rom_dialog.take();
                    match result {
                        Some(rom_path) => {
                            session.gif.stop();

                            let ext = rom_path
                                .extension()
                                .and_then(|e| e.to_str())
                                .map(|e| e.to_ascii_lowercase())
                                .unwrap_or_default();

                            let return_state = session.take_return_state().unwrap();
                            match return_state {
                                EmulatorState::SwapDisc => {}
                                _ => {
                                    let mut session_error: Option<EmulatorId> = None;
                                    let mut error_message: Option<String> = None;
                                    match ext.as_str() {
                                        "gb" | "gbc" => match gb::GameBoySession::new_session(rom_path.clone()) {
                                            Ok(gameboy_session) => session.set_emulator(gameboy_session),
                                            Err(err) => {
                                                session_error = Some(EmulatorId::Gb);
                                                error_message = Some(err.to_string().to_lowercase());
                                            }
                                        },
                                        "gba" => match gba::GBASession::new_session(rom_path.clone()) {
                                            Ok(gba_session) => {
                                                session.set_emulator(gba_session);
                                                session.set_solar_sensor();
                                            }
                                            Err(err) => {
                                                session_error = Some(EmulatorId::Gba);
                                                error_message = Some(err.to_string().to_lowercase());
                                            }
                                        },
                                        _ => {}
                                    }

                                    if session_error.is_some() && session.state == EmulatorState::RomSelection {
                                        session.return_state = Some(return_state);
                                    } else if take(&mut session.pause_on_launch)
                                        || return_state == EmulatorState::Paused
                                    {
                                        session.state = EmulatorState::Paused
                                    } else if matches!(return_state, EmulatorState::Running | EmulatorState::Launch) {
                                        session.set_running();
                                    } else {
                                        session.state = return_state;
                                    }

                                    if let Some(session_error) = session_error
                                        && let Some(message) = error_message
                                    {
                                        session.toasts.warning(format!(
                                            "{} session could not start: {message}",
                                            session_error.to_name()
                                        ));
                                    } else {
                                        session.rom_path = Some(rom_path);
                                    }
                                }
                            }
                        }
                        _ => session.state = session.take_return_state().unwrap(),
                    }
                }
            }
            EmulatorState::Running if session.rewind_in_action => {
                session.pause();

                // more fun this way
                if let Some(emulator) = &mut session.emulator {
                    emulator.video_capture();
                    session.gif.capture(emulator.frontend_ref());
                }
            }
            EmulatorState::Running => {
                if session.run(gamepad_update.changed | input_source_changed | take(&mut ui_state.force_clear_inputs))
                    == EmulatorState::Paused
                {
                    session.set_paused();
                    if !take(&mut session.skip_toast) {
                        session.toasts.info("Emulator is paused");
                    }
                }

                session.apply_rumble();

                if let Some(emulator) = &session.emulator {
                    let frame = emulator.frontend_ref();
                    if emulator.frame_ready() {
                        session.gif.capture(frame);
                    }
                }
            }
            EmulatorState::Reset => {
                let state = if let Some(state) = session.take_return_state()
                    && state == EmulatorState::Paused
                {
                    state
                } else {
                    EmulatorState::Running
                };

                match session.reset() {
                    Err(err) => {
                        if !take(&mut session.skip_toast) {
                            session.toasts.warning(format!("Reset has failed: {err}"));
                        }
                    }
                    _ => {
                        if !take(&mut session.skip_toast) {
                            session.toasts.success("Emulator reset");
                        }
                    }
                }

                session.state = state;
            }
            EmulatorState::Quit => {
                session.gif.stop();
                let _ = session.save_configs();
                break;
            }
            EmulatorState::Launch => {
                // just so file dialog doesnt occur on launch, since it blocks
                // execution TODO: figure out what i wanna put here, leave
                // blank, render an image for this state, or something else?
                // so far open rom was the thing i came up with so far :(
            }
            EmulatorState::Paused => {
                session.pause();
                if let Some(emulator) = &session.emulator {
                    let frame = emulator.frontend_ref();
                    session.gif.capture(frame); // frame is coonstant but think of better way to handle pause + gif active later
                }
            }
            EmulatorState::BiosSelection => {
                // TODO: update for future emu; will do bios selection frontend stuff probably later when psx can
                // run all of megaman legends 1 + 2, megaman x 3-6, and tony hawk until then only openbios from the
                // pcsx-redux project or i just keep open bios as only option forever, think on this
            }
            EmulatorState::SwapDisc => {
                // Should also be running, something like swapping in disc
                // content
            }
        }

        egui_macroquad::ui(|root_ui| {
            let egui_ctx = &root_ui.ctx().clone();
            egui_ctx.set_pixels_per_point(screen_dpi_scale());

            let menu = egui::Panel::top("Menu Bar").show(root_ui, |ui| {
                egui_ctx.set_fonts(ui_state.fonts.clone());

                egui::MenuBar::new().ui(ui, |ui| {
                    show_file_menu(ui, &mut session);
                    show_emulation_menu(ui, &mut session, &mut ui_state);
                    show_tools_menu(ui, &mut session, &mut ui_state);
                    show_settings_menu(ui, &mut session, &mut ui_state);
                    show_status_section(ui, &mut session, &mut ui_state);
                });

                // dont feel like going back and conditionally adding toast
                // messages so clearing at the end will have to do
                if session.show_notifications {
                    session.toasts.show(egui_ctx);
                } else {
                    session.toasts.dismiss_all_toasts();
                }
            });

            if session.state == EmulatorState::Launch {
                egui::CentralPanel::default()
                    .frame(egui::Frame::NONE)
                    .show(root_ui, |ui| {
                        let response = ui
                            .allocate_response(ui.available_size(), egui::Sense::click())
                            .on_hover_cursor(egui::CursorIcon::PointingHand);

                        ui.painter().text(
                            response.rect.center(),
                            egui::Align2::CENTER_CENTER,
                            "Open ROM",
                            egui::FontId::proportional(28.0),
                            ui.visuals().text_color(),
                        );

                        if response.clicked() {
                            session.add_transient_state(EmulatorState::RomSelection);
                        }
                    });
            }

            show_controller_bindings(&egui_ctx, &mut session, &mut ui_state);
            show_hotkey_bindings(&egui_ctx, &mut session, &mut ui_state);
            keybinding(&mut session, &mut ui_state, &gamepad_update);

            set_data_directories(&egui_ctx, &mut session, &mut ui_state);
            set_rewind_settings(&egui_ctx, &mut session, &mut ui_state);
            show_destructive_action_popup(&egui_ctx, &mut session, &mut ui_state);
            show_gif_settings(&egui_ctx, &mut session, &mut ui_state);
            show_lua_lab(&egui_ctx, &mut session, &mut ui_state);
            show_debugger_pages(&egui_ctx, &mut session, &mut ui_state);

            if let Some(emulator) = session.emulator.as_mut() {
                emulator.set_top_height(menu.response.rect.height());
                if let Some(debugger) = emulator.debugger_mut()
                    && screen_width() > 1.0
                {
                    debugger.show_ui(root_ui);
                }

                if session.state == EmulatorState::RomSelection {
                    emulator.draw();
                }
            }
        });

        egui_macroquad::draw();

        if !session.is_running() || session.rewind_in_action {
            sleep_until(fps_limit);
        }

        next_frame().await;
    }
}
