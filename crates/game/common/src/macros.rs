#[macro_export]
macro_rules! marker {
    ($vis:vis $marker:ident) => {
        #[derive(Component, Debug, Clone, Copy, Eq, PartialEq, Default)]
        $vis struct $marker;
    };
}

#[macro_export]
macro_rules! singleton_marker {
    ($vis:vis  $marker:ident) => {
        #[derive(Resource, Debug, Clone, Copy, Eq, PartialEq, Default)]
        $vis struct $marker;
    };
}
