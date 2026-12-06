#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use gpui_kit::component::TitleBar;
use gpui_kit::*;
use wintts_lib::platform::config;
use wintts_lib::ui::app::{
    OpenDocument, PlayPauseAction, SaveDocument, SaveDocumentAs, StopAction, WinTtsApp,
};
use wintts_lib::ui::icons::WinTtsAssets;

fn main() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .enable_all()
        .build()
        .expect("no se pudo crear el runtime de Tokio");
    let handle = runtime.handle().clone();

    std::thread::spawn(move || {
        runtime.block_on(async { std::future::pending::<()>().await });
    });

    gpui_kit::application()
        .with_assets(WinTtsAssets)
        .run(move |cx| {
            gpui_kit::init(cx);
            cx.bind_keys([
                KeyBinding::new("ctrl-s", SaveDocument, Some("WinTTS")),
                KeyBinding::new("ctrl-shift-s", SaveDocumentAs, Some("WinTTS")),
                KeyBinding::new("ctrl-o", OpenDocument, Some("WinTTS")),
                KeyBinding::new("ctrl-enter", PlayPauseAction, Some("WinTTS")),
                KeyBinding::new("escape", StopAction, Some("WinTTS")),
            ]);

            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();

            let (window_bounds, usar_medida_inicial) =
                config::resolve_window_bounds(860.0, 620.0, cx);
            let minimo = size(px(860.0), px(620.0));
            let window_min_size = cx
                .primary_display()
                .map_or(minimo, |monitor| minimo.min(&monitor.visible_bounds().size));
            let options = WindowOptions {
                window_bounds: Some(window_bounds),
                window_min_size: Some(window_min_size),
                app_id: Some("com.biglexj.wintts".into()),
                ..TitleBar::window_options()
            };

            if let Err(err) = gpui_kit::open_window(options, cx, move |window, cx| {
                #[cfg(windows)]
                if usar_medida_inicial {
                    window.on_next_frame(|window, cx| {
                        config::ajustar_marco_inicial(window, cx, 860.0, 620.0);
                    });
                }
                cx.new(|cx| WinTtsApp::new(handle.clone(), window, cx))
            }) {
                eprintln!("No se pudo abrir WinTTS: {err:#}");
                cx.quit();
            }
            cx.activate(true);
        });
}
