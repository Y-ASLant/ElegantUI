# InputGroup · 组合输入框

`elegant_ui::component::InputGroup`

## 使用与默认行为 · Usage and defaults

由子输入实体提供内容，禁用传给输入与直接附属按钮。编辑域名，协议前缀保持固定。点击清空可重新输入。

Use one InputGroupInput or InputGroupTextarea with a host-owned editing entity. Place addons at logical inline or block edges. Direct InputGroupButton children inherit disabled state.

Edit a field with a prefix and a clear action.

[Gallery · input_group](../../gallery/src/families.rs#L191) · [API](../../API.md) · [Index](README.md)

## 最小示例 · Example

单个示例调用 `sample(w, cx)`。循环和可重排列表中使用 `sample_with_id(key, cx)`，传入稳定的业务键。
Use `sample(w, cx)` once or `sample_with_id(key, cx)` with a stable key in a loop or reorderable list.

```rust
use elegant_ui::prelude::*;

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("domain", cx, |w, cx| {
        InputState::new(w, cx).default_value("example.org")
    });
    InputGroup::new("url")
        .aria_label("域名")
        .input(InputGroupInput::new(&state).text_left())
        .addon(InputGroupAddon::new("protocol").child(InputGroupText::new().child("https://")))
        .addon(
            InputGroupAddon::new("actions")
                .align(InputGroupAddonAlignment::InlineEnd)
                .child(InputGroupButton::new("clear").label("清空").on_click(
                    move |_, w, cx| {
                        state.update(cx, |s, cx| {
                            s.set_value("", w, cx);
                            s.focus(w, cx);
                        });
                    },
                )),
        )
        .with_size(ControlSize::Medium)
        .disabled(false)
}
```

<details>
<summary>English example</summary>

```rust
use elegant_ui::prelude::*;

#[track_caller]
pub fn sample<V: Render>(_w: &mut Window, cx: &mut Context<V>) -> kit::AnyElement {
    sample_with_id(core::panic::Location::caller(), cx)
}

/// For loops and reorderable lists, pass a stable business key.
pub fn sample_with_id<V: Render>(id: impl Into<ElementId>, cx: &Context<V>) -> kit::AnyElement {
    layout::instance(id, cx, |w, cx| build_sample(w, cx).into_any_element())
}

fn build_sample<V: Render>(w: &mut Window, cx: &mut Context<V>) -> impl IntoElement {
    let state = w.use_keyed_state("domain", cx, |w, cx| {
        InputState::new(w, cx).default_value("example.org")
    });
    InputGroup::new("url")
        .aria_label("Domain")
        .input(InputGroupInput::new(&state).text_left())
        .addon(InputGroupAddon::new("protocol").child(InputGroupText::new().child("https://")))
        .addon(
            InputGroupAddon::new("actions")
                .align(InputGroupAddonAlignment::InlineEnd)
                .child(InputGroupButton::new("clear").label("Clear").on_click(
                    move |_, w, cx| {
                        state.update(cx, |s, cx| {
                            s.set_value("", w, cx);
                            s.focus(w, cx);
                        });
                    },
                )),
        )
        .with_size(ControlSize::Medium)
        .disabled(false)
}
```

</details>

Traits · `Sizable`

## 构造与属性 · Construction and properties

```text
pub fn new(id: impl Into<ElementId>) -> InputGroup
pub fn input(self, input: impl Into<InputGroupControl>) -> InputGroup
pub fn addon(self, addon: InputGroupAddon) -> InputGroup
pub fn disabled(self, disabled: bool) -> InputGroup
pub fn readonly(self, readonly: bool) -> InputGroup
pub fn invalid(self, invalid: bool) -> InputGroup
pub fn aria_label(self, label: impl Into<SharedString>) -> InputGroup
pub fn accessibility_id(self, id: impl Into<SharedString>) -> InputGroup
```
