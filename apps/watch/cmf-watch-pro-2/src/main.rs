#![cfg_attr(target_os = "none", no_std)]
#![no_main]

use cmf_wp2_app::{Api, BUTTON};
use cmf_wp2_ui::{C, text};

cmf_wp2_app::entry!(main);
cmf_wp2_app::app_icon!();

fn main(mut api: &'static Api) -> i32 {
    let y = i32::from(api.height) / 2 - 12;
    loop {
        api.rect(0, 0, api.width, api.height, 0);
        text::centre(&mut api, C, y, "Hello, aether", 0xffff);
        api.show();
        if api.event(u32::MAX).is_some_and(|e| e.kind == BUTTON) {
            return 0;
        }
    }
}
