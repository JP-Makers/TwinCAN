use egui::Image;

pub const APP_LOGO_BYTES: &[u8] = include_bytes!("../../../assets/app-icon/logo.png");
pub const ICON_SEARCH_BYTES: &[u8] = include_bytes!("../../../assets/icons/search.svg");
pub const ICON_COMPARE_BYTES: &[u8] = include_bytes!("../../../assets/icons/git-compare.svg");
pub const ICON_SPREADSHEET_BYTES: &[u8] =
    include_bytes!("../../../assets/icons/file-spreadsheet.svg");
pub const ICON_SUN_BYTES: &[u8] = include_bytes!("../../../assets/icons/sun.svg");
pub const ICON_MOON_BYTES: &[u8] = include_bytes!("../../../assets/icons/moon.svg");

pub fn app_logo() -> Image<'static> {
    Image::from_bytes("bytes://twincan-logo.png", APP_LOGO_BYTES)
}

pub fn icon_search() -> Image<'static> {
    Image::from_bytes("bytes://icon-search.svg", ICON_SEARCH_BYTES)
}

pub fn icon_compare() -> Image<'static> {
    Image::from_bytes("bytes://icon-compare.svg", ICON_COMPARE_BYTES)
}

pub fn icon_spreadsheet() -> Image<'static> {
    Image::from_bytes("bytes://icon-spreadsheet.svg", ICON_SPREADSHEET_BYTES)
}

pub fn icon_sun() -> Image<'static> {
    Image::from_bytes("bytes://icon-sun.svg", ICON_SUN_BYTES)
}

pub fn icon_moon() -> Image<'static> {
    Image::from_bytes("bytes://icon-moon.svg", ICON_MOON_BYTES)
}
