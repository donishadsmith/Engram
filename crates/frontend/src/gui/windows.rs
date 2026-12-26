use std::path::PathBuf;

use egui::{Context, Ui};
use egui_phosphor::regular as icons;
use macroquad::window::screen_width;
use shared::{
    EmulatorId, EmulatorState,
    constants::ALLOWED_REWIND_CAPACITY,
    input::enums::InputType,
    script::ScriptRequest,
    structs::{PendingDialog, RewindType},
    utils::{centered_row, screenshot},
};

use crate::{
    session::Session,
    utils::{
        DataLocation, DestructiveAction, KeybindingTab, UiState, bindings_grid, delete_all_slots_with_toast,
        delete_slots_lua, delete_slots_with_toast, load_slots_lua, save_slots_lua, save_slots_with_toast,
        thin_separator,
    },
};

pub fn show_controller_bindings(egui_ctx: &Context, session: &mut Session, ui_state: &mut UiState) {
    egui::Window::new("Controller Bindings")
        .open(&mut session.show_key_bindings)
        .show(egui_ctx, |ui| {
            ui.horizontal(|ui| {
                if ui
                    .add(
                        egui::Button::new(format!("{}  Keyboard", icons::KEYBOARD))
                            .selected(ui_state.controller_keybinding_tab == KeybindingTab::Keyboard),
                    )
                    .clicked()
                {
                    ui_state.controller_keybinding_tab = KeybindingTab::Keyboard;
                }

                if session.latest_gamepad_id.is_some()
                    && ui
                        .add(
                            egui::Button::new(format!("{}  Controller", icons::GAME_CONTROLLER))
                                .selected(ui_state.controller_keybinding_tab == KeybindingTab::Gamepad),
                        )
                        .clicked()
                {
                    ui_state.controller_keybinding_tab = KeybindingTab::Gamepad;
                }
            });

            ui.separator();

            bindings_grid(
                ui,
                "Controller Bindings",
                &session.key_bindings,
                if ui_state.controller_keybinding_tab == KeybindingTab::Gamepad {
                    InputType::Gamepad
                } else {
                    InputType::Keyboard
                },
                &mut ui_state.key_rebinding,
                ui_state.target_key_id,
                &mut ui_state.restore_default_bindings,
                session.latest_gamepad_id.is_some(),
            );
        });
}

pub fn show_hotkey_bindings(egui_ctx: &Context, session: &mut Session, ui_state: &mut UiState) {
    egui::Window::new("Hotkey Bindings")
        .open(&mut session.show_hotkeys)
        .show(egui_ctx, |ui| {
            bindings_grid(
                ui,
                "Hotkey Bindings",
                &session.key_bindings,
                InputType::Keyboard,
                &mut ui_state.key_rebinding,
                ui_state.target_key_id,
                &mut ui_state.restore_default_bindings,
                session.latest_gamepad_id.is_some(),
            );
        });
}

pub fn set_data_directories(egui_ctx: &Context, session: &mut Session, ui_state: &mut UiState) {
    let mut flush_configs = false;
    let mut set_dirs = ui_state.set_dirs;

    egui::Window::new("Choose Data Locations")
        .open(&mut set_dirs)
        .show(egui_ctx, |ui| {
            folder_presentation(ui, session, ui_state, DataLocation::Data, false);
            folder_presentation(ui, session, ui_state, DataLocation::Image, false);
            folder_presentation(ui, session, ui_state, DataLocation::Video, true);
        });

    ui_state.set_dirs = set_dirs || ui_state.dir_dialog.is_some();

    if let Some((dir_location, dialog)) = &ui_state.dir_dialog {
        let dir_location = *dir_location;

        if let Some(result) = dialog.poll() {
            ui_state.dir_dialog.take();

            if let Some(path) = result {
                match dir_location {
                    DataLocation::Data => session.data_dirs.data_dir = path,
                    DataLocation::Image => session.data_dirs.image_dir = path,
                    DataLocation::Video => session.data_dirs.video_dir = path,
                }

                flush_configs = true;
            }
        }
    }

    // will flush other things too but good enough than the directories
    if flush_configs {
        let _ = session.save_configs();
    }
}

fn folder_presentation(
    ui: &mut Ui,
    session: &Session,
    ui_state: &mut UiState,
    location: DataLocation,
    add_space: bool,
) {
    if add_space {
        ui.add_space(8.0);
    }

    ui.label(egui::RichText::new(location.to_string()).size(16.0).strong());

    thin_separator(ui);

    let path = match location {
        DataLocation::Data => &session.data_dirs.data_dir,
        DataLocation::Image => &session.data_dirs.image_dir,
        DataLocation::Video => &session.data_dirs.video_dir,
    };

    folder_selection(ui, ui_state, path, location)
}

fn folder_selection(ui: &mut Ui, ui_state: &mut UiState, path: &PathBuf, location: DataLocation) {
    ui.horizontal(|ui| {
        if ui
            .add_enabled(ui_state.dir_dialog.is_none(), egui::Button::new("Set Location"))
            .clicked()
        {
            ui_state.dir_dialog = Some((location, PendingDialog::select_folder(path.to_path_buf())));
        }

        ui.add(egui::Label::new(path.display().to_string()).truncate());
    });
}

pub fn show_lua_lab(egui_ctx: &Context, session: &mut Session, ui_state: &mut UiState) {
    if screen_width() < 1.0 {
        return;
    }

    if session.lua_lab.opened {
        if let Some(emulator) = &mut session.emulator
            && let Some(script_engine) = emulator.script_engine()
        {
            if let Some(code) = session.lua_lab.show_ui(egui_ctx) {
                script_engine.load(code);
            }

            if session.lua_lab.take_termination_request() {
                script_engine.stop_scripts();
            }
        }
    };

    let mut apply_run_updates = false;
    let mut reset_request = false;
    if let Some(emulator) = &mut session.emulator
        && let Some(script_engine) = emulator.script_engine()
    {
        if script_engine.take_clear_request() {
            session.lua_lab.output.clear();
        }

        let lines = script_engine.take_output();
        if !lines.is_empty() {
            session.lua_lab.push_output(lines);
        }

        for request in script_engine.take_requests() {
            match request {
                ScriptRequest::Pause => {
                    // cant reuse functions for pause and running due to a
                    // classic borrow checker no no
                    emulator.take_debugger_snapshot();
                    session.state = EmulatorState::Paused;
                    session.lua_lab.push_output(vec!["emulator is paused".to_string()]);
                }
                ScriptRequest::Screenshot => match session.data_dirs.get_image_path() {
                    Ok(path) => {
                        screenshot(path);
                        session.lua_lab.push_output(vec!["screenshot saved".to_string()]);
                    }
                    Err(err) => session
                        .lua_lab
                        .push_output(vec![mlua::Error::RuntimeError(err).to_string()]),
                },
                ScriptRequest::StartGif => {
                    if !session.gif.is_recording() {
                        if emulator.frame_ready() {
                            match session.data_dirs.get_image_path() {
                                Ok(path) => {
                                    match session.gif.start(emulator.frontend_ref(), path) {
                                        Ok(_) => session.lua_lab.push_output(vec!["gif recording started".to_string()]),
                                        Err(_) => session.lua_lab.push_output(vec![
                                            mlua::Error::RuntimeError("gif failed to start".to_string()).to_string(),
                                        ]),
                                    };
                                }
                                Err(err) => session
                                    .lua_lab
                                    .push_output(vec![mlua::Error::RuntimeError(err.to_string()).to_string()]),
                            }
                        } else {
                            session.lua_lab.push_output(vec![
                                mlua::Error::RuntimeError("frame not ready; gif recording could not start".to_string())
                                    .to_string(),
                            ]);
                        }
                    }
                }
                ScriptRequest::StopGif => {
                    if session.gif.is_recording() {
                        session.gif.stop();
                        session.lua_lab.push_output(vec!["gif saved".to_string()]);
                    }
                }
                // not gonna lie, right now frontend logic for video is
                // literally copied from the gif logic probably need to refine
                // and consolidate logic later
                ScriptRequest::StartVideo => {
                    if !emulator.is_video_recording() {
                        if emulator.frame_ready() {
                            match session.data_dirs.get_video_path() {
                                Ok(path) => {
                                    match emulator.start_video(path) {
                                        Ok(_) => {
                                            session.lua_lab.push_output(vec!["video recording started".to_string()])
                                        }
                                        Err(_) => session.lua_lab.push_output(vec![
                                            mlua::Error::RuntimeError("video failed to start".to_string()).to_string(),
                                        ]),
                                    };
                                }
                                Err(err) => session
                                    .lua_lab
                                    .push_output(vec![mlua::Error::RuntimeError(err.to_string()).to_string()]),
                            }
                        } else {
                            session.lua_lab.push_output(vec![
                                mlua::Error::RuntimeError(
                                    "frame not ready; video recording could not start".to_string(),
                                )
                                .to_string(),
                            ]);
                        }
                    }
                }
                ScriptRequest::StopVideo => {
                    if emulator.is_video_recording() {
                        match emulator.stop_video() {
                            Ok(_) => session.lua_lab.push_output(vec!["mp4 saved".to_string()]),
                            Err(err) => session.lua_lab.push_output(vec![err.to_string()]),
                        };
                    }
                }
                ScriptRequest::Reset => {
                    reset_request = true;
                    session.lua_lab.push_output(vec!["emulator reset".to_string()]);
                    session.skip_toast = true;
                }
                ScriptRequest::StepInstruction | ScriptRequest::StepFrame => session.pending_steps.push_back(request),
                ScriptRequest::Resume => {
                    session.state = EmulatorState::Running;
                    apply_run_updates = true;
                    session.lua_lab.push_output(vec!["emulator is running".to_string()]);
                    session.skip_toast = true;
                }
                ScriptRequest::SaveState(slot) => {
                    let (mut message, success) = save_slots_lua(emulator, slot as usize, true);
                    if !success {
                        message = mlua::Error::RuntimeError(message).to_string();
                    }

                    session.lua_lab.push_output(vec![message]);
                }
                ScriptRequest::LoadState(slot) => {
                    let (mut message, success) = load_slots_lua(emulator, slot as usize, true);
                    if !success {
                        message = mlua::Error::RuntimeError(message).to_string();
                    }

                    session.lua_lab.push_output(vec![message]);
                }
                ScriptRequest::DeleteState(slot) => {
                    let (mut message, success) = delete_slots_lua(emulator, slot as usize, true);
                    if !success {
                        message = mlua::Error::RuntimeError(message).to_string();
                    }

                    session.lua_lab.push_output(vec![message]);
                }
                ScriptRequest::CloseDebugger => {
                    let emulator_id = emulator.id();
                    if let Some(debugger) = emulator.debugger_mut()
                        && debugger.active()
                    {
                        debugger.toggle(session.last_debug_page.get(&emulator_id).copied());
                    }
                }
                // adding debug controls just because i can and for no other
                // practical reason
                ScriptRequest::OpenDebugger(debug_page) => {
                    if let Some(debugger) = emulator.debugger_mut() {
                        if let Some(debug_page) = debug_page
                            && debugger.available_pages().contains(&debug_page)
                        {
                            if !debugger.active() {
                                ui_state.debug_toggled = true;
                                session.last_debug_page.insert(emulator.id(), debug_page);
                            } else if debugger.active() && !debugger.visible(debug_page) {
                                debugger.toggle(Some(debug_page));
                                session.last_debug_page.insert(emulator.id(), debug_page);
                            }
                        } else {
                            let available_pages: Vec<String> = debugger
                                .available_pages()
                                .iter()
                                .map(|page| format!("'{}'", page.to_simple_str()))
                                .collect();
                            session.lua_lab.push_output(vec![format!(
                                "only the following pages are available: {}",
                                available_pages.join(", ")
                            )])
                        }
                    } else {
                        session.lua_lab.push_output(vec!["no debuggers available".to_string()]);
                    }
                }
                ScriptRequest::Speed(speed) => {
                    let old_speed = session.speed;
                    session.speed = speed;

                    if old_speed != session.speed {
                        session
                            .lua_lab
                            .push_output(vec![format!("emulator set to {speed} speed")]);
                    }
                }
                // literally added due to headache inducing fast forward music
                ScriptRequest::Volume(volume) => {
                    session.master_volume = volume;
                }
                ScriptRequest::ChangeRewind(rewind_type) => {
                    session.rewind_type = rewind_type;
                    emulator.update_rewind_type(rewind_type);
                }
                ScriptRequest::RewindCapacity(emulator_id, capacity) => match emulator_id {
                    EmulatorId::Gb => session.system_rewind_capacity.gameboy = capacity,
                    EmulatorId::Gba => session.system_rewind_capacity.gba = capacity,
                },
            }
        }

        // executed outside for loop for one step per next frame await
        if let Some(request) = session.pending_steps.pop_front() {
            if session.state != EmulatorState::Paused {
                session.pending_steps.clear();
                session.lua_lab.push_output(vec![
                    mlua::Error::RuntimeError("emulator must be paused to step".to_string()).to_string(),
                ])
            } else {
                match request {
                    ScriptRequest::StepInstruction => {
                        emulator.step_instruction(session.master_volume);
                    }
                    ScriptRequest::StepFrame => {
                        emulator.step_frame(session.master_volume);
                    }
                    _ => {}
                }
            }
        }

        if reset_request && session.state != EmulatorState::Reset {
            session.add_transient_state(EmulatorState::Reset);
        }

        if let Some(emulator) = session.emulator.as_mut() {
            emulator.script_engine().map(|engine| engine.step_completed());
        }
    }

    if apply_run_updates {
        session.reset_fps();
        session.update_frame_deadline();
    }
}

pub fn show_gif_settings(egui_ctx: &Context, session: &mut Session, ui_state: &mut UiState) {
    egui::Window::new("GIF Settings")
        .open(&mut ui_state.open_gif_settings)
        .show(egui_ctx, |ui| {
            egui::Grid::new("GIF Settings").num_columns(1).show(ui, |ui| {
                ui.add(egui::Slider::new(&mut session.gif.every_n_frame, 1..=10).text("Keep 1 in every n frames."));

                ui.end_row();

                ui.add(egui::Slider::new(&mut session.gif.delay, 1..=20).text("Frame delay (1/100 s)."));

                ui.end_row();

                if let Some(emulator) = &session.emulator {
                    let fps = 100.0 / session.gif.delay as f64;
                    let speed = fps * session.gif.every_n_frame as f64 / emulator.refresh_rate();

                    ui.label(format!("Playback: {fps:.2} FPS ({speed:.2}x)"));
                    ui.end_row();
                }

                if ui
                    .add_enabled(
                        session.emulator.is_some() && session.rom_dialog.is_none(),
                        egui::Button::new("Start Recording"),
                    )
                    .on_disabled_hover_text("Accessible when ROM is loaded")
                    .clicked()
                {
                    ui_state.start_gif_recording = true;
                }
            });
        });

    if ui_state.start_gif_recording {
        if let Some(emulator) = &session.emulator {
            match session.data_dirs.get_image_path() {
                Ok(path) => {
                    match session.gif.start(emulator.frontend_ref(), path) {
                        Ok(_) => session.toasts.success("GIF recording started"),
                        Err(_) => session.toasts.error("GIF failed to start"),
                    };
                }
                Err(err) => {
                    session.toasts.warning(err);
                }
            }
        }

        ui_state.start_gif_recording = false;
        ui_state.open_gif_settings = false;
    }
}

pub fn set_rewind_settings(egui_ctx: &Context, session: &mut Session, ui_state: &mut UiState) {
    egui::Window::new("Rewind Capacity")
        .open(&mut ui_state.open_rewind_settings)
        .show(egui_ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Rewind by: ").size(16.0).strong());
                ui.radio_value(&mut session.rewind_type, RewindType::Frames, "Frames");
                ui.radio_value(&mut session.rewind_type, RewindType::Seconds, "Seconds");
            });

            thin_separator(ui);
            ui.add_space(8.0);

            rewind_system_option("Game Boy", ui, &mut session.system_rewind_capacity.gameboy, true);
            rewind_system_option("Game Boy Advance", ui, &mut session.system_rewind_capacity.gba, false);
        });
}

fn rewind_system_option(system_name: &str, ui: &mut Ui, capacity: &mut usize, add_space: bool) {
    ui.label(egui::RichText::new(system_name).size(16.0).strong());

    thin_separator(ui);

    select_rewind_capacity(ui, capacity);

    if add_space {
        ui.add_space(8.0);
    }
}

// yeah im too lazy to chang the time in cases where frames are being used lmao so 5 is just gonna be 5 seconds when it
// rewinds by seconds and its gonna be 5/60 seccnds on frames
fn select_rewind_capacity(ui: &mut Ui, value: &mut usize) {
    const OPTIONS: [&str; 15] = [
        "Off", "5", "15", "30", "60", "120", "180", "240", "300", "400", "500", "600", "700", "800", "900",
    ];

    ui.horizontal_wrapped(|ui| {
        for (index, label) in ALLOWED_REWIND_CAPACITY.iter().zip(OPTIONS) {
            ui.selectable_value(value, *index, label);
        }
    });
}

pub fn show_destructive_action_popup(egui_ctx: &Context, session: &mut Session, ui_state: &mut UiState) {
    // i think these are mostly, kinda centered? horizontal_centered didnt work
    // as expected, learn that later
    if let Some(action) = ui_state.destructive_action
        && let Some(emulator) = &mut session.emulator
    {
        let mut add_transient_state = false;
        egui::Window::new(
            egui::RichText::new(format!("{}  Destructive Action", icons::WARNING))
                .strong()
                .color(egui::Color32::YELLOW),
        )
        .collapsible(false)
        .resizable(false)
        .show(egui_ctx, |ui| {
            let message = match action {
                DestructiveAction::Overwrite(slot) => format!("Overwrite save slot {slot}?"),
                DestructiveAction::Delete(slot) => format!("Delete save slot {slot}?"),
                DestructiveAction::DeleteAll => "Delete all save states?".to_string(),
                DestructiveAction::Reset => "Hard reset game?".to_string(),
            };

            ui.vertical_centered(|ui| ui.label(egui::RichText::new(message).strong()));
            ui.add_space(10.0);

            centered_row(ui, "destructive_options", |ui| {
                ui.horizontal(|ui| {
                    if ui.button(egui::RichText::new("Yes").strong()).clicked() {
                        match action {
                            DestructiveAction::Overwrite(slot) => {
                                save_slots_with_toast(emulator, &mut session.toasts, slot)
                            }
                            DestructiveAction::Delete(slot) => {
                                delete_slots_with_toast(emulator, &mut session.toasts, slot)
                            }
                            DestructiveAction::DeleteAll => delete_all_slots_with_toast(emulator, &mut session.toasts),
                            DestructiveAction::Reset => {
                                add_transient_state = true;
                            }
                        };

                        ui_state.destructive_action = None;
                    }

                    ui.add_space(20.0);

                    if ui.button(egui::RichText::new("No").strong()).clicked() {
                        ui_state.destructive_action = None;
                    }
                });
            });
        });

        if add_transient_state {
            session.add_transient_state(EmulatorState::Reset);
        }
    }
}

pub fn show_debugger_pages(egui_ctx: &Context, session: &mut Session, ui_state: &mut UiState) {
    let Some(emulator) = &mut session.emulator else {
        return;
    };
    let emulator_id = emulator.id();
    if let Some(debugger) = emulator.debugger_mut()
        && debugger.active()
    {
        egui::Window::new("Debuggers")
            .default_width(150.0)
            .collapsible(true)
            .show(egui_ctx, |ui| {
                ui.vertical(|ui| {
                    for debug_page in debugger.available_pages() {
                        let clicked = ui
                            .selectable_label(debugger.visible(debug_page), debug_page.to_str())
                            .clicked();

                        if clicked && !debugger.visible(debug_page) {
                            debugger.toggle(Some(debug_page));
                            let _ = session.last_debug_page.insert(emulator_id, debug_page);
                        }
                    }
                });
            });
    }

    if ui_state.debug_toggled {
        session.toggle_debug_mode();
        ui_state.debug_toggled = false;
    }
}
