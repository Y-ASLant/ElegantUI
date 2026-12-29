//! A host for a one-line expression language. No language server or network needed.
use super::*;
use kit::{
    Task,
    component::input::{
        Rename, RenameProvider, Rope, SelectAllOccurrences, SelectNextOccurrence,
        ShowSignatureHelp, SignatureHelpProvider, Undo,
    },
};
use lsp_types::{
    ParameterInformation, ParameterLabel, Position, Range, SignatureHelp, SignatureHelpContext,
    SignatureInformation, TextEdit,
};
use std::{cell::Cell, rc::Rc};

#[derive(Default)]
struct Expressions {
    signatures: Cell<usize>,
    renames: Cell<usize>,
}

impl SignatureHelpProvider for Expressions {
    fn signature_help(
        &self,
        text: &Rope,
        offset: usize,
        _: SignatureHelpContext,
        _: &mut Window,
        _: &mut App,
    ) -> Task<anyhow::Result<Option<SignatureHelp>>> {
        self.signatures.set(self.signatures.get() + 1);
        let source = text.to_string();
        let Some((_, args)) = source[..offset].rsplit_once("sum(") else {
            return Task::ready(Ok(None));
        };
        let active_parameter = Some(u32::from(args.contains(',')));
        let parameters = ["left", "right"]
            .into_iter()
            .map(|name| ParameterInformation {
                label: ParameterLabel::Simple(name.into()),
                documentation: None,
            })
            .collect();
        Task::ready(Ok(Some(SignatureHelp {
            signatures: vec![SignatureInformation {
                label: "sum(left, right)".into(),
                documentation: None,
                parameters: Some(parameters),
                active_parameter,
            }],
            active_signature: Some(0),
            active_parameter,
        })))
    }
}

impl RenameProvider for Expressions {
    fn rename(
        &self,
        text: &Rope,
        offset: usize,
        name: &str,
        _: &mut Window,
        _: &mut App,
    ) -> Task<anyhow::Result<Vec<TextEdit>>> {
        self.renames.set(self.renames.get() + 1);
        let source = text.to_string();
        let ident = |c: char| c.is_alphanumeric() || c == '_';
        let start = source[..offset].trim_end_matches(ident).len();
        let end = source.len() - source[offset..].trim_start_matches(ident).len();
        let symbol = &source[start..end];
        if symbol.is_empty() || !name.chars().all(ident) || name.is_empty() {
            return Task::ready(Err(anyhow::anyhow!("Invalid identifier")));
        }
        // The host receives byte offsets; the protocol uses UTF-16 columns.
        let pos = |i| Position::new(0, source[..i].encode_utf16().count() as u32);
        let edits = source
            .match_indices(symbol)
            .filter_map(|(from, word)| {
                let to = from + word.len();
                if source[..from].ends_with(ident) || source[to..].starts_with(ident) {
                    return None;
                }
                Some(TextEdit::new(Range::new(pos(from), pos(to)), name.into()))
            })
            .collect();
        Task::ready(Ok(edits))
    }
}

fn edit(cx: &mut VisualTestContext, editor: &Entity<EditorState>, source: &str, column: u32) {
    cx.update(|w, cx| {
        editor.update(cx, |state, cx| {
            state.set_value(source, w, cx);
            state.set_cursor_position(Position::new(0, column), w, cx);
        })
    });
    draw(cx);
}

fn settle(cx: &mut VisualTestContext) {
    cx.run_until_parked();
    draw(cx);
    cx.run_until_parked();
    draw(cx);
}

#[test]
fn signature_tracks_the_active_argument_and_dismisses() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app, Page::Editor);
    let editor = cx.update(|_, cx| view.read(cx).editor.clone());
    let host = Rc::new(Expressions::default());
    editor.update(cx, |s, _| {
        s.lsp_mut().signature_help_provider = Some(host.clone())
    });
    edit(cx, &editor, "sum(7, 3)", 7);
    cx.dispatch_action(ShowSignatureHelp);
    settle(cx);
    cx.update(|_, cx| {
        let help = editor.read(cx).signature_help().expect("host signature");
        assert_eq!(help.signatures[0].label, "sum(left, right)");
        assert_eq!(help.active_parameter, Some(1));
    });
    assert!(host.signatures.get() >= 1);
    cx.simulate_keystrokes("escape");
    settle(cx);
    cx.update(|_, cx| assert!(editor.read(cx).signature_help().is_none()));
}

#[test]
fn rename_cancels_or_applies_one_undoable_edit() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app, Page::Editor);
    let editor = cx.update(|_, cx| view.read(cx).editor.clone());
    let host = Rc::new(Expressions::default());
    editor.update(cx, |s, _| s.lsp_mut().rename_provider = Some(host.clone()));
    let source = "数 + price + price2 + price";
    edit(cx, &editor, source, 6);
    for key in ["escape", "enter"] {
        cx.dispatch_action(Rename);
        settle(cx);
        cx.update(|_, cx| assert!(editor.read(cx).rename_session().unwrap().input().is_some()));
        cx.simulate_input("cost");
        cx.simulate_keystrokes(key);
        settle(cx);
        cx.update(|_, cx| {
            let state = editor.read(cx);
            assert!(state.rename_session().is_none());
            let expected = if key == "escape" {
                source
            } else {
                "数 + cost + price2 + cost"
            };
            assert_eq!(state.value().as_ref(), expected);
        });
    }
    assert_eq!(host.renames.get(), 1);
    cx.dispatch_action(Undo);
    cx.update(|_, cx| assert_eq!(editor.read(cx).value().as_ref(), source));
}

#[test]
fn select_next_and_all_replace_only_whole_identifiers() {
    let mut app = TestAppContext::single();
    let (view, cx) = setup(&mut app, Page::Editor);
    let editor = cx.update(|_, cx| view.read(cx).editor.clone());
    edit(cx, &editor, "key keypad key key", 1);
    cx.dispatch_action(SelectNextOccurrence);
    cx.dispatch_action(SelectNextOccurrence);
    cx.update(|_, cx| assert_eq!(editor.read(cx).selections().len(), 2));
    cx.dispatch_action(SelectAllOccurrences);
    cx.update(|_, cx| assert_eq!(editor.read(cx).selections().len(), 3));
    cx.simulate_input("v");
    cx.update(|_, cx| assert_eq!(editor.read(cx).value().as_ref(), "v keypad v v"));
}
