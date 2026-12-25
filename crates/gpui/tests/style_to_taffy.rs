use gpui::{Display, FlexDirection, FlexWrap, Overflow, Position};

#[test]
fn layout_variants_keep_their_taffy_meaning() {
    macro_rules! check {
        ($name:ident, $($variant:ident),+) => {
            $(assert_eq!(taffy::style::$name::from($name::$variant), taffy::style::$name::$variant);)+
        };
    }

    check!(Display, Block, Flex, Grid, None);
    check!(FlexWrap, NoWrap, Wrap, WrapReverse);
    check!(FlexDirection, Row, Column, RowReverse, ColumnReverse);
    check!(Overflow, Visible, Clip, Hidden, Scroll);
    check!(Position, Relative, Absolute);
}
