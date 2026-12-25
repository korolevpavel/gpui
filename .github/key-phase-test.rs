    #[test]
    fn both_key_directions_observe_their_phase_once() {
        struct Order(Vec<&'static str>);
        impl crate::Global for Order {}
        let (mut cx, window, _, focus, _) = setup_keyboard_activation_with(|button| {
            button
                .on_key_up(|_, _, cx| cx.global_mut::<Order>().0.push("up"))
                .on_key_down(|_, _, cx| cx.global_mut::<Order>().0.push("down"))
                .capture_key_up(|_, _, cx| cx.global_mut::<Order>().0.push("capture up"))
                .capture_key_down(|_, _, cx| cx.global_mut::<Order>().0.push("capture down"))
        });
        cx.update(|cx| cx.set_global(Order(Vec::new())));
        focus_and_draw(&mut cx, window, &focus);
        key_down(&mut cx, window, "k");
        key_up(&mut cx, window, "k");
        cx.read(|cx| assert_eq!(cx.global::<Order>().0, ["capture down", "down", "capture up", "up"]));
    }
