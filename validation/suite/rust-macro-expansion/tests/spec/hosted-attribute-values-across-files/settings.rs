// The captures of this macro are part of the macro that it defines.
macro_rules! remember {
    (
        $(#[doc = $text:literal])*
        $name:ident $order:literal $unset:expr, $enabled:literal $reason:literal
    ) => {
        macro_rules! with_settings {
            ($callback:ident) => {
                $callback! { $(#[doc = $text])* $name $order $unset, $enabled $reason }
            };
        }
    };
}

remember! {
    /// All sides have one length.
    /// So have all angles.
    Square "little" "big", true r#"only "counted""#
}
