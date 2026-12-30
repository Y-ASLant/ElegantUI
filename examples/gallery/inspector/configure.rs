// Each emitted call is type-checked against the real SDK, including extension traits.
macro_rules! property_call {
    ($b:ident, $m:ident, $v:ident, text) => {
        $b.$m($v.clone())
    };
    ($b:ident, $m:ident, $v:ident, icon) => {
        $b.$m(ICONS
            .iter()
            .copied()
            .find(|s| *s == $v)
            .unwrap_or("CheckIcon"))
    };
    ($b:ident, $m:ident, $v:ident, color) => {
        if let Some(value) = schema::swatch($v) {
            $b.$m(Hsla::from(rgb(value)))
        } else {
            $b
        }
    };
    ($b:ident, $m:ident, $v:ident, px) => {
        if let Ok(value) = $v.parse() {
            $b.$m(px(value))
        } else {
            $b
        }
    };
    ($b:ident, $m:ident, $v:ident, delay) => {
        if let Ok(value) = $v.parse() {
            $b.$m(std::time::Duration::from_millis(value))
        } else {
            $b
        }
    };
    ($b:ident, $m:ident, $v:ident, flag) => {{
        let _ = $v;
        $b.$m()
    }};
    ($b:ident, $m:ident, $v:ident, axis) => {
        $b.$m(if $v == "Horizontal" {
            Axis::Horizontal
        } else {
            Axis::Vertical
        })
    };
    ($b:ident, $m:ident, $v:ident, side) => {
        $b.$m(if $v == "Left" {
            c::Side::Left
        } else {
            c::Side::Right
        })
    };
    ($b:ident, $m:ident, $v:ident, placement) => {
        $b.$m(match $v.as_str() {
            "Top" => c::Placement::Top,
            "Right" => c::Placement::Right,
            "Bottom" => c::Placement::Bottom,
            _ => c::Placement::Left,
        })
    };
    ($b:ident, $m:ident, $v:ident, anchor) => {
        $b.$m(match $v.as_str() {
            "TopLeft" => Anchor::TopLeft,
            "TopRight" => Anchor::TopRight,
            "BottomLeft" => Anchor::BottomLeft,
            _ => Anchor::BottomRight,
        })
    };
    ($b:ident, $m:ident, $v:ident, toastkind) => {
        $b.$m(match $v.as_str() {
            "Success" => c::ToastKind::Success,
            "Error" => c::ToastKind::Error,
            _ => c::ToastKind::Info,
        })
    };
    ($b:ident, $m:ident, $v:ident, tone) => {
        $b.$m(match $v.as_str() {
            "Plain" => Tone::Plain,
            "Accent" => Tone::Accent,
            "Danger" => Tone::Danger,
            _ => Tone::Ghost,
        })
    };
    ($b:ident, $m:ident, $v:ident, status) => {
        $b.$m(match $v.as_str() {
            "Success" => Status::Success,
            "Warning" => Status::Warning,
            "Error" => Status::Error,
            "Busy" => Status::Busy,
            _ => Status::Neutral,
        })
    };
    ($b:ident, $m:ident, $v:ident, slot2) => {{
        let text = $v.clone();
        $b.$m(move |_, _| div().child(text.clone()))
    }};
    ($b:ident, $m:ident, $v:ident, slot3) => {{
        let text = $v.clone();
        $b.$m(move |_, _, _| div().child(text.clone()))
    }};
    ($b:ident, $m:ident, $v:ident, strings) => {
        $b.$m(schema::strings($v).map(String::from))
    };
    ($b:ident, $m:ident, $v:ident, swatches) => {
        $b.$m(schema::strings($v)
            .filter_map(schema::swatch)
            .map(|rgb24| Hsla::from(rgb(rgb24)))
            .collect())
    };
    ($b:ident, $m:ident, $v:ident, check_role) => {
        $b.$m(match $v.as_str() {
            "Switch" => Role::Switch,
            "RadioButton" => Role::RadioButton,
            _ => Role::CheckBox,
        })
    };
    ($b:ident, $m:ident, $v:ident, button_role) => {
        $b.$m(match $v.as_str() {
            "Tab" => Role::Tab,
            "Link" => Role::Link,
            _ => Role::Button,
        })
    };
    ($b:ident, $m:ident, $v:ident, axes) => {
        $b.$m(
            matches!($v.as_str(), "Vertical" | "Both"),
            matches!($v.as_str(), "Horizontal" | "Both"),
        )
    };
    ($b:ident, $m:ident, $v:ident, timeout) => {
        $b.$m($v
            .parse::<u64>()
            .ok()
            .filter(|n| *n != 0)
            .map(std::time::Duration::from_millis))
    };
    ($b:ident, $m:ident, $v:ident, rems) => {
        $b.$m(rems($v.parse().unwrap_or(1.)))
    };
    ($b:ident, $m:ident, $v:ident, opacity) => {{
        let opacity = $v.parse::<f32>().unwrap_or(1.);
        $b.$m(move |style| style.opacity(opacity))
    }};
    ($b:ident, $m:ident, $v:ident, count) => {
        property_call!($b, $m, $v, number)
    };
    ($b:ident, $m:ident, $v:ident, index) => {
        property_call!($b, $m, $v, number)
    };
    ($b:ident, $m:ident, $v:ident, bool) => {
        property_call!($b, $m, $v, number)
    };
    ($b:ident, $m:ident, $v:ident, fraction) => {
        property_call!($b, $m, $v, number)
    };
    ($b:ident, $m:ident, $v:ident, number) => {
        if let Ok(value) = $v.parse() {
            $b.$m(value)
        } else {
            $b
        }
    };
    ($b:ident, $m:ident, $v:ident, $kind:ident) => {
        set_enum!($b, $m, $v, $kind)
    };
}

macro_rules! configure {
    ($ty:ident $(<$delegate:ident>)?,$s:ident,$d:ident,[$($m:ident:$kind:ident),*])=>{
        impl $(<$delegate: c::$delegate>)? Configure for c::$ty $(<$delegate>)? {
            fn configured(self, props:&Props)->Self {
                let b=configure!(@size self,props,$s);
                let b=configure!(@disable b,props,$d);
                $(
                    let b=if let Some(value)=props.extra.get(stringify!($m)){
                        property_call!(b,$m,value,$kind)
                    }else{b};
                )*
                b
            }
        }
    };
    (@size $b:ident,$s:ident,size)=>{$b.with_size(SIZES[$s.size])};
    (@size $b:ident,$s:ident,fixed)=>{$b};
    (@disable $b:ident,$s:ident,disable)=>{$b.disabled($s.disabled)};
    (@disable $b:ident,$s:ident,enabled)=>{$b};
}

macro_rules! configure_item {
    ($ty:ident, [$($m:ident:$kind:ident),*]) => {
        impl ConfigureItem for c::$ty {
            fn nested(self, props: &Props, slot: usize) -> Self {
                let Some(values) = props.items.get(slot) else { return self };
                let b = self;
                $(
                    let b = if let Some(value) = values.get(stringify!($m)) {
                        property_call!(b, $m, value, $kind)
                    } else { b };
                )*
                b
            }
        }
    };
}
