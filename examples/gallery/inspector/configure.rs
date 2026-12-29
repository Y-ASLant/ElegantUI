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
        $b.$m(Hsla::from(rgb(u32::from_str_radix(&$v[1..], 16).unwrap())))
    };
    ($b:ident, $m:ident, $v:ident, px) => {
        $b.$m(px($v.parse().unwrap()))
    };
    ($b:ident, $m:ident, $v:ident, delay) => {
        $b.$m(std::time::Duration::from_millis($v.parse().unwrap()))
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
    ($b:ident, $m:ident, $v:ident, $kind:ident) => {
        $b.$m($v.parse().unwrap())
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
