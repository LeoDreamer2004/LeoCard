mod plugin;
#[cfg(any(test, feature = "android", feature = "web"))]
mod targets;
#[cfg(any(feature = "android", feature = "web"))]
mod touch;

pub use plugin::{
    PointerInputPlugin, SecondaryPressTarget, TouchDragTarget, UiPress, UiPressTarget,
};

#[cfg(test)]
mod tests;
