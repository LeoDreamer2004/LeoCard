#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum ShopCategory {
    #[default]
    Props,
    AvatarFrames,
    WinSkins,
}

impl ShopCategory {
    pub const ALL: [Self; 3] = [Self::Props, Self::AvatarFrames, Self::WinSkins];

    pub const fn title(self) -> &'static str {
        match self {
            Self::Props => "道具",
            Self::AvatarFrames => "头像框",
            Self::WinSkins => "和牌外观",
        }
    }
}

#[derive(Default)]
pub(crate) struct ShopUiState {
    pub open: bool,
    pub category: ShopCategory,
}
