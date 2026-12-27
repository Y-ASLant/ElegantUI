//! Standalone state and callbacks for the twelve workflow components.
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
        "data_grid" => format!("div().w_full().h(px(180.)).child({widget})"),
        "tour" => format!(
            r#"div().flex().gap_3().items_center().child(self.stops[0].target("新建")).child(Button::new("begin").label("引导").on_click(cx.listener(|view,_,_,cx|{{view.step=Some(0);cx.notify();}}))).child(self.stops[1].target("收藏")).child({widget})"#
        ),
        _ => widget,
    };
    Some((fields, initial.to_owned(), format!("{widget}, ")))
}
