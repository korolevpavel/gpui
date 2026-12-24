#[gpui::test]
fn wayland_focus_probe(cx: &mut gpui::TestAppContext) {
    let client = TestClient::connect();
    let window = cx.add_window(|_, _| gpui::Empty);
    let bounds = Bounds::new(Point::default(), size(px(3.), px(4.)));
    let mut results = Vec::new();
    for ime in [true, false] {
        for blur in [false, true] {
            let native = Rc::new(RefCell::new(client.open_window()));
            let ptr = native.borrow().0.clone();
            let events = Rc::new(RefCell::new(Vec::new()));
            let replacement = platform_input_handler(window, cx,
                RecordingInputHandler::new("second", events.clone(), bounds));
            let mut first = RecordingInputHandler::new("first", events.clone(), bounds);
            first.on_replace = Some(Box::new({
                let native = native.clone();
                move || {
                    let mut win = native.borrow_mut();
                    win.take_input_handler();
                    if blur {
                        win.text_input_state_changed(gpui::TextInputStateChange::FocusLost);
                    } else {
                        win.set_input_handler(replacement);
                    }
                }
            }));
            native.borrow_mut().set_input_handler(platform_input_handler(window, cx, first));
            if ime {
                ptr.handle_ime(ImeInput::InsertText("a".into()));
            } else {
                ptr.handle_input(PlatformInput::KeyDown(gpui::KeyDownEvent {
                    keystroke: gpui::Keystroke { key: "a".into(), key_char: Some("a".into()), modifiers: Default::default() },
                    is_held: false, prefer_character_input: false,
                }));
            }
            ptr.handle_ime(ImeInput::InsertText("b".into()));
            results.push(events.borrow().join(","));
        }
    }
    assert_eq!(results, ["first:replace:a,second:replace:b", "first:replace:a", "first:replace:a,second:replace:b", "first:replace:a"]);
}
