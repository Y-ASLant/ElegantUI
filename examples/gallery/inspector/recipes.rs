//! Standalone state and callbacks for composed controls.
//! Only the closed size enum and booleans are interpolated into these expressions.
use super::*;

pub(super) fn recipe(
    id: &str,
    size: ControlSize,
    disabled: bool,
) -> Option<(&'static str, String, String)> {
    let shared = "keys: Vec<SharedString>";
    let selection = r#".selected(self.keys.clone()).on_change(cx.listener(|view,keys:&[SharedString],_,cx|{view.keys=keys.to_vec();cx.notify();}))"#;
    let items = r#".items([ChoiceNode::new("docs","文档"),ChoiceNode::new("icons","图标"),ChoiceNode::new("other","其他")])"#;
    let (fields,initial,widget)=match id {
        "interval_input"=>("interval:Entity<InputState>",r#"interval:_cx.new(|cx|InputState::new(w,cx).default_value("15"))"#,
            r#"TextField::new(&self.interval).label("刷新间隔").accessibility_id("refresh-minutes")
                .prefix("每").suffix("分钟").placeholder("1–60")
                .invalid(!self.interval.read(cx).value().is_empty() && !matches!(self.interval.read(cx).value().parse::<u16>(),Ok(1..=60)))
                .on_change(cx.listener(|_,_,_,cx|cx.notify()))"#.into()),
        "format_select"=>("format:SharedString",r#"format:"png".into()"#,
            r#"Select::new("format-choice").label("导出格式")
                .search_placeholder("搜索格式").highlight_matches(true)
                .empty(|_,cx|div().text_color(Palette::current(cx).muted).child("无匹配格式")).selected(self.format.clone())
                .item("png","PNG 位图").item_disabled("pdf","PDF（不可用）",true)
                .item("svg","SVG 矢量图").item("webp","WebP 位图").menu_width(px(208.)).menu_max_h(px(128.))
                .on_change(cx.listener(|s,key:&SharedString,_,cx|{s.format=key.clone();cx.notify();}))"#.into()),
        "review_popover"=>("open:bool","open:false",
            r#"Popover::new("review").label("查看导出说明").icon("InfoIcon").offset(design::space::RELATED)
                .open(self.open).overlay_closable(false).child("导出会保留原图。按 Esc 关闭说明。")
                .on_change(cx.listener(|s,v:&bool,_,cx|{s.open=*v;cx.notify();}))"#.into()),
        "sync_switch"=>("sync:bool","sync:false",
            r#"Switch::new("sync").label("自动同步").label_side(Side::Right).tooltip("自动同步")
                .color(p.success).checked(self.sync).on_change(cx.listener(|s,v:&bool,_,cx|{s.sync=*v;cx.notify();}))"#.into()),
        "button_group"=>("selected:usize","selected:0",
            r#"ButtonGroup::new("align").outline()
                .children(["左对齐","居中","右对齐"].into_iter().enumerate().map(|(i,text)| GroupButton::new(i).label(text).selected(i==self.selected).aria_selected(i==self.selected).when(i==self.selected, |b| b.font_weight(elegant_ui::theme::LABEL_WEIGHT).when(ThemeStyle::current().high_contrast, |b| b.bg(p.accent).text_color(p.on_accent)))))
                .on_change(cx.listener(|view,indices:&[usize],_,cx|{if let Some(&index)=indices.first(){view.selected=index;cx.notify();}}))"#.into()),
        "toggle_button"=>("pinned:bool","pinned:false",
            r#"Toggle::new("pin").label("置顶").outline().checked(self.pinned)
                .on_change(cx.listener(|view,checked:&bool,_,cx|{view.pinned=*checked;cx.notify();}))"#.into()),
        "toggle_group"=>("styles:[bool;3]","styles:[true,false,false]",
            r#"ToggleGroup::new("format").accessibility_label("文字样式").outline().segmented()
                .children(["粗体","斜体","下划线"].into_iter().enumerate().map(|(i,text)| Toggle::new(i).label(text).checked(self.styles[i])))
                .on_change(cx.listener(|view,values:&[bool],_,cx|{view.styles.copy_from_slice(values);cx.notify();}))"#.into()),
        "input_group"=>("input:Entity<InputState>",r#"input:_cx.new(|cx| InputState::new(w,cx).default_value("example.org"))"#,
            r#"InputGroup::new("website").aria_label("域名").input(InputGroupInput::new(&self.input).text_left())
                .addon(InputGroupAddon::new("scheme").when(kit::base::LayoutDirection::global(cx).is_rtl(), |a| a.align(InputGroupAddonAlignment::InlineEnd)).child(InputGroupText::new().child("https://")))
                .addon(InputGroupAddon::new("actions").align(InputGroupAddonAlignment::InlineEnd)
                    .child(InputGroupButton::new("clear").label("清空").on_click(cx.listener(|view,_,w,cx|{
                        view.input.update(cx,|s,cx|{s.set_value("",w,cx);s.focus(w,cx);});
                    }))))"#.into()),
        "otp_input"=>("code:Entity<OtpState>","code:_cx.new(|cx|OtpState::new(6,w,cx))",
            r#"OtpInput::new(&self.code).groups(2).on_complete(|_,w,cx|{Toast::new("已填满六位数字").show(w,cx);})"#.into()),
        "vertical_slider"=>("usage:Entity<SliderState>","usage:_cx.new(|_| SliderState::new().min(0.).max(100.).step(1.).default_value(40.))",
            r#"Slider::new(&self.usage).label("用量").vertical().reverse().on_change(cx.listener(|_,_,_,cx|cx.notify()))"#.into()),
        "tree_select"=>(shared,"keys: vec![]",format!(r#"TreeSelect::new("tree").item(ChoiceNode::new("all","工作区").children([ChoiceNode::new("docs","文档"),ChoiceNode::new("icons","图标")])){selection}"#)),
        "cascader"=>(shared,"keys: vec![]",format!(r#"Cascader::new("levels").item(ChoiceNode::new("design","设计").child(ChoiceNode::new("icons","图标"))).item(ChoiceNode::new("dev","开发").child(ChoiceNode::new("rust","Rust"))){selection}"#)),
        "transfer_list"=>(shared,"keys: vec![]",format!(r#"TransferList::new("transfer"){items}{selection}"#)),
        "property_grid"=>("prop: Property",r#"prop:Property::new("title","显示标题",PropertyValue::Toggle(true))"#,
            r#"PropertyGrid::new("props").group("卡片属性",[self.prop.clone()]).on_change(cx.listener(|view,v:&Property,_,cx|{view.prop=v.clone();cx.notify();}))"#.into()),
        "data_grid"=>("grid:Entity<DataGridState>",r#"grid:_cx.new(|cx|DataGridState::new(["项目","数量"],[["画板","12"],["图标","32"]],w,cx))"#,
            "DataGrid::new(&self.grid).numeric_columns([1])".into()),
        "date_time_picker"=>("date: Entity<DatePickerState>","date:_cx.new(|cx|DateTimePicker::state(TimePrecision::Minute,w,cx))",
            r#"DateTimePicker::new(&self.date).placeholder("日期与时间").clearable(true)"#.into()),
        "masked_input"=>("input:Entity<InputState>",r#"input:_cx.new(|cx|MaskedInput::state("AA-9999",w,cx))"#,r#"MaskedInput::new(&self.input).label("编号")"#.into()),
        "number_input"=>("input:Entity<InputState>",r#"input:_cx.new(|cx|NumberInput::state(0.0..=120.0,0.25,2,w,cx).default_value("12.50"))"#,
            r#"NumberInput::new(&self.input).unit("px").label("间距")"#.into()),
        "auto_complete"=>("input:Entity<InputState>","input:_cx.new(|cx|InputState::new(w,cx))",
            r#"AutoComplete::new(&self.input).items(["Fluent","Fluent Light","ElegantUI"])"#.into()),
        "file_drop_zone"=>("files:usize","files:0",
            r#"FileDropZone::new("files").label(format!("文件 · {}",self.files)).on_click(cx.listener(|view,_,_,cx|{view.files+=1;cx.notify();})).on_change(cx.listener(|view,paths:&[std::path::PathBuf],_,cx|{view.files=paths.len();cx.notify();}))"#.into()),
        "tour"=>("step:Option<usize>, stops:[TourStep;2]",r#"step:None,stops:[TourStep::new("第一步","新建项目"),TourStep::new("第二步","添加收藏")]"#,
            r#"Tour::new("tour").items(self.stops.clone()).current(self.step).on_change(cx.listener(|view,at:&Option<usize>,_,cx|{view.step=*at;cx.notify();}))"#.into()),
        "event_timeline"=>(shared,"keys:vec![]",r#"Timeline::new("history").item(TimelineItem::new("build","构建").timestamp("09:12").detail("已完成").variant(Status::Success)).item(TimelineItem::new("ship","发布").timestamp("09:15").detail("等待确认")).expanded(self.keys.clone()).on_change(cx.listener(|view,keys:&[SharedString],_,cx|{view.keys=keys.to_vec();cx.notify();}))"#.into()),
        _=>return None,
    };
    let widget = format!("{widget}.with_size(ControlSize::{size:?}).disabled({disabled})");
    let widget = match id {
        "interval_input" => format!(
            r#"div().w_full().max_w(px(220.)).flex().flex_col().gap_1().child({widget})
            .when(!self.interval.read(cx).value().is_empty() && !matches!(self.interval.read(cx).value().parse::<u16>(), Ok(1..=60)), |d|
                d.child(div().text_color(Palette::current(cx).danger).child("请输入 1–60 的整数")))"#
        ),
        "vertical_slider" => format!(
            r#"div().flex().items_center().gap_3().h(px(108.)).child({widget}).child(format!("剩余 {{:.0}}%",100.-self.usage.read(cx).value().end()))"#
        ),
        "input_group" => format!("div().w_full().max_w(px(320.)).child({widget})"),
        "data_grid" => format!("div().w_full().h(px(180.)).child({widget})"),
        "tour" => format!(
            r#"div().flex().gap_3().items_center().child(self.stops[0].target("新建")).child(Button::new("begin").label("引导").on_click(cx.listener(|view,_,_,cx|{{view.step=Some(0);cx.notify();}}))).child(self.stops[1].target("收藏")).child({widget})"#
        ),
        _ => widget,
    };
    Some((fields, initial.to_owned(), format!("{widget}, ")))
}
