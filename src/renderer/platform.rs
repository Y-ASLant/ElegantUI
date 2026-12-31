//! Adapted from GPUI 0.3.0 platform forwarding signatures (Apache-2.0).
//! ElegantUI owns frame submission and Windows presentation cleanup.
//! Applications keep the official Kit types throughout.
use anyhow::Result;
use futures::channel::oneshot;
use gpui_kit::*;
use raw_window_handle::{
    DisplayHandle, HandleError, HasDisplayHandle, HasWindowHandle, WindowHandle as RawHandle,
};
use smallvec::SmallVec;
use std::{
    ffi::OsString,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

pub fn application() -> Application {
    Application::with_platform(Rc::new(Desktop {
        inner: gpui_kit::platform::current_platform(false),
    }))
}

struct Desktop {
    inner: Rc<dyn Platform>,
}
struct Host {
    #[cfg(windows)]
    output: Option<Rc<super::d3d11::Output>>,
    inner: Box<dyn PlatformWindow>,
}

#[cfg(windows)]
impl Drop for Host {
    fn drop(&mut self) {
        if self.output.is_some() && !std::thread::panicking() {
            // GPUI 0.3 also resizes its own D3D11 target behind our composition
            // layer. We never present to that shared context, so the driver can
            // retain queued resources from each closed HWND. Submit once at
            // teardown, while the upper layer still covers the window. An empty
            // scene avoids passing our atlas tiles to the platform renderer.
            self.inner.draw(&Scene::default());
        }
    }
}

impl HasWindowHandle for Host {
    fn window_handle(&self) -> std::result::Result<RawHandle<'_>, HandleError> {
        self.inner.window_handle()
    }
}

impl HasDisplayHandle for Host {
    fn display_handle(&self) -> std::result::Result<DisplayHandle<'_>, HandleError> {
        self.inner.display_handle()
    }
}

macro_rules! forward {
    ($( $(#[$attr:meta])* fn $method:ident (&$receiver:ident $(, $arg:ident: $ty:ty)*) $(-> $out:ty)?; )*) => {
        $( $(#[$attr])* fn $method(&self $(, $arg: $ty)*) $(-> $out)? {
            self.inner.$method($($arg),*)
        })*
    }
}

impl Platform for Desktop {
    fn open_window(
        &self,
        handle: AnyWindowHandle,
        options: WindowParams,
    ) -> Result<Box<dyn PlatformWindow>> {
        let inner = self.inner.open_window(handle, options)?;
        #[cfg(windows)]
        let output = super::d3d11::Output::new(handle.window_id(), &*inner)
            .map_err(|error| {
                log::warn!("Using the system presentation device: {error:#}");
            })
            .ok();
        Ok(Box::new(Host {
            #[cfg(windows)]
            output,
            inner,
        }))
    }
    forward! {
        fn platform_info(&self) -> PlatformInfo;
        fn background_executor(&self) -> BackgroundExecutor;
        fn foreground_executor(&self) -> ForegroundExecutor;
        fn text_system(&self) -> Arc<dyn PlatformTextSystem>;
        fn run(&self, on_finish_launching: Box<dyn 'static + FnOnce()>);
        fn quit(&self);
        fn set_initial_windowing(&self, request: WindowingRequest);
        fn request_windowing(&self, request: WindowingRequest) -> Task<anyhow::Result<()>>;
        fn restart(&self, binary_path: Option<PathBuf>, arguments: Vec<OsString>);
        fn activate(&self, ignoring_other_apps: bool);
        fn set_activation_policy(&self, policy: ActivationPolicy);
        fn hide(&self);
        fn hide_other_apps(&self);
        fn unhide_other_apps(&self);
        fn displays(&self) -> Vec<Rc<dyn PlatformDisplay>>;
        fn primary_display(&self) -> Option<Rc<dyn PlatformDisplay>>;
        fn on_displays_changed(&self, callback: Box<dyn FnMut()>);
        fn active_window(&self) -> Option<AnyWindowHandle>;
        fn window_stack(&self) -> Option<Vec<AnyWindowHandle>>;
        fn is_screen_capture_supported(&self) -> bool;
        fn screen_capture_sources(&self) -> oneshot::Receiver<anyhow::Result<Vec<Rc<dyn ScreenCaptureSource>>>>;
        fn window_appearance(&self) -> WindowAppearance;
        fn set_window_appearance(&self, appearance: Option<WindowAppearance>);
        fn button_layout(&self) -> Option<WindowButtonLayout>;
        fn text_scale_factor(&self) -> f32;
        fn on_text_scale_factor_change(&self, callback: Box<dyn FnMut()>);
        fn open_url(&self, url: &str);
        fn on_open_urls(&self, callback: Box<dyn FnMut(Vec<String>)>);
        fn register_url_scheme(&self, url: &str) -> Task<Result<()>>;
        fn prompt_for_paths(&self, options: PathPromptOptions) -> oneshot::Receiver<Result<Option<Vec<PathBuf>>>>;
        fn prompt_for_new_path(&self, directory: &Path, suggested_name: Option<&str>) -> oneshot::Receiver<Result<Option<PathBuf>>>;
        fn can_select_mixed_files_and_dirs(&self) -> bool;
        fn reveal_path(&self, path: &Path);
        fn open_with_system(&self, path: &Path);
        fn on_quit(&self, callback: Box<dyn FnMut() -> bool>);
        fn on_reopen(&self, callback: Box<dyn FnMut()>);
        fn on_system_sleep(&self, callback: Box<dyn FnMut()>);
        fn on_system_wake(&self, callback: Box<dyn FnMut()>);
        fn on_app_lifecycle(&self, callback: Box<dyn FnMut(AppLifecyclePhase)>);
        fn on_memory_warning(&self, callback: Box<dyn FnMut()>);
        fn gestures(&self) -> Option<Rc<dyn PlatformGestures>>;
        fn set_menus(&self, menus: Vec<Menu>, keymap: &Keymap);
        fn get_menus(&self) -> Option<Vec<OwnedMenu>>;
        fn set_dock_menu(&self, menu: Vec<MenuItem>, keymap: &Keymap);
        fn perform_dock_menu_action(&self, action: usize);
        fn add_recent_document(&self, path: &Path);
        fn update_jump_list(&self, menus: Vec<MenuItem>, entries: Vec<SmallVec<[PathBuf; 2]>>) -> Task<Vec<SmallVec<[PathBuf; 2]>>>;
        fn on_app_menu_action(&self, callback: Box<dyn FnMut(&dyn Action)>);
        fn on_will_open_app_menu(&self, callback: Box<dyn FnMut()>);
        fn on_validate_app_menu_command(&self, callback: Box<dyn FnMut(&dyn Action) -> bool>);
        fn debug_state(&self) -> serde_json::Value;
        fn thermal_state(&self) -> ThermalState;
        fn on_thermal_state_change(&self, callback: Box<dyn FnMut()>);
        fn prevent_idle_sleep(&self, reason: &str) -> Task<Result<ActivityGuard>>;
        fn power_mode(&self) -> PowerMode;
        fn on_power_mode_change(&self, callback: Box<dyn FnMut()>);
        fn set_app_identity(&self, identifier: &str, name: &str);
        fn show_system_notification(&self, notification: SystemNotification);
        fn dismiss_system_notification(&self, tag: &str) -> Task<()>;
        fn on_system_notification_response(&self, callback: Box<dyn FnMut(SystemNotificationResponse)>);
        fn compositor_name(&self) -> &'static str;
        fn graphical_environment(&self) -> Option<GraphicalEnvironment>;
        fn app_path(&self) -> Result<PathBuf>;
        fn path_for_auxiliary_executable(&self, name: &str) -> Result<PathBuf>;
        fn set_cursor_style(&self, style: CursorStyle);
        fn hide_cursor_until_mouse_moves(&self);
        fn is_cursor_visible(&self) -> bool;
        fn should_auto_hide_scrollbars(&self) -> bool;
        fn read_from_clipboard(&self) -> Option<ClipboardItem>;
        fn write_to_clipboard(&self, item: ClipboardItem);
        fn read_from_clipboard_async(&self) -> Task<Result<Option<ClipboardItem>, ClipboardReadError>>;
        #[cfg(any(target_os = "linux", target_os = "freebsd"))] fn read_from_primary(&self) -> Option<ClipboardItem>;
        #[cfg(any(target_os = "linux", target_os = "freebsd"))] fn write_to_primary(&self, item: ClipboardItem);
        #[cfg(target_os = "macos")] fn read_from_find_pasteboard(&self) -> Option<ClipboardItem>;
        #[cfg(target_os = "macos")] fn write_to_find_pasteboard(&self, item: ClipboardItem);
        fn write_credentials(&self, url: &str, username: &str, password: &[u8]) -> Task<Result<()>>;
        #[cfg(target_os = "macos")] fn write_credentials_if_not_exists(&self, url: &str, username: &str, password: &[u8]) -> Task<Result<bool>>;
        fn read_credentials(&self, url: &str) -> Task<Result<Option<(String, Vec<u8>)>>>;
        fn delete_credentials(&self, url: &str) -> Task<Result<()>>;
        fn keyboard_layout(&self) -> Box<dyn PlatformKeyboardLayout>;
        fn keyboard_mapper(&self) -> Rc<dyn PlatformKeyboardMapper>;
        fn on_keyboard_layout_change(&self, callback: Box<dyn FnMut()>);
    }
}

impl PlatformWindow for Host {
    fn prepare_frame(&self) -> bool {
        let refresh = self.inner.prepare_frame();
        #[cfg(windows)]
        if let Some(output) = &self.output {
            return output.prepare(&*self.inner) || refresh;
        }
        refresh
    }
    fn background_appearance(&self) -> WindowBackgroundAppearance {
        // GPUI uses this to decide whether subpixel glyphs are supported.
        // The actual clear color still comes from the native window in draw().
        #[cfg(windows)]
        if self
            .output
            .as_ref()
            .is_some_and(|o| o.renderer.borrow().backdrop[3] > 0.)
        {
            return WindowBackgroundAppearance::Opaque;
        }
        self.inner.background_appearance()
    }
    fn sprite_atlas(&self) -> Arc<dyn PlatformAtlas> {
        #[cfg(windows)]
        if let Some(output) = &self.output {
            return output.renderer.borrow().sprite_atlas();
        }
        self.inner.sprite_atlas()
    }
    fn gpu_specs(&self) -> Option<GpuSpecs> {
        #[cfg(windows)]
        if let Some(output) = &self.output {
            return output.renderer.borrow().gpu_specs().ok();
        }
        self.inner.gpu_specs()
    }
    fn draw(&self, scene: &Scene) {
        #[cfg(feature = "ui-tests")]
        crate::motion::trace::mark("draw");
        super::zoom::submit(scene, |s| {
            #[cfg(windows)]
            if let Some(output) = &self.output {
                return output.draw(s, self.inner.background_appearance());
            }
            self.inner.draw(s)
        });
    }
    #[cfg(feature = "ui-tests")]
    fn render_to_image(&self, scene: &Scene) -> Result<image::RgbaImage> {
        super::zoom::submit(scene, |s| {
            #[cfg(windows)]
            if let Some(output) = &self.output {
                return output
                    .renderer
                    .borrow_mut()
                    .render_to_image(s, self.inner.background_appearance());
            }
            self.inner.render_to_image(s)
        })
    }
    fn resize(&mut self, size: Size<Pixels>) {
        self.inner.resize(size)
    }
    fn set_input_handler(&mut self, input_handler: PlatformInputHandler) {
        self.inner.set_input_handler(input_handler)
    }
    fn take_input_handler(&mut self) -> Option<PlatformInputHandler> {
        self.inner.take_input_handler()
    }
    fn set_text_input_configuration(&mut self, configuration: TextInputConfiguration) {
        self.inner.set_text_input_configuration(configuration)
    }
    fn set_title(&mut self, title: &str) {
        self.inner.set_title(title)
    }
    unsafe fn attach_native_view(
        &self,
        id: NativeViewId,
        view: std::ptr::NonNull<std::ffi::c_void>,
    ) -> Option<Box<dyn std::any::Any>> {
        unsafe { self.inner.attach_native_view(id, view) }
    }
    fn set_edited(&mut self, edited: bool) {
        self.inner.set_edited(edited)
    }
    fn set_app_id(&mut self, app_id: &str) {
        self.inner.set_app_id(app_id)
    }
    fn map_window(&mut self) -> anyhow::Result<()> {
        self.inner.map_window()
    }
    forward! {
        fn bounds(&self) -> Bounds<Pixels>;
        fn is_maximized(&self) -> bool;
        fn window_bounds(&self) -> WindowBounds;
        fn content_size(&self) -> Size<Pixels>;
        fn visual_viewport_bounds(&self) -> Bounds<Pixels>;
        fn on_visual_viewport_changed(&self, callback: Box<dyn FnMut()>);
        fn scale_factor(&self) -> f32;
        fn appearance(&self) -> WindowAppearance;
        fn display(&self) -> Option<Rc<dyn PlatformDisplay>>;
        fn mouse_position(&self) -> Point<Pixels>;
        fn modifiers(&self) -> Modifiers;
        fn capslock(&self) -> Capslock;
        fn prompt(&self, level: PromptLevel, msg: &str, detail: Option<&str>, answers: &[PromptButton]) -> Option<oneshot::Receiver<usize>>;
        fn activate(&self);
        fn request_attention(&self);
        fn is_active(&self) -> bool;
        fn visibility(&self) -> WindowVisibility;
        fn is_hovered(&self) -> bool;
        fn set_background_appearance(&self, background_appearance: WindowBackgroundAppearance);
        fn minimize(&self);
        fn zoom(&self);
        fn toggle_fullscreen(&self);
        fn is_fullscreen(&self) -> bool;
        fn debug_state(&self) -> serde_json::Value;
        fn frame_waker(&self) -> Option<Rc<dyn Fn()>>;
        fn on_request_frame(&self, callback: Box<dyn FnMut(RequestFrameOptions)>);
        fn on_input(&self, callback: Box<dyn FnMut(PlatformInput) -> DispatchEventResult>);
        fn on_active_status_change(&self, callback: Box<dyn FnMut(bool)>);
        fn on_visibility_change(&self, callback: Box<dyn FnMut(WindowVisibility)>);
        fn on_hover_status_change(&self, callback: Box<dyn FnMut(bool)>);
        fn on_resize(&self, callback: Box<dyn FnMut(Size<Pixels>, f32)>);
        fn on_moved(&self, callback: Box<dyn FnMut()>);
        fn on_display_changed(&self, callback: Box<dyn FnMut()>);
        fn on_should_close(&self, callback: Box<dyn FnMut() -> bool>);
        fn on_hit_test_window_control(&self, callback: Box<dyn FnMut() -> Option<WindowControlArea>>);
        fn on_close(&self, callback: Box<dyn FnOnce()>);
        fn set_focused_native_view(&self, id: Option<NativeViewId>);
        fn on_hit_test_native_view(&self, callback: Box<dyn FnMut(Point<Pixels>) -> Option<NativeViewId>>);
        fn on_native_view_focused(&self, callback: Box<dyn FnMut(NativeViewId)>);
        fn on_key_down_before_native_view(&self, callback: Box<dyn FnMut(KeyDownEvent) -> bool>);
        fn on_appearance_changed(&self, callback: Box<dyn FnMut()>);
        fn on_button_layout_changed(&self, callback: Box<dyn FnMut()>);
        fn schedule_frame(&self);
        fn is_subpixel_rendering_supported(&self) -> bool;
        fn get_title(&self) -> String;
        fn tabbed_windows(&self) -> Option<Vec<SystemWindowTab>>;
        fn tab_bar_visible(&self) -> bool;
        fn set_document_path(&self, path: Option<&std::path::Path>);
        fn can_preview_files(&self) -> bool;
        fn preview_file(&self, path: &Path, dismiss_keystrokes: Vec<KeybindingKeystroke>);
        fn toggle_simple_fullscreen(&self);
        fn is_simple_fullscreen(&self) -> bool;
        #[cfg(target_os = "macos")] fn set_traffic_light_position(&self, position: Point<Pixels>);
        #[cfg(target_os = "macos")] fn set_native_titlebar_visibility(&self, visible: bool);
        fn show_character_palette(&self);
        fn titlebar_double_click(&self, is_resizable: bool, is_minimizable: bool);
        fn on_move_tab_to_new_window(&self, callback: Box<dyn FnMut()>);
        fn on_merge_all_windows(&self, callback: Box<dyn FnMut()>);
        fn on_select_previous_tab(&self, callback: Box<dyn FnMut()>);
        fn on_select_next_tab(&self, callback: Box<dyn FnMut()>);
        fn on_toggle_tab_bar(&self, callback: Box<dyn FnMut()>);
        fn merge_all_windows(&self);
        fn move_tab_to_new_window(&self);
        fn toggle_window_tab_overview(&self);
        fn set_tabbing_identifier(&self, identifier: Option<String>);
        fn native_window_state(&self) -> Option<Vec<u8>>;
        fn restore_native_window_state(&self, state: &[u8]);
        #[cfg(target_os = "windows")] fn get_raw_handle(&self) -> windows::Win32::Foundation::HWND;
        fn inner_window_bounds(&self) -> WindowBounds;
        fn request_decorations(&self, decorations: WindowDecorations);
        fn show_window_menu(&self, position: Point<Pixels>);
        fn start_window_move(&self);
        fn can_start_external_drag(&self) -> bool;
        fn start_external_drag(&self, payload: &ExternalDragPayload) -> bool;
        fn start_window_resize(&self, edge: ResizeEdge);
        fn set_exclusive_zone(&self, zone: Pixels);
        fn set_input_region(&self, region: Option<&[Bounds<Pixels>]>);
        fn window_decorations(&self) -> Decorations;
        fn window_controls(&self) -> WindowControls;
        fn set_client_inset(&self, inset: Pixels);
        fn set_client_corner_radii(&self, radii: Corners<Pixels>);
        fn update_ime_position(&self, bounds: Bounds<Pixels>);
        fn insets(&self) -> WindowInsets;
        fn on_insets_changed(&self, callback: Box<dyn FnMut(WindowInsets)>);
        fn set_back_handler(&self, callback: Box<dyn FnMut()>);
        fn set_back_enabled(&self, enabled: bool);
        fn show_soft_keyboard(&self);
        fn hide_soft_keyboard(&self);
        fn text_input_state_changed(&self, change: TextInputStateChange);
        fn play_system_bell(&self);
        fn a11y_init(&self, callbacks: A11yCallbacks);
        fn a11y_tree_update(&self, tree_update: accesskit::TreeUpdate);
        fn a11y_update_window_bounds(&self);
    }
}
