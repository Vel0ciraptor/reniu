// RENIU Solar Platform — Web library entry point (SSR & Hydration)

pub mod app;
pub mod cotizador;

#[cfg(feature = "ssr")]
pub mod exchange_rate;

#[cfg(feature = "hydrate")]
#[wasm_bindgen::prelude::wasm_bindgen]
pub fn hydrate() {
    use crate::app::*;
    console_error_panic_hook::set_once();
    leptos::mount_to_body(App);
}

