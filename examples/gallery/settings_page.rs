//! The settings page is a composition of public ElegantUI controls.
use super::super::locale::english as gallery_english;
use super::super::locale::tr;
use super::super::{
    heading, narrow_toolbar, page_gutter, page_header_height, page_search, scroll, transitions,
};
use super::{Gallery, Options, Scheme, View, change, theme, ui};
use gpui_kit::{prelude::FluentBuilder as _, *};
use ui::{
    Tone,
    component::{
        Button, Disableable as _, FontChooser, Sizable as _, TitleBarStyle, WindowChrome,
        WindowContent, WindowSidebar, WindowStyle,
    },
    fonts::FontRole,
    motion::Mode,
    panel::Panel,
    settings::Group,
};

fn apply_font(
    ui: &mut View,
    role: FontRole,
    family: Option<String>,
    w: &mut Window,
    cx: &mut Context<View>,
) {
    change(ui, w, cx, |p| p.families[role.index()] = family);
    ui.dismiss_panel(w, cx);
}

fn choose_font(ui: &mut View, role: FontRole, w: &mut Window, cx: &mut Context<View>) {
    let chooser = cx.new(|cx| FontChooser::for_role(role, w, cx));
    let body = chooser.clone();
    let accept = move |ui: &mut View, w: &mut Window, cx: &mut Context<View>| {
        let name = chooser.read(cx).selected().to_owned();
        apply_font(ui, role, Some(name), w, cx);
    };
    let enter = accept.clone();
    let title = match role {
        FontRole::Interface => tr("选择界面字体"),
        FontRole::Mono => tr("选择等宽字体"),
    };
    ui.show_panel(
        Panel::<Gallery>::new(title, move |_, _, _| body.clone())
            .width(px(652.))
            .on_enter(enter)
            .footer(move |ui, _, cx| {
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(
                        ui.btn("reset-font", tr("使用默认字体"), None, Tone::Ghost)
                            .on_click(
                                cx.listener(move |ui, _, w, cx| apply_font(ui, role, None, w, cx)),
                            ),
                    )
                    .child(div().flex_1())
                    .child(ui::dialogs::actions(
                        ui,
                        tr("应用"),
                        Tone::Accent,
                        accept.clone(),
                        cx,
                    ))
            }),
        w,
        cx,
    );
}

fn reset(ui: &mut View, w: &mut Window, cx: &mut Context<View>) {
    change(ui, w, cx, |p| *p = Options::default());
    ui.model()
        .preferences
        .custom_rate
        .update(cx, |s, cx| s.set_value("120", w, cx));
    ui.dismiss_panel(w, cx);
    ui.notify_toast(ui::ToastKind::Success, tr("已恢复默认设置"));
}

fn confirm_reset(ui: &mut View, w: &mut Window, cx: &mut Context<View>) {
    ui.show_panel(
        Panel::<Gallery>::new(tr("恢复默认设置"), |_, _, _| {
            tr("将恢复外观、字体、动画、渲染和开发者设置。收藏和示例中的内容会保留。")
        })
        .on_enter(reset)
        .footer(|ui, _, cx| ui::dialogs::actions(ui, tr("恢复默认"), Tone::Accent, reset, cx)),
        w,
        cx,
    );
}

fn fonts(ui: &View, tokens: &[String], cx: &mut Context<View>) -> Option<Div> {
    let mut group = Group::new(tr("字体"), tokens);
    let size = ui.model().preferences.profile.options.font_size;
    for (role, id, icon, label, sample) in [
        (
            FontRole::Interface,
            "font",
            "FontFamilyIcon",
            tr("界面字体"),
            tr("预览正文、标题和按钮文字。"),
        ),
        (
            FontRole::Mono,
            "mono",
            "MonoFontIcon",
            tr("等宽字体"),
            tr("用于源代码、路径和命令。"),
        ),
    ] {
        let (family, hint) = match theme::chosen_font(role) {
            theme::Chosen::Default => (
                theme::theme_font(role),
                local_fmt!("使用默认字体。{sample}", "Default font. {sample}"),
            ),
            theme::Chosen::Applied(name) => (name, sample.to_owned()),
            theme::Chosen::Missing(name) | theme::Chosen::Unsuitable(name) => (
                theme::theme_font(role),
                local_fmt!(
                    "“{name}”不可用，已切换为默认字体。",
                    "“{name}” is unavailable. Using the default font."
                ),
            ),
        };
        let button = ui
            .btn(id, family, Some(icon), Tone::Plain)
            .min_w(px(174.))
            .max_w(px(252.))
            .on_click(cx.listener(move |ui, _, w, cx| choose_font(ui, role, w, cx)));
        group.add(id, icon, label, &hint, button);
    }
    let sizes = (12..=16)
        .map(|n| {
            if n == 13 {
                tr("13 px（默认）").into()
            } else {
                format!("{n} px")
            }
        })
        .collect();
    group.add(
        "size",
        "FontSizeIcon",
        tr("文字大小"),
        tr("调整界面与源代码的基础字号，保留系统显示缩放。"),
        ui.select(
            "pref-size",
            tr("文字大小"),
            sizes,
            Some(usize::from(size - 12)),
            false,
            |ui, i, w, cx| change(ui, w, cx, |s| s.font_size = 12 + i as u8),
            cx,
        ),
    );
    let mut view = group.build()?;
    let p = ui.palette();
    view = view.child(
        div()
            .debug_selector(|| "font-preview".into())
            .px_4()
            .py_3()
            .flex()
            .flex_col()
            .gap_1()
            .rounded(ui::design::radius::group())
            .bg(p.layer)
            .border_1()
            .border_color(p.stroke)
            .child(
                div()
                    .text_size(ui::design::typography::body())
                    .child(tr("字体预览　ElegantUI 组件画廊　Aa 0123456789")),
            )
            .child(
                div()
                    .font_family(theme::mono_font())
                    .text_color(p.muted)
                    .text_size(ui::design::typography::body())
                    .child("let width = px(128.0);   0O  1Il  {}  =>"),
            ),
    );
    Some(view)
}

type Update = fn(&mut Options, bool);

struct Controls<'a, 'b, 'cx> {
    ui: &'a View,
    w: &'b mut Window,
    cx: &'b mut Context<'cx, View>,
}

impl Controls<'_, '_, '_> {
    fn toggle(
        &mut self,
        id: &'static str,
        title: &'static str,
        value: bool,
        disabled: bool,
        update: Update,
    ) -> AnyElement {
        self.ui.toggle(
            id,
            title,
            value,
            disabled,
            move |ui, on, w, cx| {
                change(ui, w, cx, |p| update(p, on));
            },
            self.w,
            self.cx,
        )
    }

    fn developer(&mut self, tokens: &[String]) -> Option<Div> {
        let mut group = Group::new(tr("开发工具"), tokens);
        group.add(
            "developer-mode",
            "BugIcon",
            tr("开发者模式"),
            tr("在“配置组件”中记录最近 40 条事件。关闭后清空事件日志。"),
            self.toggle(
                "pref-developer-mode",
                tr("开发者模式"),
                self.ui.model().preferences.profile.options.developer_mode,
                false,
                |p, v| p.developer_mode = v,
            ),
        );
        group.build()
    }

    fn appearance(&mut self, tokens: &[String]) -> Option<Div> {
        let p = &self.ui.model().preferences.profile.options;
        let mut group = Group::new(tr("外观"), tokens);
        let language = self.ui.select(
            "language",
            tr("语言"),
            vec![tr("简体中文").into(), "English".into()],
            Some(usize::from(p.english)),
            false,
            |ui, i, w, cx| change(ui, w, cx, |s| s.english = i == 1),
            self.cx,
        );
        group.add(
            "language",
            "SettingsIcon",
            tr("语言"),
            tr("切换画廊界面和示例的显示语言。"),
            language,
        );
        let schemes = [Scheme::Light, Scheme::Dark, Scheme::System];
        let scheme = self.ui.select(
            "scheme",
            tr("颜色模式"),
            vec![tr("浅色").into(), tr("深色").into(), tr("跟随系统").into()],
            schemes.iter().position(|s| *s == p.scheme),
            false,
            move |ui, i, w, cx| change(ui, w, cx, |s| s.scheme = schemes[i]),
            self.cx,
        );
        group.add(
            "theme",
            "ThemeIcon",
            tr("颜色模式"),
            tr("选择浅色、深色或跟随系统外观。"),
            scheme,
        );
        if cfg!(windows) {
            use theme::Material;
            let materials = [
                Material::Solid,
                Material::Mica,
                Material::MicaAlt,
                Material::Acrylic,
            ];
            let supported = theme::supports_mica();
            let effects = theme::system_transparency(self.cx);
            let locked = p.style.requires_solid_background();
            let selected = if supported && effects && p.material() {
                p.style.tokens.material
            } else {
                Material::Solid
            };
            group.add(
                "material",
                "AppIcon",
                tr("窗口材质"),
                if !supported {
                    tr("当前环境不支持云母或亚克力，已使用实色背景。")
                } else if !effects {
                    tr("系统透明效果不可用或已启用高对比度。恢复后会自动应用原来的材质。")
                } else if locked {
                    tr("高对比度或自定义背景色启用时，窗口使用实色背景。")
                } else {
                    tr("云母和云母 Alt 取色于壁纸，亚克力模糊窗口背后的内容。效果受系统透明设置影响。")
                },
                self.ui.select(
                    "material-mode",
                    tr("窗口材质"),
                    vec![
                        tr("实色").into(),
                        tr("云母").into(),
                        tr("云母 Alt").into(),
                        tr("亚克力").into(),
                    ],
                    materials.iter().position(|m| *m == selected),
                    !supported || !effects || locked,
                    move |ui, i, w, cx| change(ui, w, cx, |p| p.select_material(materials[i])),
                    self.cx,
                ),
            );
            group.add(
                "accent",
                "ThemeIcon",
                tr("系统强调色"),
                tr("让选中标记、开关和主按钮跟随 Windows 强调色。"),
                self.toggle(
                    "pref-accent",
                    tr("系统强调色"),
                    p.accent,
                    p.style.high_contrast,
                    |p, v| p.accent = v,
                ),
            );
        }
        group.add(
            "fps",
            "PulseIcon",
            tr("显示帧率"),
            tr("在侧栏底部显示绘制帧率、帧耗时和估算掉帧率。"),
            self.toggle("pref-fps", tr("显示帧率"), p.fps, false, |p, v| {
                p.fps = v
            }),
        );
        self.window_controls(&mut group, p.chrome);
        group.add(
            "split-details",
            "PanelIcon",
            tr("详情分栏"),
            tr("并排显示组件预览和 Rust 代码，可拖动分隔条。空间不足时自动上下排列。"),
            self.toggle(
                "pref-split-details",
                tr("详情分栏"),
                p.split_details,
                false,
                |p, v| p.split_details = v,
            ),
        );
        group.build()
    }

    fn window_controls(&mut self, group: &mut Group, chrome: WindowChrome) {
        let styles = WindowStyle::ALL;
        group.add(
            "window-style",
            "TreemapIcon",
            tr("窗口样式"),
            tr("默认卡片式直接显示窗口背景。切换预设会保留手动设置。"),
            self.ui.select(
                "pref-window-style",
                tr("窗口样式"),
                super::style_labels(),
                styles.iter().position(|&s| s == chrome.style),
                false,
                move |ui, i, w, cx| change(ui, w, cx, |p| p.chrome.style = styles[i]),
                self.cx,
            ),
        );
        group.add(
            "title-bar-height",
            "ExpandAllIcon",
            tr("标题栏高度"),
            tr("仅调整顶栏和窗口按钮。搜索框始终位于下方的页面工具栏。"),
            self.chrome_dimension(
                "pref-title-height",
                tr("标题栏高度"),
                chrome.title_bar_height,
                &[32, 36, 40, 44, 48, 52, 56],
                |c, v| c.title_bar_height = v,
            ),
        );
        group.add(
            "title-divider",
            "NavTopIcon",
            tr("标题栏分隔线"),
            if chrome.divider.is_some() {
                tr("已手动设置标题栏下方的横线。点击重置可重新跟随窗口样式。")
            } else {
                tr("标题栏下方的横线跟随窗口样式，切换开关可单独设置。")
            },
            self.chrome_toggle(
                "title-divider",
                tr("标题栏分隔线"),
                chrome.has_divider(),
                chrome.divider.is_some(),
                |chrome, v| chrome.divider = v,
            ),
        );
        group.add(
            "sidebar-border",
            "NavSideIcon",
            tr("侧栏边框"),
            if chrome.sidebar_border.is_some() {
                tr("已单独设置侧栏边框。点击重置可重新跟随窗口样式。")
            } else {
                tr("显示侧栏右侧的竖线，悬浮侧栏使用四周边框。")
            },
            self.chrome_toggle(
                "sidebar-border",
                tr("侧栏边框"),
                chrome.has_sidebar_border(),
                chrome.sidebar_border.is_some(),
                |chrome, v| chrome.sidebar_border = v,
            ),
        );
        group.add(
            "title-bar-style",
            "NavTopIcon",
            tr("标题栏样式"),
            tr("让标题栏融入窗口背景，或为标题栏使用独立底色。"),
            self.chrome_choice(
                "pref-title-style",
                tr("标题栏样式"),
                chrome.title_bar,
                [
                    (TitleBarStyle::Integrated, tr("一体式")),
                    (TitleBarStyle::Separated, tr("分隔式")),
                ],
                |c, v| c.title_bar = v,
            ),
        );
        group.add(
            "sidebar-style",
            "NavSideIcon",
            tr("侧栏布局"),
            tr("内嵌侧栏贴合窗口边缘，悬浮侧栏与内容区共用边距和圆角。"),
            self.chrome_choice(
                "pref-sidebar-style",
                tr("侧栏布局"),
                chrome.sidebar,
                [
                    (WindowSidebar::Inline, tr("内嵌")),
                    (WindowSidebar::Floating, tr("悬浮")),
                ],
                |c, v| c.sidebar = v,
            ),
        );
        group.add(
            "sidebar-collapsed",
            "PanelAutoLeftIcon",
            tr("收起侧栏"),
            tr("也可使用标题栏的侧栏按钮展开或收起导航。"),
            self.toggle(
                "pref-collapse-sidebar",
                tr("收起侧栏"),
                chrome.sidebar_collapsed,
                false,
                |p, v| p.chrome.sidebar_collapsed = v,
            ),
        );
        group.add(
            "content-style",
            "PanelIcon",
            tr("内容区样式"),
            tr("直接显示窗口背景，或为内容添加独立底色或卡片。"),
            self.chrome_choice(
                "pref-content-style",
                tr("内容区样式"),
                chrome.content,
                [
                    (WindowContent::Plain, tr("透明")),
                    (WindowContent::Layer, tr("独立底色")),
                    (WindowContent::Card, tr("卡片")),
                ],
                |c, v| c.content = v,
            ),
        );
        group.add(
            "content-margin",
            "ExpandAllIcon",
            tr("内容区外边距"),
            tr("调整内容区与标题栏、侧栏和窗口边缘的间距。"),
            self.chrome_dimension(
                "pref-content-margin",
                tr("内容区外边距"),
                chrome.content_margin,
                &[0, 4, 8, 12, 16, 20, 24],
                |c, v| c.content_margin = v,
            ),
        );
        group.add(
            "content-radius",
            "AppIcon",
            tr("内容区圆角"),
            tr("调整内容区底色和边框的圆角，选择 0 px 使用直角。"),
            self.chrome_dimension(
                "pref-content-radius",
                tr("内容区圆角"),
                chrome.content_radius,
                &[0, 4, 8, 12, 16, 20, 24],
                |c, v| c.content_radius = v,
            ),
        );
        group.add(
            "content-border",
            "AppIcon",
            tr("内容区边框"),
            tr("沿内容区边缘绘制细线。重置后跟随内容区样式。"),
            self.chrome_toggle(
                "content-border",
                tr("内容区边框"),
                chrome.has_content_border(),
                chrome.content_border.is_some(),
                |c, v| c.content_border = v,
            ),
        );
    }

    fn chrome_dimension(
        &mut self,
        id: &'static str,
        label: &'static str,
        value: Option<u8>,
        steps: &[u8],
        update: fn(&mut WindowChrome, Option<u8>),
    ) -> AnyElement {
        let mut steps = steps.to_vec();
        if let Some(n) = value
            && let Err(i) = steps.binary_search(&n)
        {
            steps.insert(i, n);
        }
        self.chrome_choice(
            id,
            label,
            value,
            steps.into_iter().map(|n| (n, format!("{n} px"))),
            update,
        )
    }

    fn chrome_choice<T: Copy + Eq + 'static>(
        &mut self,
        id: &'static str,
        label: &'static str,
        value: Option<T>,
        choices: impl IntoIterator<Item = (T, impl Into<String>)>,
        update: fn(&mut WindowChrome, Option<T>),
    ) -> AnyElement {
        let (values, labels): (Vec<_>, Vec<_>) = std::iter::once((None, tr("跟随样式").to_owned()))
            .chain(
                choices
                    .into_iter()
                    .map(|(item, name)| (Some(item), name.into())),
            )
            .unzip();
        self.ui.select(
            id,
            label,
            labels,
            values.iter().position(|v| *v == value),
            false,
            move |ui, i, w, cx| change(ui, w, cx, |p| update(&mut p.chrome, values[i])),
            self.cx,
        )
    }

    fn chrome_toggle(
        &mut self,
        id: &'static str,
        label: &'static str,
        value: bool,
        overridden: bool,
        update: fn(&mut WindowChrome, Option<bool>),
    ) -> Div {
        div()
            .flex()
            .items_center()
            .gap_2()
            .when(overridden, |d| {
                let reset = local_fmt!("{label}跟随窗口样式", "{label} follows the window style");
                d.child(
                    Button::new(SharedString::from(format!("reset-{id}")))
                        .small()
                        .variant(Tone::Ghost)
                        .icon("ResetIcon")
                        .accessibility_label(reset.clone())
                        .tooltip(reset)
                        .on_click(self.cx.listener(move |ui, _, w, cx| {
                            change(ui, w, cx, |p| update(&mut p.chrome, None));
                        })),
                )
            })
            .child(self.ui.toggle(
                id,
                label,
                value,
                false,
                move |ui, v, w, cx| change(ui, w, cx, |p| update(&mut p.chrome, Some(v))),
                self.w,
                self.cx,
            ))
    }

    fn design(&mut self, tokens: &[String]) -> Option<Div> {
        use theme::{Density, ThemeColor};
        let p = &self.ui.model().preferences.profile.options;
        let mut group = Group::new(tr("主题与布局"), tokens);
        let colors = [
            (None, None),
            (
                Some(ThemeColor::rgb(0, 116, 88)),
                Some(ThemeColor::rgb(81, 214, 163)),
            ),
            (
                Some(ThemeColor::rgb(101, 67, 186)),
                Some(ThemeColor::rgb(186, 161, 255)),
            ),
            (
                Some(ThemeColor::rgb(174, 63, 30)),
                Some(ThemeColor::rgb(255, 168, 133)),
            ),
        ];
        let selection = colors
            .iter()
            .position(|t| *t == (p.style.light.accent, p.style.dark.accent));
        let pick = self.ui.select(
            "palette",
            tr("强调色"),
            vec![
                tr("默认蓝").into(),
                tr("松绿").into(),
                tr("鸢尾紫").into(),
                tr("赤陶橙").into(),
            ],
            selection,
            p.style.high_contrast,
            move |ui, i, w, cx| {
                change(ui, w, cx, |p| {
                    (p.style.light.accent, p.style.dark.accent) = colors[i];
                    p.accent = false;
                })
            },
            self.cx,
        );
        group.add(
            "palette",
            "ThemeIcon",
            tr("强调色"),
            if selection.is_none() {
                tr("正在使用自定义主题色。选择预设会替换当前颜色。")
            } else {
                tr("为深浅主题选择成对的颜色。选择后关闭系统强调色。")
            },
            pick,
        );
        let density = [Density::Compact, Density::Standard, Density::Comfortable];
        group.add(
            "density",
            "ListIcon",
            tr("控件密度"),
            tr("调整标准控件的高度，自定义像素尺寸保持不变。"),
            self.ui.select(
                "density",
                tr("控件密度"),
                vec![tr("紧凑").into(), tr("标准").into(), tr("宽松").into()],
                density.iter().position(|v| *v == p.style.density),
                false,
                move |ui, i, w, cx| change(ui, w, cx, |p| p.style.density = density[i]),
                self.cx,
            ),
        );
        group.add(
            "radius",
            "AppIcon",
            tr("圆角半径"),
            tr("统一控件、设置卡片和弹层的圆角。胶囊和圆形控件保留原有轮廓。"),
            self.ui.select(
                "radius",
                tr("圆角半径"),
                (0..=14).map(|r| format!("{r} px")).collect(),
                Some(p.style.radius.into()),
                false,
                |ui, i, w, cx| change(ui, w, cx, |p| p.style.radius = i as u8),
                self.cx,
            ),
        );
        group.add(
            "contrast",
            "DisplayIcon",
            tr("高对比度"),
            tr("增强文字、焦点和边框对比度，临时停用半透明背景。"),
            self.toggle(
                "contrast",
                tr("高对比度"),
                p.style.high_contrast,
                false,
                |p, v| p.style.high_contrast = v,
            ),
        );
        group.build()
    }

    fn fluent(&mut self, tokens: &[String]) -> Option<Div> {
        use ui::theme::ThemeColor;
        let p = &self.ui.model().preferences.profile.options;
        let theme = p.style.tokens;
        let mut group = Group::new(tr("Fluent 设计系统"), tokens);
        let dark = self.ui.palette().dark;
        let current = self.ui.palette().accent;
        // Keep the same picker and active channel while a slider changes the accent.
        let key = ("accent-picker", usize::from(dark));
        let picker = self.w.use_keyed_state(key, self.cx, |w, cx| {
            ui::component::ColorPickerState::new(w, cx).default_value(current)
        });
        if !picker.read(self.cx).is_open() && picker.read(self.cx).value() != Some(current) {
            picker.update(self.cx, |state, cx| state.set_value(current, self.w, cx));
        }
        let color = ui::component::ColorPicker::new(&picker)
            .label(tr("自定义强调色"))
            .on_change(self.cx.listener(
                move |ui, event: &ui::component::ColorPickerEvent, w, cx| {
                    let ui::component::ColorPickerEvent::Change(value) = event;
                    change(ui, w, cx, |p| {
                        p.accent = false;
                        let colors = if dark {
                            &mut p.style.dark
                        } else {
                            &mut p.style.light
                        };
                        colors.accent = value.map(|c| {
                            let c = Rgba::from(c);
                            let byte = |v: f32| (v * 255.).round() as u8;
                            ThemeColor::rgb(byte(c.r), byte(c.g), byte(c.b))
                        });
                    });
                },
            ));
        group.add(
            "custom-color",
            "ThemeIcon",
            tr("自定义强调色"),
            tr("使用色板或十六进制值调整当前模式的主题色。"),
            div().w(px(164.)).child(color),
        );
        macro_rules! choice {
            ($id:literal,$name:expr,$desc:expr,$field:ident,$values:expr,$unit:literal) => {{
                let values = $values;
                let selected = values.iter().position(|n| *n == theme.$field);
                let control = self.ui.select(
                    $id,
                    $name,
                    values.iter().map(|v| format!("{v}{}", $unit)).collect(),
                    selected,
                    false,
                    move |ui, i, w, cx| change(ui, w, cx, |p| p.style.tokens.$field = values[i]),
                    self.cx,
                );
                group.add($id, "SettingsIcon", $name, $desc, control);
            }};
        }
        choice!(
            "spacing",
            tr("间距比例"),
            tr("调整控件内边距和相邻元素间隔。"),
            spacing,
            [75, 90, 100, 110, 125, 150],
            "%"
        );
        choice!(
            "border",
            tr("描边宽度"),
            tr("调整输入框、按钮和设置卡片的边框。"),
            border,
            [0, 1, 2, 3],
            " px"
        );
        choice!(
            "opacity",
            tr("表面不透明度"),
            tr("调整控件与卡片的背景浓度。"),
            surface_opacity,
            [50, 75, 100, 125, 150, 180],
            "%"
        );
        choice!(
            "shadow",
            tr("阴影强度"),
            tr("改变悬浮卡片和弹窗阴影。"),
            elevation,
            [0, 50, 100, 150, 200],
            "%"
        );
        choice!(
            "line-height",
            tr("行高"),
            tr("设置正文与多行说明的行距。"),
            line_height,
            [120, 130, 140, 150, 160, 180],
            "%"
        );
        choice!(
            "weight",
            tr("字重"),
            tr("设置基础正文字重，保留标题层次。"),
            weight,
            [300, 400, 500, 600, 700],
            ""
        );
        group.build()
    }

    fn animation(&mut self, tokens: &[String]) -> Option<Div> {
        let p = &self.ui.model().preferences.profile.options;
        let disabled = !p.animations;
        use ui::motion::Speed;
        let mut group = Group::new(tr("动画"), tokens);
        if cfg!(windows) {
            group.add(
                "window",
                "AppIcon",
                tr("窗口过渡动画"),
                tr("允许 Windows 在主窗口最小化和还原时使用系统动画。"),
                self.toggle(
                    "pref-window",
                    tr("窗口过渡动画"),
                    p.window_transitions,
                    false,
                    |p, v| p.window_transitions = v,
                ),
            );
        }
        group.add(
            "motion",
            "SparkleIcon",
            tr("界面动画"),
            tr("控制页面、弹窗、选中标记和图标的动效。关闭后减少动态效果，保留以下偏好。"),
            self.toggle(
                "pref-motion",
                tr("界面动画"),
                p.animations,
                false,
                |p, v| p.animations = v,
            ),
        );
        group.add(
            "pages",
            "PanelIcon",
            tr("页面切换动画"),
            tr("切换分类、布局或示例时，工具栏保持原位，下方内容淡入。"),
            self.toggle(
                "pref-pages",
                tr("页面切换动画"),
                p.page_transitions,
                disabled,
                |p, v| p.page_transitions = v,
            ),
        );
        group.add(
            "icons",
            "PointerIcon",
            tr("图标动画"),
            tr("悬停、按下或切换图标时播放反馈动画。"),
            self.toggle(
                "pref-icons",
                tr("图标动画"),
                p.motion.icons,
                disabled,
                |p, v| p.motion.icons = v,
            ),
        );
        group.add(
            "scroll",
            "NotesIcon",
            tr("平滑滚动"),
            tr("鼠标滚轮逐渐减速停止，触控板保留系统惯性。"),
            self.toggle(
                "pref-scroll",
                tr("平滑滚动"),
                p.motion.smooth_scroll,
                disabled,
                |p, v| p.motion.smooth_scroll = v,
            ),
        );
        let speeds = [Speed::Slow, Speed::Normal, Speed::Fast];
        group.add(
            "speed",
            "MotionIcon",
            tr("动画速度"),
            tr("调整过渡、悬停和弹层的播放速度，保持按键重复及子菜单等待时间。"),
            self.ui.select(
                "speed",
                tr("动画速度"),
                vec![tr("慢速").into(), tr("标准").into(), tr("快速").into()],
                speeds.iter().position(|v| *v == p.style.speed),
                disabled,
                move |ui, i, w, cx| change(ui, w, cx, |p| p.style.speed = speeds[i]),
                self.cx,
            ),
        );
        use ui::motion::FrameRate;
        let input = &self.ui.model().preferences.custom_rate;
        let custom =
            FrameRate::Custom(input.read(self.cx).value().parse().unwrap_or(120)).normalized();
        let rates = [
            FrameRate::Auto,
            FrameRate::PowerSaver,
            FrameRate::Balanced,
            FrameRate::Smooth,
            custom,
        ];
        let index = match p.frame_rate {
            FrameRate::Custom(_) => Some(4),
            rate => rates.iter().position(|r| *r == rate),
        };
        let refresh = self.w.refresh_interval(self.cx);
        let info = refresh.map_or_else(
            || tr("自动跟随系统刷新。限帧不影响输入响应和动画时长。").to_owned(),
            |period| {
                local_fmt!(
                    "当前屏幕 {:.0} Hz，动画目标 {:.0} FPS。切换显示器时自动调整。",
                    "Display {:.0} Hz, target {:.0} FPS. Adjusts when you switch displays.",
                    1. / period.as_secs_f64(),
                    1. / p.frame_rate.interval(refresh).as_secs_f64()
                )
            },
        );
        group.add(
            "frame-rate",
            "DisplayIcon",
            tr("动画帧率"),
            &info,
            self.ui.select(
                "frame-rate-mode",
                tr("动画帧率"),
                [
                    tr("自动（跟随屏幕）"),
                    tr("节能（30 FPS）"),
                    tr("均衡（60 FPS）"),
                    tr("流畅（120 FPS）"),
                    tr("自定义"),
                ]
                .into_iter()
                .map(String::from)
                .collect(),
                index,
                disabled,
                move |ui, i, w, cx| change(ui, w, cx, |s| s.frame_rate = rates[i]),
                self.cx,
            ),
        );
        if matches!(p.frame_rate, FrameRate::Custom(_)) {
            group.add(
                "custom-fps",
                "GaugeIcon",
                tr("自定义帧率"),
                tr("可输入 10 至 1000 FPS，实际频率受屏幕刷新率和绘制负载限制。"),
                div().w(px(148.)).child(
                    ui::component::NumberInput::new(input)
                        .unit("FPS")
                        .label(tr("自定义帧率"))
                        .disabled(disabled),
                ),
            );
        }
        let modes = [Mode::Fluid, Mode::Balanced, Mode::Off];
        let chart = self.ui.select(
            "chart-mode",
            tr("曲线动画"),
            vec![
                tr("跟随全局").into(),
                tr("均衡（上限 60 FPS）").into(),
                tr("关闭").into(),
            ],
            modes.iter().position(|m| *m == p.motion.charts).or(Some(0)),
            disabled,
            move |ui, i, w, cx| change(ui, w, cx, |s| s.motion.charts = modes[i]),
            self.cx,
        );
        group.add(
            "charts",
            "PulseIcon",
            tr("曲线动画"),
            tr("图表可单独限制为 60 FPS，同时遵守上方的全局帧率上限。"),
            chart,
        );
        group.build()
    }

    #[cfg(windows)]
    fn graphics(&mut self, tokens: &[String]) -> Option<Div> {
        let state = &self.ui.model().preferences;
        let p = &state.profile.options;
        let mut group = Group::new(tr("渲染"), tokens);
        group.add(
            "hardware",
            "GpuIcon",
            tr("硬件加速"),
            tr("关闭后使用 CPU 进行软件渲染，可能增加 CPU 占用。"),
            self.toggle(
                "pref-hardware",
                tr("硬件加速"),
                p.hardware,
                ui::renderer::active_adapter(self.w).is_none(),
                |p, v| p.hardware = v,
            ),
        );
        let mut labels = vec![tr("自动").to_owned()];
        let mut targets = vec![None];
        for (index, (target, label)) in state.adapters.iter().enumerate() {
            labels.push(format!("GPU {index} · {label}"));
            targets.push(Some(*target));
        }
        let actual = ui::renderer::active_adapter(self.w);
        let selected = targets.iter().position(|target| *target == p.adapter);
        let gpu = self.ui.select(
            "pref-gpu",
            tr("渲染 GPU"),
            labels,
            selected.or(Some(0)),
            !p.hardware || actual.is_none(),
            move |ui, i, w, cx| change(ui, w, cx, |s| s.adapter = targets[i]),
            self.cx,
        );
        group.add(
            "gpu",
            "GpuIcon",
            tr("渲染 GPU"),
            if actual.is_none() {
                tr("当前窗口使用系统渲染设备，无法切换显卡。")
            } else if p.hardware && p.adapter.is_some() && actual != p.adapter {
                tr("指定设备不可用，已自动回退到可用设备。")
            } else {
                tr("指定硬件加速使用的 GPU。所选显卡不可用时由系统自动选择。")
            },
            gpu,
        );
        group.build()
    }
}

pub(in super::super) fn render(
    ui: &View,
    frame: transitions::Frame,
    w: &mut Window,
    cx: &mut Context<View>,
) -> Div {
    let p = ui.palette();
    let settings = &ui.model().preferences;
    let gutter = page_gutter(settings.profile.options.chrome);
    let tokens = ui::section_search::parse_query(&settings.query.read(cx).value());
    let narrow = narrow_toolbar(settings.profile.options.chrome, w);
    let action = |id: &'static str, label: &'static str, icon: &'static str| {
        let button = Button::new(id).accessibility_label(label);
        if narrow {
            button.icon(icon).tooltip(label)
        } else {
            button.label(label)
        }
    };
    let header = div()
        .flex()
        .items_center()
        .gap_3()
        .mx(gutter)
        .h(page_header_height(settings.profile.options.chrome, w))
        .flex_shrink_0()
        .child(heading(tr("设置")))
        .child(page_search(ui))
        .child(
            action("import-theme", tr("导入主题"), "UploadIcon")
                .on_click(cx.listener(|ui, _, w, cx| super::theme_file::import(ui, w, cx))),
        )
        .child(
            action("export-theme", tr("导出主题"), "DownloadIcon")
                .on_click(cx.listener(|ui, _, w, cx| super::theme_file::export(ui, w, cx))),
        )
        .child(
            action("restore-preferences", tr("恢复默认"), "ResetIcon")
                .on_click(cx.listener(|ui, _, w, cx| confirm_reset(ui, w, cx))),
        );
    let typography = fonts(ui, &tokens, cx);
    let mut controls = Controls { ui, w, cx };
    let groups = [
        controls.appearance(&tokens),
        typography,
        controls.design(&tokens),
        controls.fluent(&tokens),
        controls.animation(&tokens),
        super::super::lab::section(&tokens, controls.w, controls.cx),
        #[cfg(windows)]
        controls.graphics(&tokens),
        controls.developer(&tokens),
    ];
    let content = div()
        .w_full()
        .max_w(px(810.))
        .flex()
        .flex_col()
        .gap_5()
        .pb_6()
        .when_some(settings.profile.error.clone(), |d, e| {
            d.child(div().text_color(p.danger).child(e))
        })
        .when(groups.iter().all(Option::is_none), |d| {
            d.child(
                super::super::surface(p).py_6().child(
                    ui::component::Empty::new("settings-no-results")
                        .icon("SearchIcon")
                        .title(tr("没有匹配的设置"))
                        .action(
                            ui::component::Button::new("clear-settings-search")
                                .label(tr("清除搜索"))
                                .on_click(cx.listener(|ui, _, w, cx| {
                                    ui.model().preferences.query.update(cx, |input, cx| {
                                        input.set_value("", w, cx);
                                        input.focus(w, cx);
                                    });
                                })),
                        ),
                ),
            )
        })
        .children(groups.into_iter().flatten());
    let body = div().px(gutter).flex().justify_center().child(content);
    frame
        .page(header, scroll("settings-scroll", &settings.scroll, p, body))
        .debug_selector(|| "gallery-settings".into())
}
