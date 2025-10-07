/*
 * Copyright (c) 2024. DailyBeats
 * All rights reserved.
 */

use core::ffi::{c_char, CStr};

use crate::cstr;
use crate::plugin::clap_plugin;

pub const APD_EXT_AUDIO_BLOCK_UI: &CStr = cstr!("apd.audio.block.ui/1");

#[repr(C)]
#[derive(Debug, Clone)]
pub struct apd_audio_block_ui_info {
    pub show_title: bool,
    pub resizable: bool,
    pub logo: *const c_char,
}

unsafe impl Send for apd_audio_block_ui_info {}
unsafe impl Sync for apd_audio_block_ui_info {}

#[repr(C)]
#[derive(Debug, Copy, Clone)]
pub struct apd_audio_block_ui {
    pub get_info: Option<
        unsafe extern "C" fn(
            plugin: *const clap_plugin,
            info: *mut apd_audio_block_ui_info,
        ) -> bool,
    >,
}
