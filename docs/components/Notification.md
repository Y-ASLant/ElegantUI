# Notification · 通知中心

`elegant_ui::component::Notification`

## 使用与默认行为 · Usage and defaults

Kit queues app-local notices. This does not send an operating system notification.

推送一条应用内通知，点击关闭或等待自动隐藏。不会发送系统通知。

[Gallery · notification](../../examples/gallery/integrations.rs#L89) · [API](../../API.md) · [Index](README.md)

## 构造与属性 · Construction and properties

```text
pub fn new() -> Notification
pub fn message(self, message: impl Into<SharedString>) -> Notification
pub fn info(message: impl Into<SharedString>) -> Notification
pub fn success(message: impl Into<SharedString>) -> Notification
pub fn warning(message: impl Into<SharedString>) -> Notification
pub fn error(message: impl Into<SharedString>) -> Notification
pub fn id<T>(self) -> Notificationwhere T: 'static,
pub fn id1<T>(self, key: impl Into<ElementId>) -> Notificationwhere T: 'static,
pub fn title(self, title: impl Into<SharedString>) -> Notification
pub fn icon(self, icon: impl Into<Icon>) -> Notification
pub fn with_type(self, type_: NotificationType) -> Notification
pub fn placement(self, placement: Anchor) -> Notification
pub fn delivery(self, delivery: NotificationDelivery) -> Notification
pub fn system(self) -> Notification
pub fn in_app_and_system(self) -> Notification
pub fn autohide(self, autohide: bool) -> Notification
pub fn timeout(self, timeout: Option<Duration>) -> Notification
pub fn closable(self, closable: bool) -> Notification
pub fn action<F>(self, action: F) -> Notificationwhere F: Fn(&mut Notification, &mut Window, &mut Context<'_, Notification>) -> Button + 'static,
pub fn dismiss( &mut self, window: &mut Window, cx: &mut Context<'_, Notification>, )
pub fn content( self, content: impl Fn(&mut Notification, &mut Window, &mut Context<'_, Notification>) -> AnyElement + 'static, ) -> Notification
```

## 事件 · Events

```text
pub fn on_click( self, on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static, ) -> Notification
pub fn on_close( self, on_close: impl Fn(&mut Window, &mut App) + 'static, ) -> Notification
```
