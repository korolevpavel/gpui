use gpui::Modifiers;

fn keys(bits: u8) -> Modifiers {
    Modifiers {
        control: bits & 1 != 0,
        alt: bits & 2 != 0,
        shift: bits & 4 != 0,
        platform: bits & 8 != 0,
        function: bits & 16 != 0,
    }
}

#[test]
fn shortcuts_keep_their_flags() {
    assert_eq!(Modifiers::command(), keys(8));
    assert_eq!(Modifiers::windows(), keys(8));
    assert_eq!(Modifiers::super_key(), keys(8));
    assert_eq!(Modifiers::control_shift(), keys(5));
    assert_eq!(Modifiers::command_shift(), keys(12));
    for left in 0..32 {
        assert_eq!(keys(left).modified(), left != 0);
        assert_eq!(keys(left).number_of_modifiers(), left.count_ones() as u8);
        for right in 0..32 {
            let (a, b) = (keys(left), keys(right));
            assert_eq!(a | b, keys(left | right));
            assert_eq!(a & b, keys(left & right));
            assert_eq!(a ^ b, keys(left ^ right));
            assert_eq!(a.is_subset_of(&b), left & right == left);
            let (mut union, mut common, mut changed) = (a, a, a);
            union |= b;
            common &= b;
            changed ^= b;
            assert_eq!((union, common, changed), (a | b, a & b, a ^ b));
        }
    }
}
